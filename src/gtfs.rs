use std::fs::File;
use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Route {
    pub route_id: u64,
    pub agency_id: u64,
    #[serde(rename(serialize = "sn"))]
    pub route_short_name: String,
    #[serde(rename(serialize = "ln"))]
    pub route_long_name: String,
}

pub(crate) fn read_routes(path: &str) -> anyhow::Result<Vec<Route>> {
    let mut routes = Vec::new();
    
    let mut rdr = csv::Reader::from_reader(File::open(path)?);
    for result in rdr.records() {
        let record = result?;

        let route_id = record.get(0).unwrap().parse::<u64>()?;
        let agency_id = record.get(1).unwrap().parse::<u64>()?;
        let route_short_name = record.get(2).unwrap().to_string();
        let route_long_name = record.get(3).unwrap().to_string();
        
        routes.push(Route {
            route_id,
            agency_id,
            route_short_name,
            route_long_name,
        });
    }

    Ok(routes)
}

#[derive(Clone, Serialize)]
pub struct StopTime {
    #[serde(skip)]
    pub trip_id: u64,
    pub time: String,
    #[serde(rename(serialize = "sid"))]
    pub stop_id: u64,
}

pub(crate) fn read_stop_times(path: &str) -> anyhow::Result<Vec<StopTime>> {
    let mut routes = Vec::new();
    
    let mut rdr = csv::Reader::from_reader(File::open(path)?);
    for result in rdr.records() {
        let record = result?;

        let trip_id = record.get(0).unwrap().parse::<u64>()?;
        let time = record.get(1).unwrap().to_string();
        let stop_id = record.get(3).unwrap().parse::<u64>()?;
        
        routes.push(StopTime {
            trip_id,
            time,
            stop_id,
        });
    }

    Ok(routes)
}

#[derive(Serialize, Clone)]
pub(crate) struct Stop {
    #[serde(rename(serialize = "id"))]
    pub stop_id: u64,
    #[serde(rename(serialize = "nm"))]
    pub name: String,
    #[serde(rename(serialize = "lat"))]
    pub latitude: f64,
    #[serde(rename(serialize = "lng"))]
    pub longitude: f64,
}

pub(crate) fn read_stops(path: &str) -> anyhow::Result<Vec<Stop>> {
    let mut stops = Vec::new();
    
    let mut rdr = csv::Reader::from_reader(File::open(path)?);
    for result in rdr.records() {
        let record = result?;

        let stop_id = record.get(0).unwrap().parse::<u64>()?;
        let name: String = record.get(1).unwrap().to_string();
        let latitude = record.get(2).unwrap().parse::<f64>()?;
        let longitude = record.get(3).unwrap().parse::<f64>()?;
        
        stops.push(Stop {
            stop_id,
            name,
            latitude,
            longitude
        });
    }

    Ok(stops)
}

#[derive(Clone, Serialize)]
pub struct Trip {
    #[serde(skip)]
    pub route_id: u64,
    #[serde(rename(serialize = "tid"))]
    pub trip_id: u64,
    #[serde(rename(serialize = "sid"))]
    pub service_id: u64,
    #[serde(rename(serialize = "label"))]
    pub headsign_label: String
}

pub(crate) fn read_trips(path: &str) -> anyhow::Result<Vec<Trip>> {
    let mut trips = Vec::new();
    
    let mut rdr = csv::Reader::from_reader(File::open(path)?);
    for result in rdr.records() {
        let record = result?;

        let route_id = record.get(0).unwrap().parse::<u64>()?;
        let service_id = record.get(1).unwrap().parse::<u64>()?;
        let trip_id = record.get(2).unwrap().parse::<u64>()?;
        let headsign_label = record.get(3).unwrap().to_string();
        
        trips.push(Trip {
            route_id,
            service_id,
            trip_id,
            headsign_label
        });
    }

    Ok(trips)
}
