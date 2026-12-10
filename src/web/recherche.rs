//! Résultats d'une recherche par nom : choisir son profil parmi les homonymes.

use super::accueil::formulaire;
use super::layout::{page, Page};
use crate::model::{titre, Candidat};
use maud::html;

pub fn page_resultats(q: &str, candidats: Result<&[Candidat], &str>) -> String {
    page(
        Page { titre: "Recherche — SailStats", description: "Retrouve ton profil de régatier FFVoile.", chemin: "/recherche", noindex: true, ..Default::default() },
        html! {
            section.sheet {
                div.section-top { span.kicker { "Recherche" } span.index-mark { "?" } }
                div.title-row { h2.heading { "Qui es-tu" span.point { "?" } } p { "Choisis ton profil. Le club et la ligue aident à départager les homonymes." } }
                (formulaire(q))
                @match candidats {
                    Err(msg) => p.lire { (msg) },
                    Ok([]) => p.lire { "Aucun licencié trouvé pour « " (q) " ». Essaie avec le nom seul, ou avec ton numéro de licence (il figure sur ta licence et sur ton profil FFVoile)." },
                    Ok(c) => {
                        p.discret { (c.len()) " licencié" @if c.len() > 1 { "s" } " trouvé" @if c.len() > 1 { "s" } }
                        ul.candidats {
                            @for x in c.iter() {
                                li {
                                    a.candidat href={ "/p/" (x.licence) } {
                                        span.avatar { (x.prenom.chars().next().unwrap_or(' ')) (x.nom.chars().next().unwrap_or(' ')) }
                                        span.c-corps {
                                            b { (titre(&x.prenom)) " " (titre(&x.nom)) }
                                            small { (x.club.as_deref().unwrap_or("Club inconnu")) @if let Some(l) = &x.ligue { " · " (titre(l)) } }
                                        }
                                        span.c-meta { "Licence " (x.licence) @if let Some(a) = x.annee_licence { br; "dernière licence " (a) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    )
}
