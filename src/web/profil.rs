//! Tableau de bord d'un profil (carrière ou saison), page d'attente et pages d'erreur.

use super::composants::*;
use super::graphiques::{barres, courbe_relative, horizontales};
use super::layout::{page, Page};
use crate::model::{titre, Entry, EtatCollecte, Profil};
use crate::stats::categorie::{categorie, Categorie};
use crate::stats::{self, place, relative, Donnees, Tableau};
use chrono::Datelike;
use maud::{html, Markup, PreEscaped};
use std::collections::BTreeSet;

/// Saison mise en avant : l'année en cours si elle a au moins une régate, sinon la plus récente.
pub fn saison_par_defaut(entrees: &[Entry]) -> Option<i32> {
    let courante = chrono::Utc::now().year();
    let annees: BTreeSet<i32> = entrees.iter().map(|e| e.annee).collect();
    if annees.contains(&courante) { Some(courante) } else { annees.into_iter().next_back() }
}

fn chiffre(valeur: impl Into<String>, libelle: &str, detail: Option<String>) -> Markup {
    html! { div.chiffre { b { (valeur.into()) } span { (libelle) } @if let Some(d) = detail { small { (d) } } } }
}

fn feuille(id: &str, fond: &str, kicker: &str, numero: &str, titre: Markup, phrase: &str, contenu: Markup) -> Markup {
    html! {
        section class={"sheet " (fond)} id=(id) {
            div.section-top { span.kicker { (kicker) } span.index-mark { (numero) } }
            div.title-row { h2.heading { (titre) span.point { "." } } p { (phrase) } }
            (contenu)
        }
    }
}

pub fn libelle_etat(e: &EtatCollecte, position: Option<u32>) -> String {
    match e {
        EtatCollecte::Jamais | EtatCollecte::EnFile => match position {
            Some(0) | None => "Collecte en préparation…".into(),
            Some(1) => "Tu es le prochain dans la file d'attente.".into(),
            Some(n) => format!("{n} profils à traiter avant le tien."),
        },
        EtatCollecte::Rapide => "Récupération de tes résultats saison par saison…".into(),
        EtatCollecte::Detail { faits, total } => format!("Détail des régates : {faits} sur {total} (manches, adversaires, lieux)…"),
        EtatCollecte::Pret => "À jour.".into(),
        EtatCollecte::Echec(_) => "La FFVoile n'a pas répondu ; nouvel essai automatique dans une heure. Les données déjà récupérées restent affichées.".into(),
        EtatCollecte::Introuvable => "Aucun résultat FFVoile.".into(),
    }
}

pub fn en_cours(e: &EtatCollecte) -> bool {
    matches!(e, EtatCollecte::Jamais | EtatCollecte::EnFile | EtatCollecte::Rapide | EtatCollecte::Detail { .. })
}

fn bandeau(p: &Profil, position: Option<u32>) -> Markup {
    html! {
        @if en_cours(&p.etat) {
            div.bandeau #bandeau data-etat=(p.licence) role="status" {
                span.voile-anim aria-hidden="true" { "⛵" }
                span #bandeau-texte { (libelle_etat(&p.etat, position)) }
            }
        } @else if let EtatCollecte::Echec(_) = p.etat {
            div.bandeau.erreur role="status" { (libelle_etat(&p.etat, position)) }
        }
    }
}

pub fn page_attente(p: &Profil, position: Option<u32>) -> String {
    page(
        Page { titre: "Collecte en cours — SailStats", description: "SailStats récupère tes résultats FFVoile.", chemin: "/", noindex: true, scripts: &["js/profil.js"], ..Default::default() },
        html! {
            section.sheet.attente {
                div.section-top { span.kicker { "Licence " (p.licence) } span.index-mark { "⏳" } }
                div.message {
                    h1.heading { @if p.nom.is_empty() { "On hisse les voiles" } @else { (p.nom_complet()) } }
                    p { "SailStats interroge la FFVoile, une requête par seconde pour ne pas la surcharger. Tes premiers chiffres arrivent en quelques secondes ; le détail (manches, adversaires, carte) peut prendre quelques minutes si tu as beaucoup couru." }
                    (bandeau(p, position))
                    noscript { p { "Recharge la page dans quelques instants." } }
                }
            }
        },
    )
}

