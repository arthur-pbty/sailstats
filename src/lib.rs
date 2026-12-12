//! sailstats.arthurp.fr : le parcours en régate de chaque licencié FFVoile.

pub mod assets;
pub mod collecte;
pub mod db;
pub mod ffv;
pub mod http;
pub mod langue;
pub mod lieu;
pub mod recherche;
pub mod stats;
pub mod story;
pub mod model;
pub mod web;

pub use web::{app, AppState};

pub const SITE: &str = "https://sailstats.arthurp.fr";
