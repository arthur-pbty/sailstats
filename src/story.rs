//! Image story 1080×1920 : un gabarit SVG rempli côté serveur, rendu en PNG par resvg.

use crate::model::{titre, Profil};
use crate::stats::Tableau;
use crate::web::composants::{milliers, ordinal};
use anyhow::{Context, Result};
use resvg::{tiny_skia, usvg};
use std::fmt::Write;
use std::sync::{Arc, OnceLock};

const POLICES: [&[u8]; 4] = [
    include_bytes!("../fonts-ttf/dm-sans.ttf"),
    include_bytes!("../fonts-ttf/dm-mono-400.ttf"),
    include_bytes!("../fonts-ttf/dm-mono-500.ttf"),
    include_bytes!("../fonts-ttf/space-grotesk.ttf"),
];

const W: f64 = 1080.0;
const H: f64 = 1920.0;
const M: f64 = 60.0;
const BLEU: &str = "#2447d8";
const CORAIL: &str = "#f28f70";
const JAUNE: &str = "#e7ec7b";
const ENCRE: &str = "#1e252b";
const PAPIER: &str = "#f9f6ee";
/// Noms tels qu'enregistrés dans les fichiers de police (variables : la graisse passe par l'axe wght).
const DISPLAY: &str = "Space Grotesk Light";
const MONO: &str = "DM Mono";