pub fn page_message(titre_page: &str, titre: &str, texte: Markup) -> String {
    page(
        Page { titre: titre_page, description: titre, chemin: "/", noindex: true, ..Default::default() },
        html! { section.sheet { div.message { h1.heading { (titre) } (texte) p { a.bouton href="/" { "Nouvelle recherche" } } } } },
    )
}

fn ligne_histo(d: &Donnees, e: &Entry) -> Markup {
    let c = categorie(e);
    let nb_manches = stats::manches_de(d, e).map(|m| m.len()).unwrap_or(0);
    html! {
        a.ligne href={ "https://regates.ffvoile.fr/competitions/" (e.competition_id.unwrap_or(0)) } target="_blank" rel="noopener"
            data-annee=(e.annee) data-bateau=(e.bateau) data-categorie=(c.cle()) {
            span.ligne-place { @match place(e) { Some((p, _)) => (ordinal(p)), None => "—" } }
            span.ligne-corps {
                b { (e.nom) }
                small {
                    (dates(e.debut, e.fin)) " · " (e.bateau)
                    @if let Some(l) = &e.lieu { " · " (l.libelle) }
                    @if nb_manches > 0 { " · " (pluriel(nb_manches as u64, "manche", "manches")) }
                }
            }
            span class={"ligne-niveau " (c.cle())} { (c.libelle()) }
            span.ligne-sur { @if let Some((_, n)) = place(e) { "/ " (n) } }
        }
    }
}

