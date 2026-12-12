//! Page d'accueil : un seul champ de recherche.

use super::layout::{page, Page};
use maud::{html, Markup};

pub fn formulaire(valeur: &str) -> Markup {
    html! {
        form.recherche action=(crate::langue::lien("/recherche")) method="get" role="search" {
            label for="q" { (crate::langue::t("Numéro de licence, lien de ton profil FFVoile, ou nom et prénom", "Licence number, FFVoile profile link, or full name")) }
            div.recherche-ligne {
                input #q type="search" name="q" value=(valeur) required minlength="2" autocomplete="off"
                    placeholder="1443697B · regates.ffvoile.fr/profil/… · Dupont Marie";
                button.bouton type="submit" { (crate::langue::t("Voir mes stats", "See my stats")) }
            }
        }
    }
}

pub fn page_accueil() -> String {
    page(
        Page {
            titre: (crate::langue::t("SailStats — ton parcours en régate, en chiffres", "SailStats — your racing record, in numbers")),
            description: (crate::langue::t("Retrouve toutes tes régates FFVoile, toutes classes confondues : statistiques, carte des plans d'eau, progression et ton Wrapped de saison à partager.", "Find all your FFVoile regattas, across every class: statistics, a map of your sailing waters, progress and your season Wrapped to share.")),
            chemin: "/",
            jsonld: Some(serde_json::json!({
                "@context": "https://schema.org",
                "@type": "WebApplication",
                "name": "SailStats",
                "url": format!("{}{}", crate::SITE, crate::langue::lien("/")),
                "description": (crate::langue::t("Retrouve toutes tes régates FFVoile, toutes classes confondues : statistiques, carte des plans d'eau, progression et ton Wrapped de saison à partager.", "Find all your FFVoile regattas, across every class: statistics, a map of your sailing waters, progress and your season Wrapped to share.")),
                "applicationCategory": "SportsApplication",
                "operatingSystem": (crate::langue::t("Tous (navigateur web)", "Any (web browser)")),
                "inLanguage": (crate::langue::t("fr-FR", "en")),
                "isAccessibleForFree": true,
                "offers": { "@type": "Offer", "price": "0", "priceCurrency": "EUR" },
                "author": { "@type": "Person", "name": "Arthur Puechberty", "url": "https://portfolio.arthurp.fr" }
            })),
            ..Default::default()
        },
        html! {
            section.sheet.cover.accueil {
                div.cover-left {
                    div.cover-issue { span { "SailStats" } span.slash {} span { (crate::langue::t("Toutes classes confondues", "Every class")) } }
                    div.cover-title {
                        h1 { span { (crate::langue::t("Ton parcours", "Your racing")) } span { (crate::langue::t("en régate.", "record.")) } }
                        span.turn { (crate::langue::t("en chiffres, en cartes, en story.", "in numbers, on maps, in a story.")) }
                    }
                    div.cover-desc {
                        span.star { "✳" }
                        div {
                            p { (crate::langue::t("Toutes tes régates FFVoile réunies : victoires, podiums, classes, plans d'eau, progression saison après saison. Et ton ", "All your FFVoile regattas in one place: wins, podiums, classes, sailing waters, progress season after season. And your ")) b { "Wrapped" } (crate::langue::t(" de la saison à partager en story.", " of the season to share as a story.")) }
                            (formulaire(""))
                        }
                    }
                }
                div.cover-right {
                    ol.etapes {
                        li { b { "01" } span { (crate::langue::t("Tu donnes ta licence, ton lien FFVoile ou ton nom.", "You enter your licence, FFVoile link or name.")) } }
                        li { b { "02" } span { (crate::langue::t("SailStats récupère tes résultats officiels.", "SailStats fetches your official results.")) } }
                        li { b { "03" } span { (crate::langue::t("Tu explores tes stats et partages ton Wrapped.", "You explore your stats and share your Wrapped.")) } }
                    }
                }
            }
        },
    )
}
