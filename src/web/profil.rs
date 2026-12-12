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
            Some(0) | None => (crate::langue::t("Collecte en préparation…", "Getting ready to collect…")).into(),
            Some(1) => (crate::langue::t("Tu es le prochain dans la file d'attente.", "You're next in the queue.")).into(),
            Some(n) => if crate::langue::en() { format!("{n} profiles to process before yours.") } else { format!("{n} profils à traiter avant le tien.") },
        },
        EtatCollecte::Rapide => (crate::langue::t("Récupération de tes résultats saison par saison…", "Fetching your results season by season…")).into(),
        EtatCollecte::Detail { faits, total } => if crate::langue::en() { format!("Regatta details: {faits} of {total} (races, opponents, venues)…") } else { format!("Détail des régates : {faits} sur {total} (manches, adversaires, lieux)…") },
        EtatCollecte::Pret => (crate::langue::t("À jour.", "Up to date.")).into(),
        EtatCollecte::Echec(_) => (crate::langue::t("La FFVoile n'a pas répondu ; nouvel essai automatique dans une heure. Les données déjà récupérées restent affichées.", "The FFVoile did not respond; it will retry automatically in an hour. Data already collected stays visible.")).into(),
        EtatCollecte::Introuvable => (crate::langue::t("Aucun résultat FFVoile.", "No FFVoile results.")).into(),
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
        Page { titre: (crate::langue::t("Collecte en cours — SailStats", "Collecting — SailStats")), description: (crate::langue::t("SailStats récupère tes résultats FFVoile.", "SailStats is fetching your FFVoile results.")), chemin: "/", noindex: true, scripts: &["js/profil.js"], ..Default::default() },
        html! {
            section.sheet.attente {
                div.section-top { span.kicker { "Licence " (p.licence) } span.index-mark { "⏳" } }
                div.message {
                    h1.heading { @if p.nom.is_empty() { (crate::langue::t("On hisse les voiles", "Hoisting the sails")) } @else { (p.nom_complet()) } }
                    p { (crate::langue::t("SailStats interroge la FFVoile, une requête par seconde pour ne pas la surcharger. Tes premiers chiffres arrivent en quelques secondes ; le détail (manches, adversaires, carte) peut prendre quelques minutes si tu as beaucoup couru.", "SailStats is querying the FFVoile, one request per second so as not to overload it. Your first numbers arrive within seconds; the details (races, opponents, map) can take a few minutes if you have raced a lot.")) }
                    (bandeau(p, position))
                    noscript { p { (crate::langue::t("Recharge la page dans quelques instants.", "Reload the page in a few moments.")) } }
                }
            }
        },
    )
}

