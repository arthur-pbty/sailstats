//! Page d'accueil : un seul champ de recherche.

use super::layout::{page, Page};
use maud::{html, Markup};

pub fn formulaire(valeur: &str) -> Markup {
    html! {
        form.recherche action="/recherche" method="get" role="search" {
            label for="q" { "Numéro de licence, lien de ton profil FFVoile, ou nom et prénom" }
            div.recherche-ligne {
                input #q type="search" name="q" value=(valeur) required minlength="2" autocomplete="off"
                    placeholder="1443697B · regates.ffvoile.fr/profil/… · Dupont Marie";
                button.bouton type="submit" { "Voir mes stats" }
            }
        }
    }
}

pub fn page_accueil() -> String {
    page(
        Page {
            titre: "SailStats — ton parcours en régate, en chiffres",
            description: "Retrouve toutes tes régates FFVoile, toutes classes confondues : statistiques, carte des plans d'eau, progression et ton Wrapped de saison à partager.",
            chemin: "/",
            jsonld: Some(serde_json::json!({
                "@context": "https://schema.org",
                "@type": "WebApplication",
                "name": "SailStats",
                "url": format!("{}/", crate::SITE),
                "description": "Retrouve toutes tes régates FFVoile, toutes classes confondues : statistiques, carte des plans d'eau, progression et ton Wrapped de saison à partager.",
                "applicationCategory": "SportsApplication",
                "operatingSystem": "Tous (navigateur web)",
                "inLanguage": "fr-FR",
                "isAccessibleForFree": true,
                "offers": { "@type": "Offer", "price": "0", "priceCurrency": "EUR" },
                "author": { "@type": "Person", "name": "Arthur Puechberty", "url": "https://portfolio.arthurp.fr" }
            })),
            ..Default::default()
        },
        html! {
            section.sheet.cover.accueil {
                div.cover-left {
                    div.cover-issue { span { "SailStats" } span.slash {} span { "Toutes classes confondues" } }
                    div.cover-title {
                        h1 { span { "Ton parcours" } span { "en régate." } }
                        span.turn { "en chiffres, en cartes, en story." }
                    }
                    div.cover-desc {
                        span.star { "✳" }
                        div {
                            p { "Toutes tes régates FFVoile réunies : victoires, podiums, classes, plans d'eau, progression saison après saison. Et ton " b { "Wrapped" } " de la saison à partager en story." }
                            (formulaire(""))
                        }
                    }
                }
                div.cover-right {
                    ol.etapes {
                        li { b { "01" } span { "Tu donnes ta licence, ton lien FFVoile ou ton nom." } }
                        li { b { "02" } span { "SailStats récupère tes résultats officiels." } }
                        li { b { "03" } span { "Tu explores tes stats et partages ton Wrapped." } }
                    }
                }
            }
        },
    )
}
