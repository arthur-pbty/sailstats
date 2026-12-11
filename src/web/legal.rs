//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté à SailStats).

use super::layout;
use maud::{html, Markup};

fn page(titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    layout::page(
        layout::Page { titre, description, chemin, ..Default::default() },
        html! {
            section.sheet.legal {
                div.section-top { span.kicker { "Informations du site" } span.index-mark { "§" } }
                div.title-row { h2.heading { (h1) span.point { "." } } }
                div.texte { (corps) }
            }
        },
    )
}

pub fn mentions_legales() -> String {
    page(
        "Mentions légales — SailStats",
        "Mentions légales de sailstats.arthurp.fr : éditeur, hébergement, sources des données.",
        "/mentions-legales",
        "Mentions légales",
        html! {
            h3 { "Éditeur du site" }
            p { "Arthur Puechberty" br; "SailStats est un projet personnel et non commercial." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
            h3 { "Hébergement et nom de domaine" }
            p { "Ce site est hébergé sur une infrastructure informatique personnelle (auto-hébergement), administrée par l'éditeur du site en France." }
            p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
            h3 { "Sources des données" }
            p { "Les résultats proviennent des classements officiels publiés par la " a href="https://regates.ffvoile.fr" { "Fédération Française de Voile" } " (FFVoile). SailStats n'est ni affilié à la FFVoile ni approuvé par elle ; en cas de doute, le résultat publié par la FFVoile fait foi." }
            p { "Positions des clubs : " a href="https://nominatim.openstreetmap.org" { "Nominatim" } ". Fonds de carte : © les contributeurs d'" a href="https://www.openstreetmap.org/copyright" { "OpenStreetMap" } " (licence ODbL)." }
            h3 { "Propriété intellectuelle" }
            p { "Le code, les textes et les éléments graphiques propres à ce site sont réservés, sauf mention contraire. Les marques citées restent la propriété de leurs titulaires." }
            h3 { "Liens externes" }
            p { "Le site propose des liens vers la FFVoile et les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
        },
    )
}

pub fn confidentialite() -> String {
    page(
        "Confidentialité — SailStats",
        "Confidentialité sur sailstats.arthurp.fr : données des licenciés, retrait d'un profil, aucun cookie.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h3 { "Pour les visiteurs" }
            p { "Ce site ne dépose aucun cookie, ne contient aucun outil de statistiques ni de publicité et ne crée aucun compte." }
            ul {
                li { "Le nom ou le numéro de licence saisi dans la recherche est transmis par le serveur à l'API de la FFVoile pour trouver le profil ; il n'est pas conservé à part." }
                li { "Pour limiter les abus, le serveur garde en mémoire l'adresse IP des visiteurs qui lancent la collecte d'un nouveau profil (10 par heure au plus), pendant une heure, sans l'écrire sur disque." }
                li { "Les cartes affichent des tuiles chargées directement depuis les serveurs d'" a href="https://www.openstreetmap.org" { "OpenStreetMap" } ", qui reçoivent à cette occasion l'adresse IP du visiteur (voir la " a href="https://osmfoundation.org/wiki/Privacy_Policy" { "politique de confidentialité de la fondation OpenStreetMap" } ")." }
                li { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
                li { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour la sécurité et le bon fonctionnement du site." }
            }
            h3 { "Pour les licenciés dont le profil est affiché" }
            p { "SailStats traite des données personnelles des licenciés FFVoile, sous la responsabilité de l'éditeur du site :" }
            ul {
                li { strong { "Données : " } "nom, numéro de licence, club, ligue, catégorie d'âge, régates courues et classements, tels que publiés par la FFVoile. Ni date de naissance, ni photo, ni coordonnées ne sont conservées." }
                li { strong { "Source : " } "les résultats publics de la FFVoile ; un profil n'est collecté que lorsqu'un visiteur le recherche." }
                li { strong { "Finalité : " } "présenter le parcours sportif de chaque licencié (statistiques, carte, Wrapped). Aucune utilisation commerciale, aucune revente." }
                li { strong { "Base légale : " } "l'intérêt légitime à mettre en valeur des résultats sportifs déjà publics." }
                li { strong { "Conservation : " } "tant que le profil reste consulté ; il est mis à jour à partir de la FFVoile quand il a plus de 7 jours. Les pages de profil ne sont pas référencées par les moteurs de recherche." }
            }
            p { "Vous pouvez demander l'accès à vos données, leur rectification ou le " strong { "retrait de votre profil" } " (opposition) : écrivez via " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou à " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } " en indiquant votre numéro de licence. Un profil retiré n'est plus affiché ni collecté. Vous pouvez aussi adresser une réclamation à la " a href="https://www.cnil.fr" { "CNIL" } "." }
            h3 { "Contact" }
            p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
        },
    )
}
