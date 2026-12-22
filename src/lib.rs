//! gant.arthurp.fr : le gant pierre-feuille-ciseau du hackathon de l'IUT de Bordeaux, expliqué.

pub mod assets;
pub mod langue;
pub mod pages;

pub use langue::Langue;

use axum::{
    extract::{Path, Request},
    http::{header, HeaderMap, HeaderValue, StatusCode, Uri},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use pages::gabarit::SITE;

/// Tout vient du site lui-même ; les vidéos aussi (media-src).
pub const CSP: &str = "default-src 'self'; img-src 'self' data:; media-src 'self'; style-src 'self'; script-src 'self'; font-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'none'";

async fn securite(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("content-security-policy", HeaderValue::from_static(CSP));
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    r
}

/// Page HTML avec son en-tête Content-Language.
fn html(l: Langue, code: StatusCode, corps: String) -> Response {
    let mut r = (code, Html(corps)).into_response();
    let h = r.headers_mut();
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=600"),
    );
    h.insert(header::CONTENT_LANGUAGE, HeaderValue::from_static(l.code()));
    r
}

fn redirection(vers: &'static str) -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, vers)]).into_response()
}

/// Échappement XML minimal pour les textes du sitemap.
fn xml(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\'', "&apos;")
        .replace('"', "&quot;")
}

async fn sitemap() -> Response {
    use pages::medias::{MISE_A_JOUR, PHOTOS, VIDEOS};
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1" xmlns:video="http://www.google.com/schemas/sitemap-video/1.1">"#,
    );
    for (fr, en) in [
        ("/", "/en/"),
        ("/mentions-legales", "/en/legal-notice"),
        ("/confidentialite", "/en/privacy"),
    ] {
        let alternes = format!(
            r#"<xhtml:link rel="alternate" hreflang="fr" href="{SITE}{fr}"/><xhtml:link rel="alternate" hreflang="en" href="{SITE}{en}"/><xhtml:link rel="alternate" hreflang="x-default" href="{SITE}{fr}"/>"#
        );
        for (chemin, l) in [(fr, Langue::Fr), (en, Langue::En)] {
            s += &format!(
                "<url><loc>{SITE}{chemin}</loc><lastmod>{MISE_A_JOUR}</lastmod>{alternes}"
            );
            if fr == "/" {
                for (nom, ..) in PHOTOS {
                    s += &format!(
                        "<image:image><image:loc>{SITE}{}</image:loc></image:image>",
                        assets::url(&format!("media/{nom}.webp"))
                    );
                }
                for v in &VIDEOS {
                    s += &format!(
                        "<video:video><video:thumbnail_loc>{}</video:thumbnail_loc><video:title>{}</video:title><video:description>{}</video:description><video:content_loc>{}</video:content_loc><video:duration>{}</video:duration><video:publication_date>{MISE_A_JOUR}T00:00:00+01:00</video:publication_date><video:family_friendly>yes</video:family_friendly></video:video>",
                        v.image(),
                        xml(v.titre(l)),
                        xml(v.description(l)),
                        v.fichier(),
                        v.secondes
                    );
                }
            }
            s += "</url>";
        }
    }
    s += "</urlset>";
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        s,
    )
        .into_response()
}

async fn robots() -> Response {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!("User-agent: *\nAllow: /\nDisallow: /healthz\nSitemap: {SITE}/sitemap.xml\n"),
    )
        .into_response()
}

async fn introuvable(uri: Uri) -> Response {
    let l = if uri.path().starts_with("/en/") {
        Langue::En
    } else {
        Langue::Fr
    };
    html(l, StatusCode::NOT_FOUND, pages::legal::introuvable(l))
}

pub fn app() -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { html(Langue::Fr, StatusCode::OK, pages::accueil::page(Langue::Fr)) }),
        )
        .route(
            "/en/",
            get(|| async { html(Langue::En, StatusCode::OK, pages::accueil::page(Langue::En)) }),
        )
        .route("/en", get(|| async { redirection("/en/") }))
        .route("/index.html", get(|| async { redirection("/") }))
        .route(
            "/mentions-legales",
            get(|| async {
                html(
                    Langue::Fr,
                    StatusCode::OK,
                    pages::legal::mentions_legales(Langue::Fr),
                )
            }),
        )
        .route(
            "/confidentialite",
            get(|| async {
                html(
                    Langue::Fr,
                    StatusCode::OK,
                    pages::legal::confidentialite(Langue::Fr),
                )
            }),
        )
        .route(
            "/en/legal-notice",
            get(|| async {
                html(
                    Langue::En,
                    StatusCode::OK,
                    pages::legal::mentions_legales(Langue::En),
                )
            }),
        )
        .route(
            "/en/privacy",
            get(|| async {
                html(
                    Langue::En,
                    StatusCode::OK,
                    pages::legal::confidentialite(Langue::En),
                )
            }),
        )
        .route("/sitemap.xml", get(sitemap))
        .route("/robots.txt", get(robots))
        .route(
            "/healthz",
            get(|| async { ([(header::CACHE_CONTROL, "no-store")], "ok\n") }),
        )
        .route(
            "/favicon.ico",
            get(|h: HeaderMap| assets::servir(Path("favicon.ico".to_string()), h)),
        )
        .route("/assets/{*path}", get(assets::servir))
        .fallback(introuvable)
        .layer(middleware::from_fn(securite))
}
