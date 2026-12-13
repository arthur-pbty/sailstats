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
    let quand = saison.map(|s| if crate::langue::en() { format!("in {s}") } else { format!("en {s}") }).unwrap_or_else(|| (crate::langue::t("en carrière", "over your career")).into());
    v.push(match saison {
        Some(s) => ecran("intro", Fond::Bleu, format!("SailStats · Wrapped {s}"), None, if crate::langue::en() { format!("Your {s} season on the water") } else { format!("Ta saison {s} sur l'eau") }, Some(format!("{nom}{}", p.club.as_deref().map(|c| format!(" · {c}")).unwrap_or_default()))),
        None => ecran("intro", Fond::Bleu, crate::langue::t("SailStats · Wrapped carrière", "SailStats · Career Wrapped"), None, crate::langue::t("Toute ta carrière en régate", "Your whole racing career"), Some(format!("{nom}{}", p.club.as_deref().map(|c| format!(" · {c}")).unwrap_or_default()))),
    });
    if saison.is_none() && g.saisons > 0 {
        v.push(ecran("saisons", Fond::Encre, crate::langue::t("Fidèle au poste", "Still going strong"), Some(g.saisons.to_string()), if g.saisons > 1 { crate::langue::t("saisons de compétition", "racing seasons") } else { crate::langue::t("saison de compétition", "racing season") }, g.premiere_annee.map(|a| if crate::langue::en() { format!("Your first FFVoile regatta dates from {a}.") } else { format!("Ta première régate FFVoile date de {a}.") })));
    }
    let comparaison = precedente.filter(|p| p.generales.regates > 0).map(|p| {
        let d = g.regates as i64 - p.generales.regates as i64;
        let s = saison.unwrap_or(0) - 1;
        match d {
            0 => if crate::langue::en() { format!("As many as in {s}.") } else { format!("Autant qu'en {s}.") },
            d => if crate::langue::en() { format!("{} regatta{} compared with {s}.", signe(d), if d.abs() > 1 { "s" } else { "" }) } else { format!("{} régate{} par rapport à {s}.", signe(d), if d.abs() > 1 { "s" } else { "" }) },
        }
    });
    let manches = (g.manches > 0).then(|| if crate::langue::en() { format!("and {} sailed", pluriel(g.manches as u64, crate::langue::t("manche", "race"), crate::langue::t("manches", "races"))) } else { format!("et {} courues", pluriel(g.manches as u64, crate::langue::t("manche", "race"), crate::langue::t("manches", "races"))) });
    v.push(ecran("regates", Fond::Corail, if crate::langue::en() { format!("On the start line {quand}") } else { format!("Sur la ligne de départ {quand}") }, Some(milliers(g.regates as u64)), if g.regates > 1 { crate::langue::t("régates", "regattas") } else { crate::langue::t("régate", "regatta") }, [manches, comparaison].into_iter().flatten().reduce(|a, b| format!("{a}. {b}"))));
    if g.jours_sur_l_eau > 0 {
        v.push(ecran("jours", Fond::Menthe, crate::langue::t("Le compteur tourne", "The clock is ticking"), Some(milliers(g.jours_sur_l_eau as u64)), if g.jours_sur_l_eau > 1 { crate::langue::t("jours de régate", "racing days") } else { crate::langue::t("jour de régate", "racing day") }, Some(if crate::langue::en() { format!("{} opponents faced in total.", milliers(g.concurrents as u64)) } else { format!("{} concurrents affrontés au total.", milliers(g.concurrents as u64)) })));
    }
    if let Some(c) = t.classes.first() {
        let autres: Vec<&str> = t.classes.iter().skip(1).take(4).map(|c| c.nom.as_str()).collect();
        let surtitre = if saison.is_some() { crate::langue::t("Ta classe de l'année", "Your class of the year") } else { crate::langue::t("Ta classe de cœur", "Your favourite class") };
        let detail = if autres.is_empty() { if crate::langue::en() { format!("{} on this boat.", pluriel(c.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) } else { format!("{} sur ce bateau.", pluriel(c.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) } } else { if crate::langue::en() { format!("{} · also: {}{}", pluriel(c.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas")), autres.join(", "), if t.classes.len() > 5 { "…" } else { "" }) } else { format!("{} · et aussi : {}{}", pluriel(c.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas")), autres.join(", "), if t.classes.len() > 5 { "…" } else { "" }) } };
        v.push(ecran("classe", Fond::Jaune, surtitre, Some(c.nom.clone()), if crate::langue::en() { format!("{} in total", pluriel(t.classes.len() as u64, crate::langue::t("classe", "class"), crate::langue::t("classes", "classes"))) } else { format!("{} au total", pluriel(t.classes.len() as u64, crate::langue::t("classe", "class"), crate::langue::t("classes", "classes"))) }, Some(detail)));
    }
    if let Some(m) = &g.meilleur {
        v.push(ecran("meilleur", Fond::Encre, crate::langue::t("Ton coup d'éclat", "Your finest hour"), Some(ordinal(m.place)), if crate::langue::en() { format!("out of {} boats · {}", m.sur, m.nom) } else { format!("sur {} bateaux · {}", m.sur, m.nom) }, Some(format!("{} · {} · {}", m.annee, m.bateau, m.categorie.libelle()))));
    }
    if g.podiums > 0 {
        v.push(ecran("podiums", Fond::Corail, crate::langue::t("La boîte, tu connais", "You know the podium"), Some(g.podiums.to_string()), if g.podiums > 1 { "podiums" } else { "podium" }, Some(if crate::langue::en() { format!("including {} · {} in the top 10", pluriel(g.victoires as u64, crate::langue::t("victoire", "win"), crate::langue::t("victoires", "wins")), g.top10) } else { format!("dont {} · {} dans le top 10", pluriel(g.victoires as u64, crate::langue::t("victoire", "win"), crate::langue::t("victoires", "wins")), g.top10) })));
    }
    let ch = &t.competitions;
    if saison.is_none() && ch.france + ch.europe + ch.monde > 0 {
        let mut parts = vec![];
        if ch.france > 0 { parts.push(if crate::langue::en() { format!("{} French", ch.france) } else { format!("{} de France", ch.france) }); }
        if ch.europe > 0 { parts.push(if crate::langue::en() { format!("{} European", ch.europe) } else { format!("{} d'Europe", ch.europe) }); }
        if ch.monde > 0 { parts.push(if crate::langue::en() { format!("{} World", ch.monde) } else { format!("{} du Monde", ch.monde) }); }
        let podiums = ch.podiums_france + ch.podiums_europe + ch.podiums_monde;
        v.push(ecran("championnats", Fond::Bleu, crate::langue::t("Dans la cour des grands", "Playing with the big boys"), Some((ch.france + ch.europe + ch.monde).to_string()), crate::langue::t("championnats disputés", "championships sailed"), Some(format!("{}{}", parts.join(" · "), if podiums > 0 { if crate::langue::en() { format!(" — {} on the podium", podiums) } else { format!(" — {} sur le podium", podiums) } } else { String::new() }))));
    }
    if saison.is_none() {
        if let Some(a) = t.progression.meilleure_saison {
            let s = t.progression.saisons.iter().find(|s| s.annee == a);
            v.push(ecran("meilleure-saison", Fond::Menthe, crate::langue::t("Ta plus belle saison", "Your best season"), Some(a.to_string()), "", s.map(|s| if crate::langue::en() { format!("{} · {} · {} on average", pluriel(s.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas")), pluriel(s.podiums as u64, "podium", "podiums"), top(s.place_relative_moyenne)) } else { format!("{} · {} · {} en moyenne", pluriel(s.regates as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas")), pluriel(s.podiums as u64, "podium", "podiums"), top(s.place_relative_moyenne)) })));
        }
    }
    if let Some((lieu, n)) = &t.geo.plus_frequente {
        let mut d = vec![pluriel(t.geo.sites as u64, crate::langue::t("plan d'eau", "sailing venue"), crate::langue::t("plans d'eau", "sailing venues"))];
        if t.geo.pays.len() > 1 { d.push(if crate::langue::en() { format!("{} countries", t.geo.pays.len()) } else { format!("{} pays", t.geo.pays.len()) }); }
        if t.geo.distance_km >= 1.0 { d.push(if crate::langue::en() { format!("{} km on the road between your regattas", milliers(t.geo.distance_km.round() as u64)) } else { format!("{} km de route entre tes régates", milliers(t.geo.distance_km.round() as u64)) }); }
        v.push(ecran("lieux", Fond::Brume, crate::langue::t("Ton jardin", "Your home waters"), Some(lieu.clone()), if crate::langue::en() { format!("{} here", pluriel(*n as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) } else { format!("{} ici", pluriel(*n as u64, crate::langue::t("régate", "regatta"), crate::langue::t("régates", "regattas"))) }, Some(d.join(" · "))));
    }
    if let Some(r) = &t.rival {
        let bilan = match r.devant.cmp(&r.derriere) {
            std::cmp::Ordering::Greater => crate::langue::t("Avantage toi.", "Advantage you."),
            std::cmp::Ordering::Less => crate::langue::t("Avantage à l'autre… pour l'instant.", "Advantage to them… for now."),
            std::cmp::Ordering::Equal => crate::langue::t("Égalité parfaite.", "Dead even."),
        };
        v.push(ecran("rival", Fond::Jaune, crate::langue::t("Ton rival", "Your rival"), Some(r.nom.clone()), if crate::langue::en() { format!("met {} times", r.rencontres) } else { format!("croisé {} fois", r.rencontres) }, Some(if crate::langue::en() { format!("Ahead {} times, behind {} times. {bilan}", r.devant, r.derriere) } else { format!("Devant {} fois, derrière {} fois. {bilan}", r.devant, r.derriere) })));
    }
    if let (Some(s), Some(p)) = (saison, precedente) {
        if let (Some(a), Some(b)) = (g.place_relative_moyenne, p.generales.place_relative_moyenne) {
            let gain = ((b - a) * 100.0).round() as i64;
            let texte = if gain > 0 { if crate::langue::en() { format!("You gained {gain} fleet points") } else { format!("Tu as gagné {gain} points de flotte") } } else if gain < 0 { if crate::langue::en() { format!("{} fleet points down", -gain) } else { format!("{} points de flotte en moins", -gain) } } else { (crate::langue::t("Stable comme un quillard", "Steady as a keelboat")).into() };
            v.push(ecran("progression", Fond::Menthe, if crate::langue::en() { format!("{} vs {}", s, s - 1) } else { format!("{} contre {}", s, s - 1) }, Some(top(Some(a))), texte, Some(if crate::langue::en() { format!("Your average position in the fleet, against {} in {}.", top(Some(b)), s - 1) } else { format!("Ta position moyenne dans la flotte, contre {} en {}.", top(Some(b)), s - 1) })));
        }
    }
    v.push(ecran("archetype", Fond::Corail, crate::langue::t("Ton profil de régatier", "Your sailor profile"), Some(t.archetype.titre().to_string()), t.archetype.phrase(), None));
    v.push(ecran("recap", Fond::Encre, crate::langue::t("À partager", "To share"), None, crate::langue::t("Ta story est prête", "Your story is ready"), Some((crate::langue::t("Télécharge-la ou partage-la directement.", "Download it or share it directly.")).into())));
    v
}

