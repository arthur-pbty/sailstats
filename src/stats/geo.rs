//! Distances et lieux.

use crate::model::Lieu;
use chrono::NaiveDate;

pub fn haversine_km(a: &Lieu, b: &Lieu) -> f64 {
    let r = 6371.0;
    let (la1, la2) = (a.lat.to_radians(), b.lat.to_radians());
    let dla = la2 - la1;
    let dlo = (b.lon - a.lon).to_radians();
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    2.0 * r * h.sqrt().asin()
}

/// Somme à vol d'oiseau entre lieux successifs, dans l'ordre chronologique.
pub fn distance_km(lieux: &[(NaiveDate, Lieu)]) -> f64 {
    let mut v: Vec<&(NaiveDate, Lieu)> = lieux.iter().collect();
    v.sort_by_key(|(d, _)| *d);
    v.windows(2).map(|w| haversine_km(&w[0].1, &w[1].1)).sum()
}
