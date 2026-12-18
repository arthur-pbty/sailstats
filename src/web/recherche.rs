//! Résultats d'une recherche par nom : choisir son profil parmi les homonymes.

use super::accueil::formulaire;
use super::layout::{page, Page};
use crate::model::{titre, Candidat};
use maud::html;

pub fn page_resultats(q: &str, candidats: Result<&[Candidat], &str>) -> String {
    page(
        Page { titre: (crate::langue::t("Recherche — SailStats", "Search — SailStats")), description: (crate::langue::t("Retrouve ton profil de régatier FFVoile.", "Find your FFVoile sailor profile.")), chemin: "/recherche", noindex: true, ..Default::default() },
        html! {
            section.sheet {
                div.section-top { span.kicker { (crate::langue::t("Recherche", "Search")) } span.index-mark { "?" } }
                div.title-row { h1.heading { (crate::langue::t("Qui es-tu", "Who are you")) span.point { "?" } } p { (crate::langue::t("Choisis ton profil. Le club et la ligue aident à départager les homonymes.", "Pick your profile. The club and league help tell people with the same name apart.")) } }
                (formulaire(q))
                @match candidats {
                    Err(msg) => p.lire { (msg) },
                    Ok([]) => p.lire { (crate::langue::t("Aucun licencié trouvé pour « ", "No member found for “")) (q) (crate::langue::t(" ». Essaie avec le nom seul, ou avec ton numéro de licence (il figure sur ta licence et sur ton profil FFVoile).", "”. Try the surname alone, or your licence number (it is on your licence and your FFVoile profile).")) },
                    Ok(c) => {
                        p.discret { @if crate::langue::en() { (c.len()) " member" @if c.len() > 1 { "s" } " found" } @else { (c.len()) " licencié" @if c.len() > 1 { "s" } " trouvé" @if c.len() > 1 { "s" } } }
                        ul.candidats {
                            @for x in c.iter() {
                                li {
                                    a.candidat href={ (crate::langue::p()) "/p/" (x.licence) } {
                                        span.avatar { (x.prenom.chars().next().unwrap_or(' ')) (x.nom.chars().next().unwrap_or(' ')) }
                                        span.c-corps {
                                            b { (titre(&x.prenom)) " " (titre(&x.nom)) }
                                            small { (x.club.as_deref().unwrap_or(crate::langue::t("Club inconnu", "Unknown club"))) @if let Some(l) = &x.ligue { " · " (titre(l)) } }
                                        }
                                        span.c-meta { (crate::langue::t("Licence ", "Licence ")) (x.licence) @if let Some(a) = x.annee_licence { br; (crate::langue::t("dernière licence ", "last licence ")) (a) } }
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
