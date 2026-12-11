//! File de collecte : une seule tâche qui traite les profils un par un, poliment, et remplit la base.

use crate::db::{Db, Table};
use crate::ffv::{self, API};
use crate::http::Fetch;
use crate::model::{CompetitionInfo, Entry, EtatCollecte, Epreuve, Profil};
use anyhow::{Context, Result};
use chrono::{Datelike, Days, NaiveDate, Utc};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Notify;

pub const FILE_MAX: usize = 50;
pub const DELAI_MAJ_FORCEE_H: i64 = 24;
pub const FRAICHEUR_JOURS: i64 = 7;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refus {
    FilePleine,
    TropRecent,
}

/// Place dans la file (0 = en cours de traitement).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Position(pub u32);

struct Inner {
    db: Db,
    ffv: Arc<dyn Fetch>,
    osm: Arc<dyn Fetch>,
    file: Mutex<VecDeque<String>>,
    en_cours: Mutex<Option<String>>,
    reveil: Notify,
    derniere_reussite: Mutex<Option<chrono::DateTime<Utc>>>,
    derniere_erreur: Mutex<Option<chrono::DateTime<Utc>>>,
}

#[derive(Clone)]
pub struct FileCollecte(Arc<Inner>);

/// Une épreuve terminée depuis plus d'une semaine ne change plus.
pub fn figee(e: &Entry, aujourd_hui: NaiveDate) -> bool {
    e.fin.checked_add_days(Days::new(7)).is_some_and(|f| f < aujourd_hui)
}

impl FileCollecte {
    /// File sans tâche de traitement (tests).
    pub fn en_attente(db: Db, ffv: Arc<dyn Fetch>, osm: Arc<dyn Fetch>) -> Self {
        FileCollecte(Arc::new(Inner {
            db,
            ffv,
            osm,
            file: Mutex::new(VecDeque::new()),
            en_cours: Mutex::new(None),
            reveil: Notify::new(),
            derniere_reussite: Mutex::new(None),
            derniere_erreur: Mutex::new(None),
        }))
    }

    pub fn demarrer(db: Db, ffv: Arc<dyn Fetch>, osm: Arc<dyn Fetch>) -> Self {
        let f = Self::en_attente(db, ffv, osm);
        for l in f.0.db.profils_en_cours() {
            let _ = f.demander(&l, false);
        }
        let g = f.clone();
        tokio::spawn(async move { g.boucle().await });
        f
    }

    pub fn position(&self, licence: &str) -> Option<u32> {
        if self.0.en_cours.lock().unwrap().as_deref() == Some(licence) {
            return Some(0);
        }
        self.0.file.lock().unwrap().iter().position(|l| l == licence).map(|i| i as u32 + 1)
    }

    /// (dernière requête FFV réussie, dernière en erreur)
    pub fn sante(&self) -> (Option<chrono::DateTime<Utc>>, Option<chrono::DateTime<Utc>>) {
        (*self.0.derniere_reussite.lock().unwrap(), *self.0.derniere_erreur.lock().unwrap())
    }

    pub fn demander(&self, licence: &str, force: bool) -> Result<Position, Refus> {
        let existant = self.0.db.profil(licence);
        if force {
            if let Some(m) = existant.as_ref().and_then(|p| p.maj_le) {
                if Utc::now() - m < chrono::Duration::hours(DELAI_MAJ_FORCEE_H) {
                    return Err(Refus::TropRecent);
                }
            }
        }
        if let Some(p) = self.position(licence) {
            return Ok(Position(p));
        }
        let pos = {
            let mut f = self.0.file.lock().unwrap();
            if f.len() >= FILE_MAX {
                return Err(Refus::FilePleine);
            }
            f.push_back(licence.to_string());
            f.len() as u32
        };
        let mut p = existant.unwrap_or_else(|| Profil::nouveau(licence));
        p.etat = EtatCollecte::EnFile;
        self.0.db.ecrire_profil(&p);
        self.0.reveil.notify_one();
        Ok(Position(pos))
    }