/// Coupe au caractère (jamais au milieu d'un caractère) et termine par « … ».
pub fn tronquer(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
    t = t.trim_end().to_string();
    t.push('…');
    t
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[allow(clippy::too_many_arguments)]
fn texte(svg: &mut String, x: f64, y: f64, famille: &str, taille: f64, graisse: u32, couleur: &str, extra: &str, contenu: &str) {
    let _ = write!(svg, r#"<text x="{x:.0}" y="{y:.0}" font-family="{famille}" font-size="{taille:.0}" font-weight="{graisse}" fill="{couleur}" {extra}>{}</text>"#, xml(contenu));
}

/// Taille d'un mot du nom selon sa longueur (police display, majuscules).
fn taille_nom(n: usize) -> (f64, usize) {
    match n {
        0..=8 => (170.0, 8),
        9..=11 => (130.0, 11),
        12..=14 => (104.0, 14),
        _ => (90.0, 16),
    }
}

/// Chiffres marquants, au plus 6, jamais nuls.
fn chiffres(t: &Tableau) -> Vec<(String, String)> {
    let g = &t.generales;
    let c = &t.competitions;
    let lib = |n: u64, un: &str, plus: &str| if n > 1 { plus.to_string() } else { un.to_string() };
    let champ = (c.france + c.europe + c.monde) as u64;
    let candidats: Vec<(u64, String, String)> = vec![
        (g.victoires as u64, milliers(g.victoires as u64), lib(g.victoires as u64, crate::langue::t("Victoire", "Win"), crate::langue::t("Victoires", "Wins"))),
        (g.podiums as u64, milliers(g.podiums as u64), lib(g.podiums as u64, "Podium", "Podiums")),
        (champ, milliers(champ), lib(champ, crate::langue::t("Championnat", "Championship"), crate::langue::t("Championnats", "Championships"))),
        (g.regates as u64, milliers(g.regates as u64), lib(g.regates as u64, crate::langue::t("Régate", "Regatta"), crate::langue::t("Régates", "Regattas"))),
        (g.manches as u64, milliers(g.manches as u64), lib(g.manches as u64, crate::langue::t("Manche", "Race"), crate::langue::t("Manches", "Races"))),
        (t.geo.distance_km.round() as u64, milliers(t.geo.distance_km.round() as u64), (crate::langue::t("Km parcourus", "Km travelled")).into()),
        (g.jours_sur_l_eau as u64, milliers(g.jours_sur_l_eau as u64), lib(g.jours_sur_l_eau as u64, crate::langue::t("Jour de régate", "Racing day"), crate::langue::t("Jours de régate", "Racing days"))),
        (t.geo.sites as u64, milliers(t.geo.sites as u64), lib(t.geo.sites as u64, crate::langue::t("Plan d'eau", "Venue"), crate::langue::t("Plans d'eau", "Venues"))),
    ];
    candidats.into_iter().filter(|(n, _, _)| *n > 0).take(6).map(|(_, v, l)| (v, l)).collect()
}

pub fn svg(p: &Profil, t: &Tableau, saison: Option<i32>) -> String {
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">"#);
    let _ = write!(s, r#"<rect width="{W}" height="{H}" fill="{PAPIER}"/><rect x="{}" y="0" width="{}" height="16" fill="{BLEU}"/>"#, W * 0.7, W * 0.3);
    let kicker = match saison { Some(a) => format!("SAILSTATS · WRAPPED {a}"), None => (crate::langue::t("SAILSTATS · WRAPPED CARRIÈRE", "SAILSTATS · CAREER WRAPPED")).into() };
    texte(&mut s, M, 130.0, MONO, 30.0, 500, ENCRE, r#"letter-spacing="5""#, &kicker);
    let _ = write!(s, r#"<rect x="{M}" y="160" width="{}" height="2" fill="{ENCRE}"/>"#, W - 2.0 * M);

    // Nom : prénom puis nom, en très gros.
    let mut y = 210.0;
    for (i, mot) in [titre(&p.prenom).to_uppercase(), titre(&p.nom).to_uppercase()].iter().enumerate() {
        if mot.is_empty() {
            continue;
        }
        let (taille, max) = taille_nom(mot.chars().count());
        y += taille * 0.86;
        texte(&mut s, M - 6.0, y, DISPLAY, taille, 700, if i == 1 { BLEU } else { ENCRE }, r#"letter-spacing="-6""#, &tronquer(mot, max));
    }
    y += 90.0;
    let _ = write!(s, r#"<g transform="rotate(-3 {M} {y})">"#);
    texte(&mut s, M, y, DISPLAY, 58.0, 500, CORAIL, "", &tronquer(&t.archetype.titre().to_lowercase(), 26));
    s.push_str("</g>");
    y += 70.0;
    // Classes : on en ajoute tant que la ligne tient en 40 caractères.
    let mut ligne = String::new();
    let mut mises = 0;
    for c in &t.classes {
        let reste = t.classes.len() - mises - 1;
        let suite = if reste > 0 { format!(" · +{reste}") } else { String::new() };
        let essai = if ligne.is_empty() { tronquer(&c.nom, 26) } else { format!("{ligne} · {}", c.nom) };
        if essai.chars().count() + suite.chars().count() > 40 {
            break;
        }
        ligne = essai;
        mises += 1;
    }
    if mises < t.classes.len() && !ligne.is_empty() {
        ligne += &format!(" · +{}", t.classes.len() - mises);
    }
    texte(&mut s, M, y, MONO, 28.0, 400, "#5b646c", "", &tronquer(&ligne.to_uppercase(), 40));

    // Tuiles de chiffres, deux colonnes.
    let cs = chiffres(t);
    let (tw, th, gap) = ((W - 2.0 * M - 30.0) / 2.0, 250.0, 30.0);
    let y0 = y + 50.0;
    let couleurs = [BLEU, CORAIL, JAUNE];
    for (i, (v, l)) in cs.iter().enumerate() {
        let x = M + (i % 2) as f64 * (tw + gap);
        let yt = y0 + (i / 2) as f64 * (th + gap);
        let _ = write!(s, r##"<rect x="{x:.0}" y="{yt:.0}" width="{tw:.0}" height="{th:.0}" fill="#fff" stroke="{ENCRE}" stroke-width="2"/><rect x="{x:.0}" y="{yt:.0}" width="{tw:.0}" height="12" fill="{}"/>"##, couleurs[i % 3]);
        let taille = if v.chars().count() > 5 { 96.0 } else { 136.0 };
        texte(&mut s, x + 30.0, yt + 40.0 + taille * 0.8, DISPLAY, taille, 700, ENCRE, r#"letter-spacing="-4""#, v);
        texte(&mut s, x + 32.0, yt + th - 30.0, MONO, 26.0, 500, "#5b646c", r#"letter-spacing="3""#, &l.to_uppercase());
    }
    let mut yb = y0 + cs.len().div_ceil(2) as f64 * (th + gap);

    // Meilleur résultat.
    if let Some(m) = &t.generales.meilleur {
        if yb + 210.0 < H - 110.0 {
            let _ = write!(s, r#"<rect x="{M}" y="{yb:.0}" width="{}" height="210" fill="{ENCRE}"/><rect x="{M}" y="{yb:.0}" width="16" height="210" fill="{JAUNE}"/>"#, W - 2.0 * M);
            texte(&mut s, M + 50.0, yb + 55.0, MONO, 24.0, 500, JAUNE, r#"letter-spacing="4""#, crate::langue::t("MEILLEUR RÉSULTAT", "BEST RESULT"));
            texte(&mut s, M + 48.0, yb + 140.0, DISPLAY, 86.0, 700, PAPIER, r#"letter-spacing="-3""#, &format!("{} / {}", ordinal(m.place), m.sur));
            texte(&mut s, M + 50.0, yb + 185.0, DISPLAY, 30.0, 400, PAPIER, "", &tronquer(&format!("{} {}", m.nom, m.annee), 38));
            yb += 210.0;
        }
    }
    let _ = yb;
    let _ = write!(s, r#"<rect x="{M}" y="{}" width="{}" height="2" fill="{ENCRE}"/>"#, H - 120.0, W - 2.0 * M);
    texte(&mut s, M, H - 62.0, DISPLAY, 40.0, 700, ENCRE, r#"letter-spacing="-1""#, "SAILSTATS.");
    texte(&mut s, W - M, H - 66.0, MONO, 28.0, 500, BLEU, r#"text-anchor="end""#, "sailstats.arthurp.fr");
    s.push_str("</svg>");
    s
}

fn resolveur() -> &'static usvg::FontdbResolver {
    static R: OnceLock<usvg::FontdbResolver> = OnceLock::new();
    R.get_or_init(|| {
        usvg::FontdbResolver::new(|| {
            let mut db = usvg::fontdb::Database::new();
            for p in POLICES {
                db.load_font_data(p.to_vec());
            }
            Arc::new(db)
        })
    })
}

pub fn png(svg: &str) -> Result<Vec<u8>> {
    let opt = usvg::Options { font_family: "DM Sans 9pt".into(), ..Default::default() };
    let res = usvg::Resolvers { font: resolveur(), ..Default::default() };
    let arbre = usvg::Tree::from_str(svg, &opt, &res).context("SVG de la story")?;
    let mut pix = tiny_skia::Pixmap::new(W as u32, H as u32).context("image")?;
    resvg::render(&arbre, tiny_skia::Transform::default(), &mut pix.as_mut());
    pix.encode_png().context("encodage PNG")
}
