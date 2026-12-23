//! Gabarit commun : en-tête HTML, barre du haut du portfolio, bloc « Mes sites », pied de page.

use crate::assets::url;
use crate::pages::mes_sites;
use crate::Langue;
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const SITE: &str = "https://gant.arthurp.fr";
pub const DEPOT_JEU: &str = "https://github.com/arthur-pbty/gant-pierre-feuille-ciseau";
pub const DEPOT_SITE: &str = "https://github.com/arthur-pbty/gant-vitrine";

pub struct Page<'a> {
    pub langue: Langue,
    /// Chemin de la même page dans l'autre langue (hreflang et bouton FR/EN).
    pub autre: &'a str,
    pub chemin: &'a str,
    pub titre: &'a str,
    pub description: &'a str,
    /// Fausse : page d'erreur, sans adresse canonique et hors index.
    pub indexable: bool,
    pub jsonld: Option<serde_json::Value>,
}

/// Une feuille façon portfolio : marque « A/P — 0N » en haut, ligne de pied en bas.
pub fn feuille(
    l: Langue,
    id: &str,
    fond: &str,
    kicker: &str,
    numero: usize,
    pied: &str,
    contenu: Markup,
) -> Markup {
    html! {
        section.sheet.(fond) id=(id) aria-labelledby={ (id) "-titre" } {
            div.section-top { span.kicker { (kicker) } span.index-mark { "A/P — " (format!("{numero:02}")) } }
            (contenu)
            div.page-meta { span { (l.t("Le gant / ", "The glove / ")) (pied) } span { (format!("{numero:02} — {:02}", crate::pages::accueil::FEUILLES)) } }
        }
    }
}

pub fn gabarit(p: Page, contenu: Markup) -> String {
    let l = p.langue;
    let accueil = l.t("/", "/en/");
    let (fr, en) = match l {
        Langue::Fr => (p.chemin, p.autre),
        Langue::En => (p.autre, p.chemin),
    };
    let doc = html! {
        (DOCTYPE)
        html lang=(l.code()) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                script defer src="/_a/v.js" data-website-id="f9d416b5-8335-4e09-913d-8dda93c199fd" data-domains="gant.arthurp.fr" {}
                title { (p.titre) }
                meta name="description" content=(p.description);
                @if p.indexable {
                    link rel="canonical" href={ (SITE) (p.chemin) };
                    link rel="alternate" hreflang="fr" href={ (SITE) (fr) };
                    link rel="alternate" hreflang="en" href={ (SITE) (en) };
                    link rel="alternate" hreflang="x-default" href={ (SITE) (fr) };
                    meta property="og:url" content={ (SITE) (p.chemin) };
                } @else {
                    meta name="robots" content="noindex";
                }
                meta name="author" content="Arthur Puechberty";
                link rel="icon" href="/favicon.ico" sizes="any";
                meta property="og:title" content=(p.titre);
                meta property="og:description" content=(p.description);
                meta property="og:type" content="website";
                meta property="og:locale" content=(l.t("fr_FR", "en_GB"));
                meta property="og:locale:alternate" content=(l.t("en_GB", "fr_FR"));
                meta property="og:site_name" content=(l.t("Le gant d'Arthur Puechberty", "Arthur Puechberty's glove"));
                meta property="og:image" content={ (SITE) (url(l.t("og/carte.jpg", "og/card.jpg"))) };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content=(l.t("Pierre, feuille, perdu : le gant qui lit dans ta main", "Rock, paper, lost: the glove that reads your hand"));
                meta name="twitter:card" content="summary_large_image";
                @if let Some(j) = &p.jsonld { (jsonld(j)) }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="preload" href=(url("fonts/space-grotesk.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(url("css/site.css"));
            }
            body {
                a.skip-link href="#contenu" { (l.t("Aller au contenu principal", "Skip to main content")) }
                header.topbar {
                    a.brand href=(l.site("https://portfolio.arthurp.fr")) { "Arthur " b { "Puechberty." } }
                    a.brand-outil href=(accueil) { (l.t("/ Le gant", "/ The glove")) }
                    nav aria-label=(l.t("Navigation principale", "Main navigation")) {
                        a href={ (accueil) "#principe" } { (l.t("Le principe", "How it works")) }
                        a href={ (accueil) "#gant" } { (l.t("Le gant", "The glove")) }
                        a href={ (accueil) "#capot" } { (l.t("Sous le capot", "Under the hood")) }
                        a href={ (accueil) "#code" } { (l.t("Le code", "The code")) }
                    }
                    div.topbar-actions {
                        @match l {
                            Langue::Fr => a.lang-switch href=(en) hreflang="en" lang="en" title="Read this page in English" { "EN" },
                            Langue::En => a.lang-switch href=(fr) hreflang="fr" lang="fr" title="Lire cette page en français" { "FR" },
                        }
                        (mes_sites::bouton(l))
                    }
                }
                main.page-stack #contenu { (contenu) }
                (visionneuse(l))
                (mes_sites::mes_sites(SITE, l))
                footer.website-footer {
                    span { "© 2026 Arthur Puechberty" }
                    span { (l.t("Projet du hackathon de l'IUT de Bordeaux · ", "IUT de Bordeaux hackathon project · ")) a href=(DEPOT_JEU) { (l.t("code du jeu", "game code")) } " · " a href=(DEPOT_SITE) { (l.t("code de ce site", "code of this site")) } }
                    span.liens-legaux { a href=(l.t("/mentions-legales", "/en/legal-notice")) { (l.t("Mentions légales", "Legal notice")) } " · " a href=(l.t("/confidentialite", "/en/privacy")) { (l.t("Confidentialité", "Privacy")) } }
                }
                @match l {
                    Langue::Fr => aside.lang-hint data-lang-hint="en" hidden lang="en" { p { "This page is also available in English." } a href=(en) hreflang="en" { "Read in English" } button type="button" aria-label="Close" { "×" } },
                    Langue::En => aside.lang-hint data-lang-hint="fr" hidden lang="fr" { p { "Cette page existe aussi en français." } a href=(fr) hreflang="fr" { "Lire en français" } button type="button" aria-label="Fermer" { "×" } },
                }
                script src=(url("js/site.js")) defer {}
            }
        }
    };
    crate::langue::insecables(&doc.into_string())
}

