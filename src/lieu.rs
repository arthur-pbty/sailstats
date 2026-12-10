//! Position d'une régate par OpenStreetMap (Nominatim), mise en cache par plan d'eau + ville.

use crate::db::Db;
use crate::http::Fetch;
use crate::model::{titre, CompetitionInfo, Lieu};
use crate::stats::categorie::normaliser;
use anyhow::Result;
use serde::Deserialize;
use urlencoding::encode;

pub const NOMINATIM: &str = "https://nominatim.openstreetmap.org/search";

/// Clé de cache, ou `None` si la compétition ne dit pas où elle a lieu.
pub fn cle(c: &CompetitionInfo) -> Option<String> {
    let ville = c.club_ville.as_deref().map(normaliser).filter(|v| !v.is_empty());
    let pe = c.plan_deau.as_deref().map(normaliser).filter(|v| !v.is_empty());
    match (pe, ville) {
        (None, None) => None,
        (pe, ville) => Some(format!("{}|{}", pe.unwrap_or_default(), ville.unwrap_or_default())),
    }
}

async fn nominatim(src: &dyn Fetch, q: &str, libelle: &str) -> Result<Option<Lieu>> {
    #[derive(Deserialize, Default)]
    struct A {
        city: Option<String>,
        town: Option<String>,
        village: Option<String>,
        municipality: Option<String>,
        country: Option<String>,
    }
    #[derive(Deserialize)]
    struct R {
        lat: String,
        lon: String,
        address: Option<A>,
    }
    let url = format!("{NOMINATIM}?format=jsonv2&limit=1&addressdetails=1&accept-language=fr&q={}", encode(q));
    let Some(json) = src.get(&url).await? else { return Ok(None) };
    let r: Vec<R> = serde_json::from_str(&json).unwrap_or_default();
    let Some(r) = r.into_iter().next() else { return Ok(None) };
    let a = r.address.unwrap_or_default();
    let (Ok(lat), Ok(lon)) = (r.lat.parse(), r.lon.parse()) else { return Ok(None) };
    Ok(Some(Lieu { lat, lon, libelle: libelle.into(), ville: a.city.or(a.town).or(a.village).or(a.municipality), pays: a.country }))
}

/// Lieu d'une compétition (cache d'abord). Une erreur réseau est remontée ; « introuvable » est mis en cache.
pub async fn localiser(db: &Db, src: &dyn Fetch, c: &CompetitionInfo) -> Result<Option<Lieu>> {
    let Some(cle) = cle(c) else { return Ok(None) };
    if let Some(l) = db.lieu(&cle) {
        return Ok(l);
    }
    let ville = c.club_ville.as_deref().map(titre);
    let pays = c.club_pays.as_deref().filter(|p| !p.chars().any(|x| x.is_ascii_digit())).map(titre);
    let libelle = c.plan_deau.clone().or(ville.clone()).unwrap_or_default();
    let mut essais = vec![];
    if let (Some(p), Some(v)) = (&c.plan_deau, &ville) {
        essais.push([Some(p.as_str()), Some(v.as_str()), pays.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(", "));
    }
    if let Some(v) = &ville {
        let cp = c.club_cp.as_deref().unwrap_or("");
        essais.push([Some(v.as_str()), (!cp.is_empty()).then_some(cp), pays.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(", "));
    } else if let Some(p) = &c.plan_deau {
        essais.push(p.clone());
    }
    let mut trouve = None;
    for q in essais {
        if let Some(l) = nominatim(src, &q, &libelle).await? {
            trouve = Some(l);
            break;
        }
    }
    db.ecrire_lieu(&cle, trouve.as_ref());
    Ok(trouve)
}
