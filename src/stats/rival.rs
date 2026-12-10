//! Adversaires et coéquipiers, à partir des classements complets.

use super::Donnees;
use crate::model::Entry;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Rival {
    pub cle: String,
    pub nom: String,
    pub rencontres: usize,
    /// Nombre de fois où le licencié a fini devant.
    pub devant: usize,
    pub derriere: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Coequipier {
    pub cle: String,
    pub nom: String,
    pub regates: usize,
}

pub struct Croisements {
    pub differents: Option<usize>,
    pub rival: Option<Rival>,
    pub coequipier: Option<Coequipier>,
}

pub fn croisements(d: &Donnees, entrees: &[&Entry]) -> Croisements {
    // cle → (nom, rencontres, devant, derrière, dernière date)
    let mut adv: HashMap<String, (String, usize, usize, usize, chrono::NaiveDate)> = HashMap::new();
    let mut coeq: HashMap<String, (String, usize, chrono::NaiveDate)> = HashMap::new();
    let mut vus = HashSet::new();
    let mut avec_detail = false;
    for e in entrees {
        let Some(c) = e.epreuve_id.and_then(|id| d.epreuves.get(&id)).and_then(|ep| ep.classement(e.resultat_id, d.licence)) else { continue };
        let Some(moi) = c.ligne_de(d.licence) else { continue };
        avec_detail = true;
        let mon_equipage: HashSet<&str> = moi.equipage.iter().map(|m| m.cle.as_str()).collect();
        for m in &moi.equipage {
            if m.cle != d.licence {
                let x = coeq.entry(m.cle.clone()).or_insert((m.nom.clone(), 0, e.debut));
                x.1 += 1;
                x.2 = x.2.max(e.debut);
            }
        }
        for l in &c.lignes {
            if std::ptr::eq(l, moi) {
                continue;
            }
            for m in &l.equipage {
                if mon_equipage.contains(m.cle.as_str()) {
                    continue;
                }
                vus.insert(m.cle.clone());
                let x = adv.entry(m.cle.clone()).or_insert((m.nom.clone(), 0, 0, 0, e.debut));
                x.1 += 1;
                x.4 = x.4.max(e.debut);
                match (moi.place, l.place) {
                    (Some(a), Some(b)) if a < b => x.2 += 1,
                    (Some(a), Some(b)) if a > b => x.3 += 1,
                    _ => {}
                }
            }
        }
    }
    let rival = adv
        .into_iter()
        .filter(|(_, x)| x.1 >= 2)
        .max_by(|a, b| a.1 .1.cmp(&b.1 .1).then(a.1 .4.cmp(&b.1 .4)).then(b.0.cmp(&a.0)))
        .map(|(cle, (nom, rencontres, devant, derriere, _))| Rival { cle, nom, rencontres, devant, derriere });
    let coequipier = coeq
        .into_iter()
        .filter(|(_, x)| x.1 >= 2)
        .max_by(|a, b| a.1 .1.cmp(&b.1 .1).then(a.1 .2.cmp(&b.1 .2)).then(b.0.cmp(&a.0)))
        .map(|(cle, (nom, regates, _))| Coequipier { cle, nom, regates });
    Croisements { differents: avec_detail.then_some(vus.len()), rival, coequipier }
}
