use axum::{
    routing::{get, post},
    extract::State,
    http::StatusCode,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tower_http::services::ServeDir;
use std::{collections::HashMap, fs::File, sync::Arc};

mod gtfs;

struct AppState {
    stops: Vec<gtfs::Stop>,
    stop_times: HashMap<u64, Vec<gtfs::StopTime>>,
    routes: Vec<gtfs::Route>,
    trips: HashMap<u64, Vec<gtfs::Trip>>,
}

#[tokio::main]
async fn main() {
    let trips = gtfs::read_trips("sweden/trips.txt").unwrap();
    let routes = gtfs::read_routes("sweden/routes.txt").unwrap();
    let stop_times = gtfs::read_stop_times("sweden/stop_times.txt").unwrap();
    let stops = gtfs::read_stops("sweden/stops.txt").unwrap();

    println!("parsed files");

    let skanetrafiken_routes = routes.into_iter().filter(|r| r.agency_id == 276).collect::<Vec<_>>();

    println!("got routes");
    let skanetrafiken_trips = {
        let trips = trips
            .into_iter()
            .filter(|t| skanetrafiken_routes
                .iter()
                .any(|r| r.route_id == t.route_id));

        let mut skanetrafiken_trips = HashMap::new();
        for t in trips {
            skanetrafiken_trips.entry(t.route_id).or_insert(Vec::new()).push(t);
        }
        skanetrafiken_trips
    };

    println!("got trips");
    let skanetrafiken_stop_times = {
        let times = stop_times
            .into_iter()
            .filter(|st| skanetrafiken_trips.contains_key(&st.trip_id));

        let mut skanetrafiken_stop_times = HashMap::new();
        for st in times {
            skanetrafiken_stop_times.entry(st.trip_id).or_insert(Vec::new()).push(st);
        }

        skanetrafiken_stop_times
    };

    println!("got stop times");
    let mut unique_stop_ids = skanetrafiken_stop_times.values().flat_map(|v| v).map(|st| st.stop_id).collect::<Vec<_>>();

    println!("got unique stop ids");

    unique_stop_ids.sort();
    unique_stop_ids.dedup();

    let skanetrafiken_stops = stops.into_iter().filter(|s| unique_stop_ids.iter().any(|t| *t == s.stop_id)).collect::<Vec<_>>();

    println!("parsed");

    let app_state = Arc::new(AppState {
        stops: skanetrafiken_stops,
        stop_times: skanetrafiken_stop_times,
        trips: skanetrafiken_trips,
        routes: skanetrafiken_routes
    });

    tracing_subscriber::fmt::init();

    // build our application with a route
    let app = Router::new()
        .route("/api/stops", get(get_stops))
        .route("/api/stopTimes", get(get_stop_times))
        .route("/api/trips", get(get_trips))
        .route("/api/routes", get(get_routes))
        .fallback_service(ServeDir::new("frontend/"))
        .with_state(app_state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// basic handler that responds with a static string
async fn root() -> &'static str {
    "Hello, World!"
}

async fn get_stops(
    State(state): State<Arc<AppState>>,
) -> (StatusCode, Json<Vec<gtfs::Stop>>) {
    (StatusCode::OK, Json(state.stops.clone()))
}
async fn get_stop_times(
    State(state): State<Arc<AppState>>,
) -> (StatusCode, Json<HashMap<u64, Vec<gtfs::StopTime>>>) {
    (StatusCode::OK, Json(state.stop_times.clone()))
}

async fn get_trips(
    State(state): State<Arc<AppState>>,
) -> (StatusCode, Json<HashMap<u64, Vec<gtfs::Trip>>>) {
    (StatusCode::OK, Json(state.trips.clone()))
}

async fn get_routes(
    State(state): State<Arc<AppState>>,
) -> (StatusCode, Json<Vec<gtfs::Route>>) {
    (StatusCode::OK, Json(state.routes.clone()))
}