pub fn page_profil(p: &Profil, d: &Donnees, saison: Option<i32>, position: Option<u32>) -> String {
    let t = stats::tableau(d, saison);
    let g = &t.generales;
    let annees: Vec<i32> = d.entrees.iter().map(|e| e.annee).collect::<BTreeSet<_>>().into_iter().rev().collect();
    let defaut = saison.or_else(|| saison_par_defaut(d.entrees));
    let base = format!("/p/{}", p.licence);
    let nom = p.nom_complet();
    let entrees: Vec<&Entry> = d.entrees.iter().filter(|e| saison.is_none_or(|s| e.annee == s)).rev().collect();
    let lieux_json: Vec<serde_json::Value> = t
        .geo
        .lieux
        .iter()
        .map(|l| serde_json::json!({"lat": l.lieu.lat, "lon": l.lieu.lon, "titre": l.lieu.libelle, "sous": format!("{} · {}", pluriel(l.regates as u64, "régate", "régates"), l.noms.iter().rev().take(3).cloned().collect::<Vec<_>>().join(", ")), "n": l.regates}))
        .collect();
    let titre_page = match saison { Some(s) => format!("{nom} — saison {s} — SailStats"), None => format!("{nom} — SailStats") };
    let corps = html! {
        // Couverture
        section.sheet.cover.profil-cover {
            div.cover-left {
                div.cover-issue { span { "Licence " (p.licence) } span.slash {} span { @match saison { Some(s) => { "Saison " (s) }, None => "Toute la carrière" } } }
                div.cover-title {
                    h1 { span { (titre(&p.prenom)) } span { (titre(&p.nom)) } }
                    span.turn { (t.archetype.titre().to_lowercase()) }
                }
                div.cover-desc {
                    span.star { "✳" }
                    div {
                        p {
                            @if let Some(c) = &p.club { b { (c) } } @if let Some(l) = &p.ligue { " · " (titre(l)) } @if let Some(c) = &p.cat_age { " · " (c) }
                            br;
                            (pluriel(g.regates as u64, "régate", "régates")) " · " (pluriel(g.manches as u64, "manche", "manches")) " · " (pluriel(t.classes.len() as u64, "classe", "classes"))
                            @if saison.is_none() { " · " (pluriel(g.saisons as u64, "saison", "saisons")) }
                        }
                        (bandeau(p, position))
                        div.actions {
                            @if let Some(s) = defaut { a.bouton href={ (base) "/wrapped/" (s) } { "Mon Wrapped " (s) } }
                            a.bouton.secondaire href={ (base) "/wrapped/carriere" } { "Wrapped carrière" }
                        }
                    }
                }
            }
            div.cover-right {
                div.portrait.initiales aria-hidden="true" { (p.initiales()) }
                div.pastille { b { (g.victoires) } span { @if g.victoires > 1 { "victoires" } @else { "victoire" } } }
            }
        }
        nav.saisons aria-label="Saisons" {
            a href=(base) aria-current=[saison.is_none().then_some("page")] { "Carrière" }
            @for a in &annees { a href={ (base) "/saison/" (a) } aria-current=[(saison == Some(*a)).then_some("page")] { (a) } }
            @if !en_cours(&p.etat) {
                form.maj method="post" action={ (base) "/maj" } { button.lien type="submit" { "↻ Mettre à jour" } }
            }
        }
        @if g.regates == 0 {
            section.sheet { div.message { h2.heading { "Pas encore de régate" } p { "Aucune régate trouvée pour cette période. Les résultats apparaissent dès que la FFVoile les publie." } } }
        } @else {
        (feuille("chiffres", "fond-papier", "Statistiques générales", "01", html! { "En chiffres" }, "L'essentiel de ton parcours, toutes classes confondues.", html! {
            div.chiffres {
                (chiffre(milliers(g.regates as u64), "Régates", saison.is_none().then(|| format!("sur {}", pluriel(g.saisons as u64, "saison", "saisons")))))
                (chiffre(milliers(g.manches as u64), "Manches", (g.manches_non_classees > 0).then(|| format!("dont {} non classées (DNF, DNS…)", g.manches_non_classees))))
                (chiffre(milliers(g.victoires as u64), "Victoires", Some(pct(g.pct_victoires))))
                (chiffre(milliers(g.podiums as u64), "Podiums", Some(pct(g.pct_podiums))))
                (chiffre(milliers(g.top5 as u64), "Top 5", None))
                (chiffre(milliers(g.top10 as u64), "Top 10", None))
                (chiffre(g.place_moyenne.map(|x| decimal(x, 1)).unwrap_or("—".into()), "Place moyenne", Some(format!("{} de la flotte en moyenne", top(g.place_relative_moyenne)))))
                (chiffre(g.place_moyenne_manche.map(|x| decimal(x, 1)).unwrap_or("—".into()), "Place moyenne en manche", None))
                (chiffre(milliers(g.jours_sur_l_eau as u64), "Jours de régate", None))
                (chiffre(milliers(g.concurrents as u64), "Concurrents affrontés", g.concurrents_differents.map(|n| format!("{} régatiers différents", milliers(n as u64)))))
                @if saison.is_none() {
                    @if let Some((a, n)) = g.annee_plus_active { (chiffre(a.to_string(), "Année la plus active", Some(pluriel(n as u64, "régate", "régates")))) }
                    @if let Some(a) = g.premiere_annee { (chiffre(a.to_string(), "Première saison", None)) }
                }
            }
            @if let Some(m) = &g.meilleur {
                div.meilleur {
                    span.kicker { "Meilleur résultat" }
                    b { (place_sur(m.place, m.sur)) }
                    span { (m.nom) " " (m.annee) " · " (m.bateau) } span class={"niveau " (m.categorie.cle())} { (m.categorie.libelle()) }
                }
            }
        }))
        (feuille("classes", "fond-menthe", "Par classe", "02", html! { (pluriel(t.classes.len() as u64, "classe", "classes")) }, "Les bateaux sur lesquels tu as couru, et ce que tu y as fait.", html! {
            @if let Some(c) = t.classes.first() { p.lire { "Ta classe la plus pratiquée : " b { (c.nom) } " (" (pluriel(c.regates as u64, "régate", "régates")) ")." } }
            div.tableau-defile {
                table.donnees {
                    thead { tr { th { "Classe" } th { "Régates" } th { "Manches" } th { "Victoires" } th { "Podiums" } th { "Meilleure place" } th { "Place moy." } th { "Position moy." } } }
                    tbody {
                        @for c in &t.classes {
                            tr {
                                th { (c.nom) @if let Some(p) = &c.pratique { br; small { (p) } } }
                                td { (c.regates) } td { (c.manches) } td { (c.victoires) } td { (c.podiums) }
                                td { @if let Some((p, n)) = c.meilleure { (place_sur(p, n)) } @else { "—" } }
                                td { (c.place_moyenne.map(|x| decimal(x, 1)).unwrap_or("—".into())) }
                                td { (top(c.place_relative_moyenne)) }
                            }
                        }
                    }
                }
            }
            @if t.classes.iter().filter(|c| c.place_relative_moyenne.is_some()).count() > 1 {
                h3 { "Comparaison : où tu finis dans la flotte" }
                p.discret { "Plus la barre est longue, plus tu finis devant (100 % = toujours premier)." }
                (horizontales(&t.classes.iter().filter_map(|c| Some((c.nom.clone(), 1.0 - c.place_relative_moyenne?, top(c.place_relative_moyenne)))).collect::<Vec<_>>()))
            }
        }))
        (feuille("competitions", "fond-papier", "Par compétition", "03", html! { "Palmarès" }, "Championnats, niveaux de compétition et régates fétiches.", html! {
            div.chiffres {
                (chiffre(t.competitions.france.to_string(), "Championnats de France", Some(pluriel(t.competitions.podiums_france as u64, "podium", "podiums"))))
                (chiffre(t.competitions.europe.to_string(), "Championnats d'Europe", Some(pluriel(t.competitions.podiums_europe as u64, "podium", "podiums"))))
                (chiffre(t.competitions.monde.to_string(), "Championnats du Monde", Some(pluriel(t.competitions.podiums_monde as u64, "podium", "podiums"))))
            }
            p.source { "Europe et Monde : repérés d'après le niveau international et le nom de la régate, seulement s'ils sont enregistrés à la FFVoile." }
            div.deux {
                div {
                    h3 { "Par niveau" }
                    table.donnees { thead { tr { th { "Niveau" } th { "Régates" } th { "Victoires" } th { "Podiums" } } }
                        tbody { @for c in &t.competitions.par_categorie { tr { th { span class={"niveau " (c.categorie.cle())} { (c.categorie.libelle()) } } td { (c.regates) } td { (c.victoires) } td { (c.podiums) } } } } }
                }
                div {
                    @if !t.competitions.meilleures_championnat.is_empty() {
                        h3 { "Meilleures performances en championnat" }
                        ol.top-liste { @for r in &t.competitions.meilleures_championnat { li { b { (place_sur(r.place, r.sur)) } " " (r.nom) " " small { (r.annee) " · " (r.bateau) } } } }
                    }
                    @if !t.competitions.plus_disputees.is_empty() {
                        h3 { "Tes régates fétiches" }
                        ol.top-liste { @for r in &t.competitions.plus_disputees { li { b { (r.fois) "×" } " " (r.nom) " " small { (r.annees.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ")) @if let Some((p, n)) = r.meilleure { " · meilleure : " (place_sur(p, n)) } } } } }
                    }
                }
            }
            h3 #historique { "Historique complet" }
            form.filtres hidden {
                @if saison.is_none() { label { "Année " select name="annee" { option value="" { "Toutes" } @for a in &annees { option value=(a) { (a) } } } } }
                label { "Classe " select name="bateau" { option value="" { "Toutes" } @for c in &t.classes { option value=(c.nom) { (c.nom) } } } }
                label { "Niveau " select name="categorie" { option value="" { "Tous" } @for c in Categorie::TOUTES { option value=(c.cle()) { (c.libelle()) } } } }
                output name="compte" {}
            }
            div.liste #liste-regates { @for e in &entrees { (ligne_histo(d, e)) } }
        }))
        (feuille("geographie", "fond-brume", "Géographie", "04", html! { (pluriel(t.geo.sites as u64, "plan d'eau", "plans d'eau")) }, "Partout où tu as pris un départ.", html! {
            @if t.geo.localisees > 0 {
                div #carte .carte.grande {}
                script #lieux type="application/json" { (PreEscaped(serde_json::to_string(&lieux_json).unwrap_or_default().replace("</", "<\\/"))) }
            } @else if en_cours(&p.etat) {
                p.lire { "La carte se construit pendant la collecte détaillée…" }
            }
            div.chiffres {
                (chiffre(t.geo.sites.to_string(), "Sites de navigation", None))
                (chiffre(t.geo.villes.to_string(), "Villes", None))
                (chiffre(t.geo.pays.len().to_string(), "Pays", Some(t.geo.pays.join(", "))))
                (chiffre(format!("{} km", milliers(t.geo.distance_km.round() as u64)), "Parcourus entre régates", Some("à vol d'oiseau, d'une régate à la suivante".into())))
                @if let Some((l, n)) = &t.geo.plus_frequente { (chiffre(l.clone(), "Plan d'eau favori", Some(pluriel(*n as u64, "régate", "régates")))) }
            }
            @if !t.geo.lieux.is_empty() {
                h3 { "Régates par plan d'eau" }
                (horizontales(&t.geo.lieux.iter().take(12).map(|l| (l.lieu.libelle.clone(), l.regates as f64, l.regates.to_string())).collect::<Vec<_>>()))
            }
        }))
        @if t.rival.is_some() || t.coequipier.is_some() {
            (feuille("rival", "fond-jaune", "Sur l'eau", "05", html! { "Têtes connues" }, "Ceux que tu croises le plus souvent.", html! {
                div.deux {
                    @if let Some(r) = &t.rival {
                        div.gros {
                            span.kicker { "Ton rival" }
                            span.place { (r.nom) }
                            span { "Croisé " (pluriel(r.rencontres as u64, "fois", "fois")) " · tu as fini devant " (r.devant) " fois, derrière " (r.derriere) " fois." }
                        }
                    }
                    @if let Some(c) = &t.coequipier {
                        div.gros {
                            span.kicker { "Ton coéquipier" }
                            span.place { (c.nom) }
                            span { (pluriel(c.regates as u64, "régate", "régates")) " sur le même bateau." }
                        }
                    }
                }
            }))
        }
        }
        @if !t.progression.saisons.is_empty() {
            (progression(&t))
        }
    };
    page(
        Page {
            titre: &titre_page,
            description: &format!("Le parcours en régate de {nom} : {} régates, {} victoires, {} podiums.", g.regates, g.victoires, g.podiums),
            chemin: &base,
            noindex: true,
            carte: t.geo.localisees > 0,
            scripts: &["js/profil.js"],
            og_image: defaut.map(|s| format!("{base}/story/{s}.png")),
            jsonld: None,
        },
        corps,
    )
}

fn progression(t: &Tableau) -> Markup {
    let s = &t.progression.saisons;
    let et: Vec<String> = s.iter().map(|x| x.annee.to_string()).collect();
    let entier = |v: f64| format!("{}", v.round() as i64);
    let r = &t.progression.repartition;
    html! {
        (feuille("progression", "fond-papier", "Progression", "06", html! { "Saison après saison" }, "Ton évolution sur toute la carrière.", html! {
            @if let Some(m) = t.progression.meilleure_saison { p.lire { "Ta meilleure saison : " b { (m) } " (meilleure position moyenne dans la flotte, en tenant compte du niveau des régates)." } }
            div.deux {
                div { h3 { "Régates par année" } (barres("Régates par année", &et, &[("Régates", s.iter().map(|x| x.regates as f64).collect())], &entier)) }
                div { h3 { "Manches par année" } (barres("Manches par année", &et, &[("Manches", s.iter().map(|x| x.manches as f64).collect())], &entier)) }
            }
            div.deux {
                div { h3 { "Victoires et podiums" } (barres("Victoires et podiums par année", &et, &[("Victoires", s.iter().map(|x| x.victoires as f64).collect()), ("Podiums", s.iter().map(|x| x.podiums as f64).collect())], &entier)) }
                div {
                    h3 { "Position moyenne dans la flotte" }
                    @if let Some(c) = courbe_relative("Position moyenne par année", &s.iter().map(|x| (x.annee.to_string(), x.place_relative_moyenne)).collect::<Vec<_>>()) { (c) } @else { p.discret { "Il faut au moins deux saisons classées." } }
                }
            }
            h3 { "Comparaison des saisons" }
            div.tableau-defile {
                table.donnees {
                    thead { tr { th { "Saison" } th { "Régates" } th { "Manches" } th { "Victoires" } th { "Podiums" } th { "Position moy." } } }
                    tbody { @for x in s.iter().rev() { tr class=[(Some(x.annee) == t.progression.meilleure_saison).then_some("meilleure")] { th { (x.annee) } td { (x.regates) } td { (x.manches) } td { (x.victoires) } td { (x.podiums) } td { (top(x.place_relative_moyenne)) } } } }
                }
            }
            h3 { "Répartition de tes places" }
            (barres("Répartition des places", &["1er", "2e", "3e", "4–5e", "6–10e", "11e et +"].map(String::from), &[("Régates", r.iter().map(|x| *x as f64).collect())], &entier))
        }))
    }
}

/// Place relative d'une entrée, utile aux autres pages.
pub fn rel(e: &Entry) -> Option<f64> {
    place(e).map(relative)
}