pub fn page_message(titre_page: &str, titre: &str, texte: Markup) -> String {
    page(
        Page { titre: titre_page, description: titre, chemin: "/", noindex: true, ..Default::default() },
        html! { section.sheet { div.message { h1.heading { (titre) } (texte) p { a.bouton href=(crate::langue::lien("/")) { (crate::langue::t("Nouvelle recherche", "New search")) } } } } },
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
                    @if nb_manches > 0 { " · " (pluriel(nb_manches as u64, crate::langue::t("manche", "race"), crate::langue::t("manches", "races"))) }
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
    let base = format!("{}/p/{}", crate::langue::p(), p.licence);
    let nom = p.nom_complet();
    let entrees: Vec<&Entry> = d.entrees.iter().filter(|e| saison.is_none_or(|s| e.annee == s)).rev().collect();
    let lieux_json: Vec<serde_json::Value> = t
        .geo
        .lieux
        .iter()
        .map(|l| serde_json::json!({"lat": l.lieu.lat, "lon": l.lieu.lon, "titre": l.lieu.libelle, "sous": format!("{} · {}", pluriel(l.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas")), l.noms.iter().rev().take(3).cloned().collect::<Vec<_>>().join(", ")), "n": l.regates}))
        .collect();
    let titre_page = match saison { Some(s) => if crate::langue::en() { format!("{nom} — {s} season — SailStats") } else { format!("{nom} — saison {s} — SailStats") }, None => format!("{nom} — SailStats") };
    let corps = html! {
        // Couverture
        section.sheet.cover.profil-cover {
            div.cover-left {
                div.cover-issue { span { "Licence " (p.licence) } span.slash {} span { @match saison { Some(s) => { (crate::langue::t("Saison ", "Season ")) (s) }, None => (crate::langue::t("Toute la carrière", "Whole career")) } } }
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
                            (pluriel(g.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) " · " (pluriel(g.manches as u64, crate::langue::t("manche", "race"), crate::langue::t("manches", "races"))) " · " (pluriel(t.classes.len() as u64, "classe", "classes"))
                            @if saison.is_none() { " · " (pluriel(g.saisons as u64, crate::langue::t("saison", "season"), crate::langue::t("saisons", "seasons"))) }
                        }
                        (bandeau(p, position))
                        div.actions {
                            @if let Some(s) = defaut { a.bouton href={ (base) "/wrapped/" (s) } { (crate::langue::t("Mon Wrapped ", "My Wrapped ")) (s) } }
                            a.bouton.secondaire href={ (base) "/wrapped/carriere" } { (crate::langue::t("Wrapped carrière", "Career Wrapped")) }
                        }
                    }
                }
            }
            div.cover-right {
                div.portrait.initiales aria-hidden="true" { (p.initiales()) }
                div.pastille { b { (g.victoires) } span { @if g.victoires > 1 { (crate::langue::t("victoires", "wins")) } @else { (crate::langue::t("victoire", "win")) } } }
            }
        }
        nav.saisons aria-label=(crate::langue::t("Saisons", "Seasons")) {
            a href=(base) aria-current=[saison.is_none().then_some("page")] { (crate::langue::t("Carrière", "Career")) }
            @for a in &annees { a href={ (base) "/saison/" (a) } aria-current=[(saison == Some(*a)).then_some("page")] { (a) } }
            @if !en_cours(&p.etat) {
                form.maj method="post" action={ (base) "/maj" } { button.lien type="submit" { (crate::langue::t("↻ Mettre à jour", "↻ Update")) } }
            }
        }
        @if g.regates == 0 {
            section.sheet { div.message { h2.heading { (crate::langue::t("Pas encore de régate", "No regatta yet")) } p { (crate::langue::t("Aucune régate trouvée pour cette période. Les résultats apparaissent dès que la FFVoile les publie.", "No regatta found for this period. Results appear as soon as the FFVoile publishes them.")) } } }
        } @else {
        (feuille("chiffres", "fond-papier", crate::langue::t("Statistiques générales", "Overview"), "01", html! { (crate::langue::t("En chiffres", "In numbers")) }, crate::langue::t("L'essentiel de ton parcours, toutes classes confondues.", "The essentials of your racing, across every class."), html! {
            div.chiffres {
                (chiffre(milliers(g.regates as u64), crate::langue::t("Régates", "Regattas"), saison.is_none().then(|| if crate::langue::en() { format!("over {}", pluriel(g.saisons as u64, crate::langue::t("saison", "season"), crate::langue::t("saisons", "seasons"))) } else { format!("sur {}", pluriel(g.saisons as u64, crate::langue::t("saison", "season"), crate::langue::t("saisons", "seasons"))) })))
                (chiffre(milliers(g.manches as u64), crate::langue::t("Manches", "Races"), (g.manches_non_classees > 0).then(|| if crate::langue::en() { format!("including {} unranked (DNF, DNS…)", g.manches_non_classees) } else { format!("dont {} non classées (DNF, DNS…)", g.manches_non_classees) })))
                (chiffre(milliers(g.victoires as u64), crate::langue::t("Victoires", "Wins"), Some(pct(g.pct_victoires))))
                (chiffre(milliers(g.podiums as u64), crate::langue::t("Podiums", "Podiums"), Some(pct(g.pct_podiums))))
                (chiffre(milliers(g.top5 as u64), "Top 5", None))
                (chiffre(milliers(g.top10 as u64), "Top 10", None))
                (chiffre(g.place_moyenne.map(|x| decimal(x, 1)).unwrap_or("—".into()), crate::langue::t("Place moyenne", "Average place"), Some(if crate::langue::en() { format!("{} of the fleet on average", top(g.place_relative_moyenne)) } else { format!("{} de la flotte en moyenne", top(g.place_relative_moyenne)) })))
                (chiffre(g.place_moyenne_manche.map(|x| decimal(x, 1)).unwrap_or("—".into()), crate::langue::t("Place moyenne en manche", "Average race place"), None))
                (chiffre(milliers(g.jours_sur_l_eau as u64), crate::langue::t("Jours de régate", "Racing days"), None))
                (chiffre(milliers(g.concurrents as u64), crate::langue::t("Concurrents affrontés", "Opponents faced"), g.concurrents_differents.map(|n| if crate::langue::en() { format!("{} different sailors", milliers(n as u64)) } else { format!("{} régatiers différents", milliers(n as u64)) })))
                @if saison.is_none() {
                    @if let Some((a, n)) = g.annee_plus_active { (chiffre(a.to_string(), crate::langue::t("Année la plus active", "Most active year"), Some(pluriel(n as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))))) }
                    @if let Some(a) = g.premiere_annee { (chiffre(a.to_string(), crate::langue::t("Première saison", "First season"), None)) }
                }
            }
            @if let Some(m) = &g.meilleur {
                div.meilleur {
                    span.kicker { (crate::langue::t("Meilleur résultat", "Best result")) }
                    b { (place_sur(m.place, m.sur)) }
                    span { (m.nom) " " (m.annee) " · " (m.bateau) } span class={(crate::langue::t("niveau ", "level ")) (m.categorie.cle())} { (m.categorie.libelle()) }
                }
            }
        }))
        (feuille("classes", "fond-menthe", crate::langue::t("Par classe", "By class"), "02", html! { (pluriel(t.classes.len() as u64, "classe", "classes")) }, crate::langue::t("Les bateaux sur lesquels tu as couru, et ce que tu y as fait.", "The boats you have raced, and what you did on them."), html! {
            @if let Some(c) = t.classes.first() { p.lire { (crate::langue::t("Ta classe la plus pratiquée : ", "Your most sailed class: ")) b { (c.nom) } " (" (pluriel(c.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) ")." } }
            div.tableau-defile {
                table.donnees {
                    thead { tr { th { (crate::langue::t("Classe", "Class")) } th { (crate::langue::t("Régates", "Regattas")) } th { (crate::langue::t("Manches", "Races")) } th { (crate::langue::t("Victoires", "Wins")) } th { (crate::langue::t("Podiums", "Podiums")) } th { (crate::langue::t("Meilleure place", "Best place")) } th { (crate::langue::t("Place moy.", "Avg place")) } th { (crate::langue::t("Position moy.", "Avg position")) } } }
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
                h3 { (crate::langue::t("Comparaison : où tu finis dans la flotte", "Comparison: where you finish in the fleet")) }
                p.discret { (crate::langue::t("Plus la barre est longue, plus tu finis devant (100 % = toujours premier).", "The longer the bar, the further ahead you finish (100% = always first).")) }
                (horizontales(&t.classes.iter().filter_map(|c| Some((c.nom.clone(), 1.0 - c.place_relative_moyenne?, top(c.place_relative_moyenne)))).collect::<Vec<_>>()))
            }
        }))
        (feuille("competitions", "fond-papier", crate::langue::t("Par compétition", "By competition"), "03", html! { (crate::langue::t("Palmarès", "Honours")) }, crate::langue::t("Championnats, niveaux de compétition et régates fétiches.", "Championships, competition levels and favourite regattas."), html! {
            div.chiffres {
                (chiffre(t.competitions.france.to_string(), crate::langue::t("Championnats de France", "French Championships"), Some(pluriel(t.competitions.podiums_france as u64, "podium", "podiums"))))
                (chiffre(t.competitions.europe.to_string(), crate::langue::t("Championnats d'Europe", "European Championships"), Some(pluriel(t.competitions.podiums_europe as u64, "podium", "podiums"))))
                (chiffre(t.competitions.monde.to_string(), crate::langue::t("Championnats du Monde", "World Championships"), Some(pluriel(t.competitions.podiums_monde as u64, "podium", "podiums"))))
            }
            p.source { (crate::langue::t("Europe et Monde : repérés d'après le niveau international et le nom de la régate, seulement s'ils sont enregistrés à la FFVoile.", "Europeans and Worlds: identified from the international level and the regatta name, only if they are recorded at the FFVoile.")) }
            div.deux {
                div {
                    h3 { (crate::langue::t("Par niveau", "By level")) }
                    table.donnees { thead { tr { th { (crate::langue::t("Niveau", "Level")) } th { (crate::langue::t("Régates", "Regattas")) } th { (crate::langue::t("Victoires", "Wins")) } th { (crate::langue::t("Podiums", "Podiums")) } } }
                        tbody { @for c in &t.competitions.par_categorie { tr { th { span class={(crate::langue::t("niveau ", "level ")) (c.categorie.cle())} { (c.categorie.libelle()) } } td { (c.regates) } td { (c.victoires) } td { (c.podiums) } } } } }
                }
                div {
                    @if !t.competitions.meilleures_championnat.is_empty() {
                        h3 { (crate::langue::t("Meilleures performances en championnat", "Best championship results")) }
                        ol.top-liste { @for r in &t.competitions.meilleures_championnat { li { b { (place_sur(r.place, r.sur)) } " " (r.nom) " " small { (r.annee) " · " (r.bateau) } } } }
                    }
                    @if !t.competitions.plus_disputees.is_empty() {
                        h3 { (crate::langue::t("Tes régates fétiches", "Your favourite regattas")) }
                        ol.top-liste { @for r in &t.competitions.plus_disputees { li { b { (r.fois) "×" } " " (r.nom) " " small { (r.annees.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ")) @if let Some((p, n)) = r.meilleure { (crate::langue::t(" · meilleure : ", " · best: ")) (place_sur(p, n)) } } } } }
                    }
                }
            }
            h3 #historique { (crate::langue::t("Historique complet", "Full history")) }
            form.filtres hidden {
                @if saison.is_none() { label { (crate::langue::t("Année ", "Year ")) select name="annee" { option value="" { (crate::langue::t("Toutes", "All")) } @for a in &annees { option value=(a) { (a) } } } } }
                label { (crate::langue::t("Classe ", "Class ")) select name="bateau" { option value="" { (crate::langue::t("Toutes", "All")) } @for c in &t.classes { option value=(c.nom) { (c.nom) } } } }
                label { (crate::langue::t("Niveau ", "Level ")) select name="categorie" { option value="" { (crate::langue::t("Tous", "All")) } @for c in Categorie::TOUTES { option value=(c.cle()) { (c.libelle()) } } } }
                output name="compte" {}
            }
            div.liste #liste-regates { @for e in &entrees { (ligne_histo(d, e)) } }
        }))
        (feuille("geographie", "fond-brume", crate::langue::t("Géographie", "Geography"), "04", html! { (pluriel(t.geo.sites as u64, crate::langue::t("plan d'eau", "sailing venue"), crate::langue::t("plans d'eau", "sailing venues"))) }, crate::langue::t("Partout où tu as pris un départ.", "Everywhere you have started a race."), html! {
            @if t.geo.localisees > 0 {
                div #carte .carte.grande {}
                script #lieux type="application/json" { (PreEscaped(serde_json::to_string(&lieux_json).unwrap_or_default().replace("</", "<\\/"))) }
            } @else if en_cours(&p.etat) {
                p.lire { (crate::langue::t("La carte se construit pendant la collecte détaillée…", "The map is being built during the detailed collection…")) }
            }
            div.chiffres {
                (chiffre(t.geo.sites.to_string(), crate::langue::t("Sites de navigation", "Sailing venues"), None))
                (chiffre(t.geo.villes.to_string(), crate::langue::t("Villes", "Towns"), None))
                (chiffre(t.geo.pays.len().to_string(), crate::langue::t("Pays", "Countries"), Some(t.geo.pays.join(", "))))
                (chiffre(format!("{} km", milliers(t.geo.distance_km.round() as u64)), crate::langue::t("Parcourus entre régates", "Travelled between regattas"), Some((crate::langue::t("à vol d'oiseau, d'une régate à la suivante", "as the crow flies, from one regatta to the next")).into())))
                @if let Some((l, n)) = &t.geo.plus_frequente { (chiffre(l.clone(), crate::langue::t("Plan d'eau favori", "Favourite venue"), Some(pluriel(*n as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))))) }
            }
            @if !t.geo.lieux.is_empty() {
                h3 { (crate::langue::t("Régates par plan d'eau", "Regattas by venue")) }
                (horizontales(&t.geo.lieux.iter().take(12).map(|l| (l.lieu.libelle.clone(), l.regates as f64, l.regates.to_string())).collect::<Vec<_>>()))
            }
        }))
        @if t.rival.is_some() || t.coequipier.is_some() {
            (feuille("rival", "fond-jaune", crate::langue::t("Sur l'eau", "On the water"), "05", html! { (crate::langue::t("Têtes connues", "Familiar faces")) }, crate::langue::t("Ceux que tu croises le plus souvent.", "The people you race against most often."), html! {
                div.deux {
                    @if let Some(r) = &t.rival {
                        div.gros {
                            span.kicker { (crate::langue::t("Ton rival", "Your rival")) }
                            span.place { (r.nom) }
                            span { (crate::langue::t("Croisé ", "Met ")) (pluriel(r.rencontres as u64, crate::langue::t("fois", "time"), crate::langue::t("fois", "times"))) (crate::langue::t(" · tu as fini devant ", " · you finished ahead ")) (r.devant) (crate::langue::t(" fois, derrière ", " times, behind ")) (r.derriere) (crate::langue::t(" fois.", " times.")) }
                        }
                    }
                    @if let Some(c) = &t.coequipier {
                        div.gros {
                            span.kicker { (crate::langue::t("Ton coéquipier", "Your crewmate")) }
                            span.place { (c.nom) }
                            span { (pluriel(c.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) (crate::langue::t(" sur le même bateau.", " on the same boat.")) }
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
            description: &(if crate::langue::en() { format!("{nom}'s racing record: {} regattas, {} wins, {} podiums.", g.regates, g.victoires, g.podiums) } else { format!("Le parcours en régate de {nom} : {} régates, {} victoires, {} podiums.", g.regates, g.victoires, g.podiums) }),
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
        (feuille("progression", "fond-papier", crate::langue::t("Progression", "Progress"), "06", html! { (crate::langue::t("Saison après saison", "Season after season")) }, crate::langue::t("Ton évolution sur toute la carrière.", "How you've grown over your whole career."), html! {
            @if let Some(m) = t.progression.meilleure_saison { p.lire { (crate::langue::t("Ta meilleure saison : ", "Your best season: ")) b { (m) } (crate::langue::t(" (meilleure position moyenne dans la flotte, en tenant compte du niveau des régates).", " (best average position in the fleet, taking the level of the regattas into account).")) } }
            div.deux {
                div { h3 { (crate::langue::t("Régates par année", "Regattas by year")) } (barres(crate::langue::t("Régates par année", "Regattas by year"), &et, &[((crate::langue::t("Régates", "Regattas")), s.iter().map(|x| x.regates as f64).collect())], &entier)) }
                div { h3 { (crate::langue::t("Manches par année", "Races by year")) } (barres(crate::langue::t("Manches par année", "Races by year"), &et, &[((crate::langue::t("Manches", "Races")), s.iter().map(|x| x.manches as f64).collect())], &entier)) }
            }
            div.deux {
                div { h3 { (crate::langue::t("Victoires et podiums", "Wins and podiums")) } (barres(crate::langue::t("Victoires et podiums par année", "Wins and podiums by year"), &et, &[((crate::langue::t("Victoires", "Wins")), s.iter().map(|x| x.victoires as f64).collect()), ((crate::langue::t("Podiums", "Podiums")), s.iter().map(|x| x.podiums as f64).collect())], &entier)) }
                div {
                    h3 { (crate::langue::t("Position moyenne dans la flotte", "Average position in the fleet")) }
                    @if let Some(c) = courbe_relative(crate::langue::t("Position moyenne par année", "Average position by year"), &s.iter().map(|x| (x.annee.to_string(), x.place_relative_moyenne)).collect::<Vec<_>>()) { (c) } @else { p.discret { (crate::langue::t("Il faut au moins deux saisons classées.", "At least two ranked seasons are needed.")) } }
                }
            }
            h3 { (crate::langue::t("Comparaison des saisons", "Season comparison")) }
            div.tableau-defile {
                table.donnees {
                    thead { tr { th { (crate::langue::t("Saison", "Season")) } th { (crate::langue::t("Régates", "Regattas")) } th { (crate::langue::t("Manches", "Races")) } th { (crate::langue::t("Victoires", "Wins")) } th { (crate::langue::t("Podiums", "Podiums")) } th { (crate::langue::t("Position moy.", "Avg position")) } } }
                    tbody { @for x in s.iter().rev() { tr class=[(Some(x.annee) == t.progression.meilleure_saison).then_some("meilleure")] { th { (x.annee) } td { (x.regates) } td { (x.manches) } td { (x.victoires) } td { (x.podiums) } td { (top(x.place_relative_moyenne)) } } } }
                }
            }
            h3 { (crate::langue::t("Répartition de tes places", "Breakdown of your places")) }
            (barres(crate::langue::t("Répartition des places", "Breakdown of places"), &["1er", "2e", "3e", "4–5e", "6–10e", (crate::langue::t("11e et +", "11th +"))].map(String::from), &[((crate::langue::t("Régates", "Regattas")), r.iter().map(|x| *x as f64).collect())], &entier))
        }))
    }
}

/// Place relative d'une entrée, utile aux autres pages.
pub fn rel(e: &Entry) -> Option<f64> {
    place(e).map(relative)
}
