//! Mentions légales, confidentialité et page introuvable (texte commun aux sites d'arthurp.fr, adapté à ce site).

use crate::pages::gabarit::{gabarit, Page};
use crate::Langue;
use maud::{html, Markup};

#[allow(clippy::too_many_arguments)]
fn page(
    l: Langue,
    autre: &str,
    chemin: &str,
    titre: &str,
    description: &str,
    h1: &str,
    indexable: bool,
    corps: Markup,
) -> String {
    gabarit(
        Page {
            langue: l,
            autre,
            chemin,
            titre,
            description,
            indexable,
            jsonld: None,
        },
        html! {
            article.sheet.fond-papier.legal {
                div.section-top { a.kicker.retour href=(l.t("/", "/en/")) { (l.t("← Retour au projet", "← Back to the project")) } span.kicker { (l.t("Informations du site", "About this site")) } }
                h1 { (h1) }
                (corps)
            }
        },
    )
}

pub fn mentions_legales(l: Langue) -> String {
    match l {
        Langue::Fr => page(
            l,
            "/en/legal-notice",
            "/mentions-legales",
            "Mentions légales — Le gant d'Arthur Puechberty",
            "Mentions légales de gant.arthurp.fr : éditeur, hébergement, crédits.",
            "Mentions légales",
            true,
            html! {
                h2 { "Éditeur du site" }
                p { "Arthur Puechberty" br; "Ce site présente un projet réalisé au hackathon de l'IUT de Bordeaux." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
                h2 { "Hébergement et nom de domaine" }
                p { "Ce site est hébergé sur une infrastructure informatique personnelle (auto-hébergement), administrée par l'éditeur du site en France." }
                p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
                h2 { "Crédits" }
                p { "Le jeu a été réalisé par Arthur Puechberty et Amine Jebali. Le gant, son firmware, la bibliothèque smart_glove et le modèle 3D de la main font partie du kit fourni par l'organisation du hackathon (Grégoire Passault)." }
                h2 { "Propriété intellectuelle" }
                p { "Les textes, photos et vidéos propres à ce site sont réservés, sauf mention contraire." }
                h2 { "Liens externes" }
                p { "Le site propose des liens vers GitHub et vers les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
            },
        ),
        Langue::En => page(
            l,
            "/mentions-legales",
            "/en/legal-notice",
            "Legal notice — Arthur Puechberty's glove",
            "Legal notice for gant.arthurp.fr: publisher, hosting, credits.",
            "Legal notice",
            true,
            html! {
                h2 { "Publisher" }
                p { "Arthur Puechberty" br; "This site presents a project built at the IUT de Bordeaux hackathon." br; "Contact: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
                h2 { "Hosting and domain name" }
                p { "This site is hosted on personal infrastructure (self-hosted), run by the publisher in France." }
                p { "The domain name " strong { "arthurp.fr" } " is registered with " strong { "OVHcloud" } " as registrar. OVHcloud does not host the pages of this site." }
                h2 { "Credits" }
                p { "The game was built by Arthur Puechberty and Amine Jebali. The glove, its firmware, the smart_glove library and the 3D hand model are part of the kit provided by the hackathon organisers (Grégoire Passault)." }
                h2 { "Intellectual property" }
                p { "The texts, photos and videos of this site are reserved, unless stated otherwise." }
                h2 { "External links" }
                p { "This site links to GitHub and to the other arthurp.fr sites. Their content and privacy practices are their publishers' responsibility." }
            },
        ),
    }
}

pub fn confidentialite(l: Langue) -> String {
    match l {
        Langue::Fr => page(
            l,
            "/en/privacy",
            "/confidentialite",
            "Confidentialité — Le gant d'Arthur Puechberty",
            "Confidentialité sur gant.arthurp.fr : aucun cookie, mesure d'audience anonyme.",
            "Confidentialité",
            true,
            html! {
                h2 { "Cookies et publicité" }
                p { "Ce site ne dépose aucun cookie, ne contient aucune publicité, ne propose aucun formulaire et ne crée aucun compte." }
                h2 { "Mesure d'audience" }
                p { "Les visites sont comptées avec Umami, un outil libre hébergé sur mon propre serveur : sans cookie, sans publicité ni revente, et sans conserver votre adresse IP (elle sert seulement à déduire le pays, puis n'est pas enregistrée). Les statistiques sont anonymes et agrégées : pages vues, pays, navigateur, système, taille d'écran et site d'origine, ainsi que les clics sur les liens (seulement le domaine visé) et les envois de formulaire (sans leur contenu)." }
                h2 { "Choix de langue" }
                p { "Si vous fermez le bandeau qui propose la version anglaise, ce choix est enregistré dans votre navigateur (stockage local) pour ne plus l'afficher. Il n'est jamais envoyé au serveur." }
                h2 { "Journaux techniques" }
                p { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour assurer la sécurité et le bon fonctionnement du site. Ils ne sont ni revendus ni exploités à d'autres fins." }
                h2 { "Polices, photos et vidéos" }
                p { "Tout est servi depuis ce site : aucune requête n'est faite à Google Fonts, à une plateforme vidéo ni à un autre service tiers. Les photos et vidéos ont été débarrassées de leurs métadonnées (position GPS comprise)." }
                h2 { "Contact" }
                p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
            },
        ),
        Langue::En => page(
            l,
            "/confidentialite",
            "/en/privacy",
            "Privacy — Arthur Puechberty's glove",
            "Privacy on gant.arthurp.fr: no cookies, anonymous audience measurement.",
            "Privacy",
            true,
            html! {
                h2 { "Cookies and ads" }
                p { "This site sets no cookies, shows no ads, has no forms and creates no accounts." }
                h2 { "Audience measurement" }
                p { "Visits are counted with Umami, an open-source tool hosted on my own server: no cookies, no advertising or resale, and your IP address is not stored (it is only used to work out the country, then discarded). Statistics are anonymous and aggregated: pages viewed, country, browser, operating system, screen size and referring site, plus clicks on links (only the destination domain) and form submissions (without their content)." }
                h2 { "Language choice" }
                p { "If you close the banner suggesting the French version, this choice is stored in your browser (local storage) so it is not shown again. It is never sent to the server." }
                h2 { "Technical logs" }
                p { "Like any web server, the reverse proxy may briefly keep technical logs (IP address, date, requested page) for security and to keep the site running. They are neither sold nor used for anything else." }
                h2 { "Fonts, photos and videos" }
                p { "Everything is served from this site: no request is made to Google Fonts, a video platform or any other third party. Photos and videos had their metadata removed (GPS location included)." }
                h2 { "Contact" }
                p { "Any question: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
            },
        ),
    }
}

pub fn introuvable(l: Langue) -> String {
    page(
        l,
        l.t("/en/", "/"),
        l.t("/", "/en/"),
        l.t("Page introuvable — Le gant", "Page not found — The glove"),
        l.t("Cette page n'existe pas.", "This page does not exist."),
        l.t("Page introuvable", "Page not found"),
        false,
        html! {
            p { (l.t("Cette page n'existe pas. ", "This page does not exist. ")) a href=(l.t("/", "/en/")) { (l.t("Retour au projet", "Back to the project")) } }
        },
    )
}
