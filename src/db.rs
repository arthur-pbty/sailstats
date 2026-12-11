//! Base SQLite : profils, épreuves courues, et caches partagés entre régatiers.

use crate::model::{Entry, Lieu, Profil};
use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug)]
pub enum Table {
    Competition,
    Epreuve,
}

impl Table {
    fn nom(self) -> &'static str {
        match self {
            Table::Competition => "competition",
            Table::Epreuve => "epreuve",
        }
    }
}

#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS profil (licence TEXT PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS entree (licence TEXT NOT NULL, cle TEXT NOT NULL, annee INTEGER NOT NULL, json TEXT NOT NULL, PRIMARY KEY (licence, cle));
CREATE INDEX IF NOT EXISTS entree_annee ON entree (licence, annee);
CREATE TABLE IF NOT EXISTS competition (id INTEGER PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS epreuve (id INTEGER PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS lieu (cle TEXT PRIMARY KEY, json TEXT);
";

impl Db {
    pub fn ouvrir(chemin: &Path) -> Result<Db> {
        let c = Connection::open(chemin).with_context(|| format!("ouverture de {}", chemin.display()))?;
        c.execute_batch(SCHEMA).context("schéma")?;
        Ok(Db(Arc::new(Mutex::new(c))))
    }

    pub fn memoire() -> Db {
        let c = Connection::open_in_memory().expect("sqlite en mémoire");
        c.execute_batch(SCHEMA).expect("schéma");
        Db(Arc::new(Mutex::new(c)))
    }

    fn c(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Vérifie que la base répond.
    pub fn ping(&self) -> bool {
        self.c().query_row("SELECT 1", [], |r| r.get::<_, i64>(0)).is_ok()
    }

    pub fn profil(&self, licence: &str) -> Option<Profil> {
        let j: Option<String> = self.c().query_row("SELECT json FROM profil WHERE licence = ?1", [licence], |r| r.get(0)).optional().ok()?;
        serde_json::from_str(&j?).ok()
    }

    pub fn ecrire_profil(&self, p: &Profil) {
        let j = serde_json::to_string(p).expect("profil sérialisable");
        if let Err(e) = self.c().execute("INSERT OR REPLACE INTO profil (licence, json) VALUES (?1, ?2)", params![p.licence, j]) {
            eprintln!("écriture du profil {} : {e}", p.licence);
        }
    }

    /// Profils dont la collecte était en file ou en cours (à reprendre au démarrage).
    pub fn profils_en_cours(&self) -> Vec<String> {
        let c = self.c();
        let Ok(mut st) = c.prepare("SELECT json FROM profil") else { return vec![] };
        let r = st.query_map([], |r| r.get::<_, String>(0));
        let Ok(r) = r else { return vec![] };
        r.filter_map(|j| serde_json::from_str::<Profil>(&j.ok()?).ok())
            .filter(|p| matches!(p.etat, crate::model::EtatCollecte::EnFile | crate::model::EtatCollecte::Rapide | crate::model::EtatCollecte::Detail { .. }))
            .map(|p| p.licence)
            .collect()
    }

    pub fn entrees(&self, licence: &str) -> Vec<Entry> {
        let c = self.c();
        let Ok(mut st) = c.prepare("SELECT json FROM entree WHERE licence = ?1") else { return vec![] };
        let lignes = st.query_map([licence], |r| r.get::<_, String>(0));
        let mut v: Vec<Entry> = match lignes {
            Ok(l) => l.filter_map(|j| serde_json::from_str(&j.ok()?).ok()).collect(),
            Err(_) => vec![],
        };
        v.sort_by(|a, b| a.debut.cmp(&b.debut).then(a.nom.cmp(&b.nom)));
        v
    }

    pub fn remplacer_entrees_annee(&self, licence: &str, annee: i32, entrees: &[Entry]) {
        let mut c = self.c();
        let r = (|| -> rusqlite::Result<()> {
            let tx = c.transaction()?;
            tx.execute("DELETE FROM entree WHERE licence = ?1 AND annee = ?2", params![licence, annee])?;
            for e in entrees {
                let j = serde_json::to_string(e).expect("entrée sérialisable");
                tx.execute("INSERT OR REPLACE INTO entree (licence, cle, annee, json) VALUES (?1, ?2, ?3, ?4)", params![licence, e.cle(), annee, j])?;
            }
            tx.commit()
        })();
        if let Err(e) = r {
            eprintln!("écriture des entrées {licence} {annee} : {e}");
        }
    }

    /// Met à jour une entrée existante (complétée par la collecte détaillée).
    pub fn ecrire_entree(&self, licence: &str, e: &Entry) {
        let j = serde_json::to_string(e).expect("entrée sérialisable");
        if let Err(err) = self.c().execute("INSERT OR REPLACE INTO entree (licence, cle, annee, json) VALUES (?1, ?2, ?3, ?4)", params![licence, e.cle(), e.annee, j]) {
            eprintln!("écriture de l'entrée {licence} : {err}");
        }
    }

    pub fn json_cache(&self, t: Table, id: u64) -> Option<String> {
        let sql = format!("SELECT json FROM {} WHERE id = ?1", t.nom());
        self.c().query_row(&sql, [id as i64], |r| r.get(0)).optional().ok().flatten()
    }

    pub fn ecrire_json_cache(&self, t: Table, id: u64, json: &str) {
        let sql = format!("INSERT OR REPLACE INTO {} (id, json) VALUES (?1, ?2)", t.nom());
        if let Err(e) = self.c().execute(&sql, params![id as i64, json]) {
            eprintln!("écriture du cache {} {id} : {e}", t.nom());
        }
    }

    /// `None` : jamais cherché ; `Some(None)` : cherché, introuvable.
    pub fn lieu(&self, cle: &str) -> Option<Option<Lieu>> {
        let j: Option<String> = self.c().query_row("SELECT json FROM lieu WHERE cle = ?1", [cle], |r| r.get(0)).optional().ok()??;
        Some(j.and_then(|j| serde_json::from_str(&j).ok()))
    }

    pub fn ecrire_lieu(&self, cle: &str, l: Option<&Lieu>) {
        let j = l.map(|l| serde_json::to_string(l).expect("lieu sérialisable"));
        if let Err(e) = self.c().execute("INSERT OR REPLACE INTO lieu (cle, json) VALUES (?1, ?2)", params![cle, j]) {
            eprintln!("écriture du lieu {cle} : {e}");
        }
    }
}
