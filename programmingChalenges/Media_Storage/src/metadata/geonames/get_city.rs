use std::fs::File;
use std::io::{BufRead, BufReader};
use kiddo::{KdTree, SquaredEuclidean};
use std::sync::{Arc, OnceLock};
use sea_orm::sqlx::postgres::{PgPool, PgPoolOptions};
use sea_orm::DatabaseConnection;
// static GEO_SERVICE: OnceLock<Arc<GeoService>> = OnceLock::new();
#[derive(Debug)]
pub struct City {
    pub name: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
}
pub struct GeoService {
    pub cities: Vec<City>,
    pub tree: KdTree<f64, 2>,
}
pub struct AppState {
    pub geo: Arc<GeoService>,
    pub db: DatabaseConnection,
}
pub fn init_geo_service() -> anyhow::Result<GeoService> {
    build_cities()
}



pub fn get_city_from_coords(coords: &str) -> anyhow::Result<String> {
    let (lat, lon) =
        parse_coordinates(coords)
            .ok_or_else(|| anyhow::anyhow!("Invalid coordinates"))?;
    let geo=
    nearest_city(lat, lon)
}
impl GeoService {
    pub fn nearest_city(&self, lat: f64, lon: f64) -> anyhow::Result<String> {


        let nearest = self.
            tree
            .nearest_one::<SquaredEuclidean>(&[lat, lon]);

        let city = &self.cities[nearest.item as usize];

        Ok(format!("{}, {}", city.name, city.country))
    }
}

pub fn load_cities() -> anyhow::Result<Vec<City>> {
    let mut cities: Vec<City> = Vec::new();
    let file = File::open("../../../resources/cities5000.txt").unwrap();
    let reader = BufReader::new(&file);
    for line in reader.lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split('\t').collect();
        cities.push(City{
            name: parts[1].to_string(),
            country: parts[8].to_string(),
            lat: parts[4].to_string().parse::<f64>().unwrap(),
            lon: parts[5].to_string().parse::<f64>().unwrap(),
        })
    }
    Ok(cities)
}
pub fn build_cities() ->  anyhow::Result<GeoService> {
    let cities: Vec<City> = load_cities()?;
    let mut tree: KdTree<f64, 2> = KdTree::new();
    for (idx, city) in cities.iter().enumerate() {
        tree.add(&[city.lat,city.lon],idx as u64);
    }
    Ok(GeoService{cities, tree })
}

fn parse_coordinates(coords: &str) -> Option<(f64, f64)> {
    let bytes = coords.as_bytes();

    let split = bytes
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, b)| **b == b'+' || **b == b'-')
        .map(|(i, _)| i)?;

    let lat = coords[..split].parse().ok()?;
    let lon = coords[split..].parse().ok()?;

    Some((lat, lon))
}

}