    async fn boucle(self) {
        loop {
            let suivant = self.0.file.lock().unwrap().pop_front();
            let Some(licence) = suivant else {
                self.0.reveil.notified().await;
                continue;
            };
            *self.0.en_cours.lock().unwrap() = Some(licence.clone());
            let r = self.collecter(&licence).await;
            *self.0.en_cours.lock().unwrap() = None;
            if let Err(e) = r {
                eprintln!("collecte {licence} : {e:#}");
                *self.0.derniere_erreur.lock().unwrap() = Some(Utc::now());
                if let Some(mut p) = self.0.db.profil(&licence) {
                    p.etat = EtatCollecte::Echec(format!("{e:#}"));
                    self.0.db.ecrire_profil(&p);
                }
                let f = self.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_secs(3600)).await;
                    if matches!(f.0.db.profil(&licence).map(|p| p.etat), Some(EtatCollecte::Echec(_))) {
                        let _ = f.demander(&licence, false);
                    }
                });
            }
        }
    }

    async fn get(&self, chemin: &str) -> Result<Option<String>> {
        let r = self.0.ffv.get(&format!("{API}{chemin}")).await;
        if r.is_ok() {
            *self.0.derniere_reussite.lock().unwrap() = Some(Utc::now());
        }
        r
    }

    fn etat(&self, p: &mut Profil, etat: EtatCollecte) {
        p.etat = etat;
        self.0.db.ecrire_profil(p);
    }

    async fn collecter(&self, licence: &str) -> Result<()> {
        let db = &self.0.db;
        let aujourd_hui = Utc::now().date_naive();
        let ancien = db.profil(licence);
        let Some(infos) = self.get(&format!("/licencies/{licence}/infos/")).await? else {
            let mut p = ancien.unwrap_or_else(|| Profil::nouveau(licence));
            p.maj_le = Some(Utc::now());
            self.etat(&mut p, EtatCollecte::Introuvable);
            return Ok(());
        };
        let mut p = match ffv::parse_infos(&infos) {
            Ok(p) => p,
            Err(_) => {
                let mut p = ancien.unwrap_or_else(|| Profil::nouveau(licence));
                p.maj_le = Some(Utc::now());
                self.etat(&mut p, EtatCollecte::Introuvable);
                return Ok(());
            }
        };
        p.maj_le = ancien.as_ref().and_then(|a| a.maj_le);
        self.etat(&mut p, EtatCollecte::Rapide);

        // 1. Rapide : résultats de chaque année.
        let annees = match self.get(&format!("/licencies/{licence}/annees-pratique/")).await? {
            Some(j) => ffv::parse_annees(&j).context("années")?,
            None => vec![],
        };
        let anciennes: HashMap<String, Entry> = db.entrees(licence).into_iter().map(|e| (e.cle(), e)).collect();
        let courante = aujourd_hui.year();
        for annee in annees {
            if annee < courante - 1 && anciennes.values().any(|e| e.annee == annee) {
                continue;
            }
            let Some(j) = self.get(&format!("/licencies/{licence}/resultats/?annee={annee}")).await? else { continue };
            let mut v = ffv::parse_resultats(&j).with_context(|| format!("résultats {annee}"))?;
            for e in &mut v {
                if let Some(a) = anciennes.get(&e.cle()) {
                    e.competition = a.competition.clone();
                    e.lieu = a.lieu.clone();
                }
            }
            db.remplacer_entrees_annee(licence, annee, &v);
        }

        // 2. Détail : compétitions, classements complets, lieux.
        let entrees = db.entrees(licence);
        let total = entrees.len() as u32;
        for (i, mut e) in entrees.into_iter().enumerate() {
            self.etat(&mut p, EtatCollecte::Detail { faits: i as u32, total });
            let mut change = false;
            if e.competition.is_none() {
                if let Some(id) = e.competition_id {
                    let c = match db.json_cache(Table::Competition, id) {
                        Some(j) => serde_json::from_str(&j).unwrap_or_default(),
                        None => {
                            let c: CompetitionInfo = self.get(&format!("/competitions/{id}/")).await?.and_then(|j| ffv::parse_competition(&j).ok()).unwrap_or_default();
                            db.ecrire_json_cache(Table::Competition, id, &serde_json::to_string(&c)?);
                            c
                        }
                    };
                    e.competition = Some(c);
                    change = true;
                }
            }
            if e.lieu.is_none() {
                if let Some(c) = &e.competition {
                    if let Some(l) = crate::lieu::localiser(db, self.0.osm.as_ref(), c).await? {
                        e.lieu = Some(l);
                        change = true;
                    }
                }
            }
            if let Some(id) = e.epreuve_id {
                let connue = db.json_cache(Table::Epreuve, id).is_some();
                if !connue || !figee(&e, aujourd_hui) {
                    let ep = self.get(&format!("/epreuves/{id}/resultats/")).await?.and_then(|j| ffv::parse_epreuve(&j).ok()).unwrap_or(Epreuve { id, format: None, classements: vec![] });
                    db.ecrire_json_cache(Table::Epreuve, id, &serde_json::to_string(&ep)?);
                }
            }
            if change {
                db.ecrire_entree(licence, &e);
            }
        }
        p.maj_le = Some(Utc::now());
        self.etat(&mut p, EtatCollecte::Pret);
        Ok(())
    }
}

/// Classements complets connus pour ces entrées.
pub fn epreuves(db: &Db, entrees: &[Entry]) -> HashMap<u64, Epreuve> {
    entrees
        .iter()
        .filter_map(|e| e.epreuve_id)
        .filter_map(|id| Some((id, serde_json::from_str(&db.json_cache(Table::Epreuve, id)?).ok()?)))
        .collect()
}