/// Données structurées schema.org, échappées pour rester dans la balise <script>.
pub fn jsonld(valeur: &serde_json::Value) -> Markup {
    let s = serde_json::to_string(valeur)
        .expect("json")
        .replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(s)) } }
}

/// Une vidéo muette en boucle, lue quand elle est à l'écran (site.js) ; sans JS, les contrôles suffisent.
pub fn video(l: Langue, nom: &str, classe: &str) -> Markup {
    let v = crate::pages::medias::video(nom);
    html! {
        figure.(classe).zoom {
            video src=(url(&format!("media/{nom}.mp4"))) poster=(url(&format!("media/{nom}.webp"))) muted loop playsinline preload="metadata" controls title=(v.titre(l)) aria-label=(v.description(l)) data-auto {}
        }
    }
}

/// La visionneuse plein écran du portfolio (site.js l'ouvre au clic sur une photo ou une vidéo).
fn visionneuse(l: Langue) -> Markup {
    html! {
        div.zoom-dialog #zoom-dialog role="dialog" aria-modal="true" aria-label=(l.t("Photo ou vidéo agrandie", "Enlarged photo or video")) aria-hidden="true" hidden {
            div.zoom-backdrop {}
            div.zoom-ui {
                div.zoom-toolbar {
                    span { (l.t("LE GANT / GALERIE", "THE GLOVE / GALLERY")) }
                    button.zoom-close type="button" aria-label=(l.t("Fermer", "Close")) { (l.t("FERMER", "CLOSE")) " " span aria-hidden="true" { "×" } }
                }
                div.zoom-stage {
                    button.zoom-prev type="button" aria-label=(l.t("Précédente", "Previous")) { span aria-hidden="true" { "←" } }
                    figure.zoom-figure { div.zoom-art {} figcaption.zoom-caption {} }
                    button.zoom-next type="button" aria-label=(l.t("Suivante", "Next")) { span aria-hidden="true" { "→" } }
                }
                div.zoom-foot {
                    span.zoom-count aria-live="polite" {}
                    span { (l.t("← → NAVIGUER · ÉCHAP POUR FERMER", "← → NAVIGATE · ESC TO CLOSE")) }
                }
            }
        }
    }
}
