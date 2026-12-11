//! Wrapped : des écrans plein écran façon stories, pour la saison ou la carrière.

use super::composants::*;
use crate::assets::url;
use crate::model::{titre, Profil};
use crate::stats::Tableau;
use maud::{html, Markup, DOCTYPE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fond {
    Bleu,
    Corail,
    Menthe,
    Jaune,
    Brume,
    Encre,
}

impl Fond {
    pub fn classe(&self) -> &'static str {
        match self {
            Fond::Bleu => "f-bleu",
            Fond::Corail => "f-corail",
            Fond::Menthe => "f-menthe",
            Fond::Jaune => "f-jaune",
            Fond::Brume => "f-brume",
            Fond::Encre => "f-encre",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ecran {
    pub cle: &'static str,
    pub fond: Fond,
    pub surtitre: String,
    pub chiffre: Option<String>,
    pub texte: String,
    pub detail: Option<String>,
}

fn ecran(cle: &'static str, fond: Fond, surtitre: impl Into<String>, chiffre: Option<String>, texte: impl Into<String>, detail: Option<String>) -> Ecran {
    Ecran { cle, fond, surtitre: surtitre.into(), chiffre, texte: texte.into(), detail }
}

fn signe(n: i64) -> String {
    if n > 0 { format!("+{n}") } else { n.to_string() }
}

/// Écrans du Wrapped ; un écran n'existe que si sa donnée existe.
pub fn ecrans(p: &Profil, t: &Tableau, precedente: Option<&Tableau>, saison: Option<i32>) -> Vec<Ecran> {
    let g = &t.generales;
    let nom = p.nom_complet();
    let mut v = vec![];
    let quand = saison.map(|s| format!("en {s}")).unwrap_or_else(|| "en carrière".into());
    v.push(match saison {
        Some(s) => ecran("intro", Fond::Bleu, format!("SailStats · Wrapped {s}"), None, format!("Ta saison {s} sur l'eau"), Some(format!("{nom}{}", p.club.as_deref().map(|c| format!(" · {c}")).unwrap_or_default()))),
        None => ecran("intro", Fond::Bleu, "SailStats · Wrapped carrière", None, "Toute ta carrière en régate", Some(format!("{nom}{}", p.club.as_deref().map(|c| format!(" · {c}")).unwrap_or_default()))),
    });
    if saison.is_none() && g.saisons > 0 {
        v.push(ecran("saisons", Fond::Encre, "Fidèle au poste", Some(g.saisons.to_string()), if g.saisons > 1 { "saisons de compétition" } else { "saison de compétition" }, g.premiere_annee.map(|a| format!("Ta première régate FFVoile date de {a}."))));
    }
    let comparaison = precedente.filter(|p| p.generales.regates > 0).map(|p| {
        let d = g.regates as i64 - p.generales.regates as i64;
        let s = saison.unwrap_or(0) - 1;
        match d {
            0 => format!("Autant qu'en {s}."),
            d => format!("{} régate{} par rapport à {s}.", signe(d), if d.abs() > 1 { "s" } else { "" }),
        }
    });
    let manches = (g.manches > 0).then(|| format!("et {} courues", pluriel(g.manches as u64, "manche", "manches")));
    v.push(ecran("regates", Fond::Corail, format!("Sur la ligne de départ {quand}"), Some(milliers(g.regates as u64)), if g.regates > 1 { "régates" } else { "régate" }, [manches, comparaison].into_iter().flatten().reduce(|a, b| format!("{a}. {b}"))));
    if g.jours_sur_l_eau > 0 {
        v.push(ecran("jours", Fond::Menthe, "Le compteur tourne", Some(milliers(g.jours_sur_l_eau as u64)), if g.jours_sur_l_eau > 1 { "jours de régate" } else { "jour de régate" }, Some(format!("{} concurrents affrontés au total.", milliers(g.concurrents as u64)))));
    }
    if let Some(c) = t.classes.first() {
        let autres: Vec<&str> = t.classes.iter().skip(1).take(4).map(|c| c.nom.as_str()).collect();
        let surtitre = if saison.is_some() { "Ta classe de l'année" } else { "Ta classe de cœur" };
        let detail = if autres.is_empty() { format!("{} sur ce bateau.", pluriel(c.regates as u64, "régate", "régates")) } else { format!("{} · et aussi : {}{}", pluriel(c.regates as u64, "régate", "régates"), autres.join(", "), if t.classes.len() > 5 { "…" } else { "" }) };
        v.push(ecran("classe", Fond::Jaune, surtitre, Some(c.nom.clone()), format!("{} au total", pluriel(t.classes.len() as u64, "classe", "classes")), Some(detail)));
    }
    if let Some(m) = &g.meilleur {
        v.push(ecran("meilleur", Fond::Encre, "Ton coup d'éclat", Some(ordinal(m.place)), format!("sur {} bateaux · {}", m.sur, m.nom), Some(format!("{} · {} · {}", m.annee, m.bateau, m.categorie.libelle()))));
    }
    if g.podiums > 0 {
        v.push(ecran("podiums", Fond::Corail, "La boîte, tu connais", Some(g.podiums.to_string()), if g.podiums > 1 { "podiums" } else { "podium" }, Some(format!("dont {} · {} dans le top 10", pluriel(g.victoires as u64, "victoire", "victoires"), g.top10))));
    }
    let ch = &t.competitions;
    if saison.is_none() && ch.france + ch.europe + ch.monde > 0 {
        let mut parts = vec![];
        if ch.france > 0 { parts.push(format!("{} de France", ch.france)); }
        if ch.europe > 0 { parts.push(format!("{} d'Europe", ch.europe)); }
        if ch.monde > 0 { parts.push(format!("{} du Monde", ch.monde)); }
        let podiums = ch.podiums_france + ch.podiums_europe + ch.podiums_monde;
        v.push(ecran("championnats", Fond::Bleu, "Dans la cour des grands", Some((ch.france + ch.europe + ch.monde).to_string()), "championnats disputés", Some(format!("{}{}", parts.join(" · "), if podiums > 0 { format!(" — {} sur le podium", podiums) } else { String::new() }))));
    }
    if saison.is_none() {
        if let Some(a) = t.progression.meilleure_saison {
            let s = t.progression.saisons.iter().find(|s| s.annee == a);
            v.push(ecran("meilleure-saison", Fond::Menthe, "Ta plus belle saison", Some(a.to_string()), "", s.map(|s| format!("{} · {} · {} en moyenne", pluriel(s.regates as u64, "régate", "régates"), pluriel(s.podiums as u64, "podium", "podiums"), top(s.place_relative_moyenne)))));
        }
    }
    if let Some((lieu, n)) = &t.geo.plus_frequente {
        let mut d = vec![pluriel(t.geo.sites as u64, "plan d'eau", "plans d'eau")];
        if t.geo.pays.len() > 1 { d.push(format!("{} pays", t.geo.pays.len())); }
        if t.geo.distance_km >= 1.0 { d.push(format!("{} km de route entre tes régates", milliers(t.geo.distance_km.round() as u64))); }
        v.push(ecran("lieux", Fond::Brume, "Ton jardin", Some(lieu.clone()), format!("{} ici", pluriel(*n as u64, "régate", "régates")), Some(d.join(" · "))));
    }
    if let Some(r) = &t.rival {
        let bilan = match r.devant.cmp(&r.derriere) {
            std::cmp::Ordering::Greater => "Avantage toi.",
            std::cmp::Ordering::Less => "Avantage à l'autre… pour l'instant.",
            std::cmp::Ordering::Equal => "Égalité parfaite.",
        };
        v.push(ecran("rival", Fond::Jaune, "Ton rival", Some(r.nom.clone()), format!("croisé {} fois", r.rencontres), Some(format!("Devant {} fois, derrière {} fois. {bilan}", r.devant, r.derriere))));
    }
    if let (Some(s), Some(p)) = (saison, precedente) {
        if let (Some(a), Some(b)) = (g.place_relative_moyenne, p.generales.place_relative_moyenne) {
            let gain = ((b - a) * 100.0).round() as i64;
            let texte = if gain > 0 { format!("Tu as gagné {gain} points de flotte") } else if gain < 0 { format!("{} points de flotte en moins", -gain) } else { "Stable comme un quillard".into() };
            v.push(ecran("progression", Fond::Menthe, format!("{} contre {}", s, s - 1), Some(top(Some(a))), texte, Some(format!("Ta position moyenne dans la flotte, contre {} en {}.", top(Some(b)), s - 1))));
        }
    }
    v.push(ecran("archetype", Fond::Corail, "Ton profil de régatier", Some(t.archetype.titre().to_string()), t.archetype.phrase(), None));
    v.push(ecran("recap", Fond::Encre, "À partager", None, "Ta story est prête", Some("Télécharge-la ou partage-la directement.".into())));
    v
}

pub fn page(p: &Profil, ecrans: &[Ecran], cle: &str, saison: Option<i32>) -> String {
    let base = format!("/p/{}", p.licence);
    let png = format!("{base}/story/{cle}.png");
    let titre_page = match saison { Some(s) => format!("Wrapped {s} de {} — SailStats", p.nom_complet()), None => format!("Wrapped carrière de {} — SailStats", p.nom_complet()) };
    let corps: Markup = html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                title { (titre_page) }
                meta name="robots" content="noindex";
                meta name="description" content="Le Wrapped de régate, à partager.";
                meta property="og:title" content=(titre_page);
                meta property="og:image" content={ (crate::SITE) (png) };
                meta property="og:type" content="website";
                meta name="twitter:card" content="summary_large_image";
                meta name="theme-color" content="#1e252b";
                link rel="icon" href="/favicon.svg" type="image/svg+xml";
                link rel="stylesheet" href=(url("css/site.css"));
                link rel="stylesheet" href=(url("css/wrapped.css"));
            }
            body.wrapped {
                main.stories #stories data-png=(png) data-nom=(format!("sailstats-{}-{}.png", p.licence, cle)) {
                    div.barres aria-hidden="true" { @for _ in ecrans { span { i {} } } }
                    a.fermer href=(base) aria-label="Fermer le Wrapped" { "×" }
                    @for (i, e) in ecrans.iter().enumerate() {
                        section class={"ecran " (e.fond.classe())} data-ecran=(e.cle) aria-hidden=[(i > 0).then_some("true")] {
                            div.ecran-corps {
                                p.e-surtitre { (e.surtitre) }
                                @if let Some(c) = &e.chiffre {
                                    p class={"e-chiffre" @if c.chars().count() > 9 { " long" }} { (c) }
                                }
                                @if !e.texte.is_empty() { p.e-texte { (e.texte) } }
                                @if let Some(d) = &e.detail { p.e-detail { (d) } }
                                @if e.cle == "recap" {
                                    img.e-story src=(png) alt="Ta story SailStats" width="1080" height="1920";
                                    div.e-actions {
                                        button.bouton #partager type="button" hidden { "Partager" }
                                        a.bouton.secondaire #telecharger href=(png) download=(format!("sailstats-{}-{}.png", p.licence, cle)) { "Télécharger" }
                                        a.bouton.secondaire href=(base) { "Voir toutes mes stats" }
                                    }
                                }
                            }
                            p.e-marque { "SAIL" b { "STATS." } " " span { (titre(&p.prenom)) } }
                        }
                    }
                    button.zone.precedent type="button" aria-label="Écran précédent" {}
                    button.zone.suivant type="button" aria-label="Écran suivant" {}
                }
                script src=(url("js/wrapped.js")) {}
            }
        }
    };
    corps.into_string()
}