pub fn page(p: &Profil, ecrans: &[Ecran], cle: &str, saison: Option<i32>) -> String {
    let base = format!("{}/p/{}", crate::langue::p(), p.licence);
    let png = format!("{base}/story/{cle}.png");
    let titre_page = match saison { Some(s) => if crate::langue::en() { format!("{}'s {s} Wrapped — SailStats", p.nom_complet()) } else { format!("Wrapped {s} de {} — SailStats", p.nom_complet()) }, None => if crate::langue::en() { format!("{}'s career Wrapped — SailStats", p.nom_complet()) } else { format!("Wrapped carrière de {} — SailStats", p.nom_complet()) } };
    let corps: Markup = html! {
        (DOCTYPE)
        html lang=(crate::langue::t("fr", "en")) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover";
                script defer src="/_a/v.js" data-website-id="255735bd-b817-4302-9f58-666df0160709" data-domains="sailstats.arthurp.fr" {}
                title { (titre_page) }
                meta name="robots" content="noindex";
                meta name="description" content=(crate::langue::t("Le Wrapped de régate, à partager.", "The racing Wrapped, to share."));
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
                    a.fermer href=(base) aria-label=(crate::langue::t("Fermer le Wrapped", "Close the Wrapped")) { "×" }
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
                                    img.e-story src=(png) alt=(crate::langue::t("Ta story SailStats", "Your SailStats story")) width="1080" height="1920";
                                    div.e-actions {
                                        button.bouton #partager type="button" hidden { (crate::langue::t("Partager", "Share")) }
                                        a.bouton.secondaire #telecharger href=(png) download=(format!("sailstats-{}-{}.png", p.licence, cle)) { (crate::langue::t("Télécharger", "Download")) }
                                        a.bouton.secondaire href=(base) { (crate::langue::t("Voir toutes mes stats", "See all my stats")) }
                                    }
                                }
                            }
                            p.e-marque { "SAIL" b { "STATS." } " " span { (titre(&p.prenom)) } }
                        }
                    }
                    button.zone.precedent type="button" aria-label=(crate::langue::t("Écran précédent", "Previous screen")) {}
                    button.zone.suivant type="button" aria-label=(crate::langue::t("Écran suivant", "Next screen")) {}
                }
                script src=(url("js/wrapped.js")) {}
            }
        }
    };
    corps.into_string()
}
