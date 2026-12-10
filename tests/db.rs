use chrono::{NaiveDate, Utc};
use sailstats::db::{Db, Table};
use sailstats::model::*;

pub fn entree(annee: i32, id: u64, nom: &str) -> Entry {
    let d = NaiveDate::from_ymd_opt(annee, 5, 1).unwrap();
    Entry { annee, epreuve_id: Some(id), resultat_id: Some(id), nom: nom.into(), debut: d, fin: d, ..Entry::vide() }
}

fn profil() -> Profil {
    Profil { licence: "1443697B".into(), nom: "PUECHBERTY".into(), prenom: "ARTHUR".into(), club: Some("CV CAZAUX LAC".into()), ligue: None, cat_age: None, maj_le: None, etat: EtatCollecte::Jamais }
}

#[test]
fn profil_aller_retour() {
    let db = Db::memoire();
    assert!(db.profil("1443697B").is_none());
    let mut p = profil();
    p.etat = EtatCollecte::Detail { faits: 3, total: 10 };
    p.maj_le = Some(Utc::now());
    db.ecrire_profil(&p);
    assert_eq!(db.profil("1443697B").unwrap(), p);
}

#[test]
fn remplacer_une_annee_seulement() {
    let db = Db::memoire();
    db.remplacer_entrees_annee("1443697B", 2024, &[entree(2024, 1, "A"), entree(2024, 2, "B")]);
    db.remplacer_entrees_annee("1443697B", 2025, &[entree(2025, 3, "C")]);
    db.remplacer_entrees_annee("1443697B", 2024, &[entree(2024, 4, "D")]);
    let mut noms: Vec<String> = db.entrees("1443697B").into_iter().map(|e| e.nom).collect();
    noms.sort();
    assert_eq!(noms, ["C", "D"]);
    assert!(db.entrees("9999999Z").is_empty());
}

#[test]
fn cache_json_partage() {
    let db = Db::memoire();
    assert!(db.json_cache(Table::Epreuve, 7).is_none());
    db.ecrire_json_cache(Table::Epreuve, 7, "{\"a\":1}");
    assert_eq!(db.json_cache(Table::Epreuve, 7).as_deref(), Some("{\"a\":1}"));
    assert!(db.json_cache(Table::Competition, 7).is_none());
}

#[test]
fn lieu_inconnu_ou_introuvable() {
    let db = Db::memoire();
    assert_eq!(db.lieu("club:33008"), None);
    db.ecrire_lieu("club:33008", None);
    assert_eq!(db.lieu("club:33008"), Some(None));
    let l = Lieu { lat: 44.5, lon: -1.1, libelle: "Cazaux".into(), ville: Some("La Teste".into()), pays: Some("France".into()) };
    db.ecrire_lieu("club:33003", Some(&l));
    assert_eq!(db.lieu("club:33003"), Some(Some(l)));
}

#[test]
fn reouverture_conserve() {
    let dir = std::env::temp_dir().join(format!("sailstats-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let chemin = dir.join("t.db");
    let _ = std::fs::remove_file(&chemin);
    {
        let db = Db::ouvrir(&chemin).unwrap();
        db.ecrire_profil(&profil());
    }
    let db = Db::ouvrir(&chemin).unwrap();
    assert_eq!(db.profil("1443697B").unwrap().nom, "PUECHBERTY");
    std::fs::remove_dir_all(&dir).unwrap();
}
