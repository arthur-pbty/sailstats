//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté à SailStats).

use super::layout;
use crate::langue::{en, t};
use maud::{html, Markup};

fn page(titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    layout::page(
        layout::Page { titre, description, chemin, ..Default::default() },
        html! {
            section.sheet.legal {
                div.section-top { span.kicker { (t("Informations du site", "Site information")) } span.index-mark { "§" } }
                div.title-row { h1.heading { (h1) span.point { "." } } }
                div.texte { (corps) }
            }
        },
    )
}

pub fn mentions_legales() -> String {
    if en() {
        return page(
            "Legal notice — SailStats",
            "Legal notice for sailstats.arthurp.fr: publisher, hosting, data sources.",
            "/mentions-legales",
            "Legal notice",
            html! {
                h3 { "Publisher" }
                p { "Arthur Puechberty" br; "SailStats is a personal, non-commercial project." br; "Contact: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
                h3 { "Hosting and domain name" }
                p { "This site is hosted on personal computing infrastructure (self-hosting), run by the publisher in France." }
                p { "The domain name " strong { "arthurp.fr" } " is registered with " strong { "OVHcloud" } " as registrar. OVHcloud does not host the pages of this site." }
                h3 { "Data sources" }
                p { "Results come from the official rankings published by the " a href="https://regates.ffvoile.fr" { "French Sailing Federation" } " (FFVoile). SailStats is neither affiliated with nor endorsed by the FFVoile; if in doubt, the result published by the FFVoile prevails." }
                p { "Club locations: " a href="https://nominatim.openstreetmap.org" { "Nominatim" } ". Map tiles: © " a href="https://www.openstreetmap.org/copyright" { "OpenStreetMap" } " contributors (ODbL licence)." }
                h3 { "Intellectual property" }
                p { "The code, texts and graphic elements specific to this site are reserved unless stated otherwise. Trademarks mentioned remain the property of their owners." }
                h3 { "External links" }
                p { "The site links to the FFVoile and to the other arthurp.fr sites. Their content and privacy practices are the responsibility of their respective publishers." }
                p { "The French version of this notice is the reference version." }
            },
        );
    }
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
    if en() {
        return page(
            "Privacy — SailStats",
            "Privacy on sailstats.arthurp.fr: members' data, removing a profile, no cookies.",
            "/confidentialite",
            "Privacy",
            html! {
                h3 { "For visitors" }
                p { "This site sets no cookies, contains no advertising and creates no accounts." }
                ul {
                    li { "Visits are counted with Umami, an open-source audience measurement tool hosted on my own server: no cookies, no advertising or resale, and the IP address is not stored (it is only used to work out the country). Statistics are anonymous and aggregated (pages viewed, country, browser, operating system, screen size, referring site), plus clicks on links (only the destination domain) and form submissions (without their content)." }
                    li { "The name or licence number typed in the search is sent by the server to the FFVoile API to find the profile; it is not stored separately." }
                    li { "To limit abuse, the server keeps in memory the IP address of visitors who start collecting a new profile (10 per hour at most), for one hour, without writing it to disk." }
                    li { "Maps show tiles loaded directly from " a href="https://www.openstreetmap.org" { "OpenStreetMap" } " servers, which receive the visitor's IP address in the process (see the " a href="https://osmfoundation.org/wiki/Privacy_Policy" { "OpenStreetMap Foundation privacy policy" } ")." }
                    li { "Fonts are served from this site: no request is made to Google Fonts or any other third-party service." }
                    li { "The English or French version you choose is remembered by the address itself (/en/ for English). If you close the language suggestion banner, that choice is kept in your browser's local storage (lang-hint-dismissed) and never sent to the server." }
                    li { "Like any web server, the reverse proxy may briefly keep technical logs (IP address, date, page requested) for security and to keep the site running." }
                }
                h3 { "For members whose profile is shown" }
                p { "SailStats processes personal data of FFVoile members, under the responsibility of the site's publisher:" }
                ul {
                    li { strong { "Data: " } "name, licence number, club, league, age category, regattas sailed and rankings, as published by the FFVoile. No date of birth, photo or contact details are kept." }
                    li { strong { "Source: " } "public FFVoile results; a profile is only collected when a visitor searches for it." }
                    li { strong { "Purpose: " } "presenting each member's sporting record (statistics, map, Wrapped). No commercial use, no resale." }
                    li { strong { "Legal basis: " } "legitimate interest in showcasing sporting results that are already public." }
                    li { strong { "Retention: " } "as long as the profile is viewed; it is refreshed from the FFVoile when it is more than 7 days old. Profile pages are not indexed by search engines." }
                }
                p { "You can ask to access your data, correct it or " strong { "remove your profile" } " (objection): write via " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or to " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } " with your licence number. A removed profile is no longer shown or collected. You can also lodge a complaint with the " a href="https://www.cnil.fr/en" { "CNIL" } ", the French data protection authority." }
                h3 { "Contact" }
                p { "For any question: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
                p { "The French version of this policy is the reference version." }
            },
        );
    }
    page(
        "Confidentialité — SailStats",
        "Confidentialité sur sailstats.arthurp.fr : données des licenciés, retrait d'un profil, aucun cookie.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h3 { "Pour les visiteurs" }
            p { "Ce site ne dépose aucun cookie, ne contient aucune publicité et ne crée aucun compte." }
            ul {
                li { "Les visites sont comptées avec Umami, un outil libre de mesure d'audience hébergé sur mon propre serveur : sans cookie, sans publicité ni revente, et sans conserver l'adresse IP (elle sert seulement à déduire le pays). Les statistiques sont anonymes et agrégées (pages vues, pays, navigateur, système, taille d'écran, site d'origine), ainsi que les clics sur les liens (seulement le domaine visé) et les envois de formulaire (sans leur contenu)." }
                li { "Le nom ou le numéro de licence saisi dans la recherche est transmis par le serveur à l'API de la FFVoile pour trouver le profil ; il n'est pas conservé à part." }
                li { "Pour limiter les abus, le serveur garde en mémoire l'adresse IP des visiteurs qui lancent la collecte d'un nouveau profil (10 par heure au plus), pendant une heure, sans l'écrire sur disque." }
                li { "Les cartes affichent des tuiles chargées directement depuis les serveurs d'" a href="https://www.openstreetmap.org" { "OpenStreetMap" } ", qui reçoivent à cette occasion l'adresse IP du visiteur (voir la " a href="https://osmfoundation.org/wiki/Privacy_Policy" { "politique de confidentialité de la fondation OpenStreetMap" } ")." }
                li { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
                li { strong { "Choix de langue : " } "la version française ou anglaise se choisit par l'adresse (/en/ pour l'anglais). Si vous fermez le bandeau qui propose l'autre langue, ce choix est gardé dans le stockage local de votre navigateur (lang-hint-dismissed) et n'est jamais envoyé au serveur." }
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
