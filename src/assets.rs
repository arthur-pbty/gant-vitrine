//! Fichiers statiques embarqués dans le binaire : CSS, JS, polices, photos et vidéos.
//!
//! Les vidéos sont lues par morceaux (en-tête Range) : Safari refuse de lire une vidéo sans ça.

use axum::{
    body::Body,
    extract::Path,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use include_dir::{include_dir, Dir};

static ASSETS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/assets");

/// Type MIME, avec jeu de caractères pour les formats texte.
pub fn mime(path: &str) -> String {
    if path.ends_with(".woff2") {
        return "font/woff2".into();
    }
    let raw = mime_guess::from_path(path).first_or_octet_stream();
    match raw.essence_str() {
        "text/css" | "text/javascript" | "application/javascript" | "text/plain" => {
            format!("{}; charset=utf-8", raw.essence_str())
        }
        other => other.to_owned(),
    }
}

/// Plage demandée par `Range: bytes=…` (une seule plage), en indices inclusifs.
/// `None` si l'en-tête est absent ou illisible (on renvoie alors tout le fichier),
/// `Some(Err(()))` si la plage est hors du fichier.
pub fn plage(entete: Option<&str>, taille: usize) -> Option<Result<(usize, usize), ()>> {
    let spec = entete?.trim().strip_prefix("bytes=")?;
    if spec.contains(',') || taille == 0 {
        return None;
    }
    let (debut, fin) = spec.split_once('-')?;
    let (debut, fin) = match (debut.trim(), fin.trim()) {
        ("", n) => {
            let n: usize = n.parse().ok()?;
            if n == 0 {
                return Some(Err(()));
            }
            (taille.saturating_sub(n), taille - 1)
        }
        (d, "") => (d.parse().ok()?, taille - 1),
        (d, f) => (d.parse().ok()?, f.parse::<usize>().ok()?.min(taille - 1)),
    };
    if debut > fin || debut >= taille {
        return Some(Err(()));
    }
    Some(Ok((debut, fin)))
}

pub async fn servir(Path(path): Path<String>, entetes: HeaderMap) -> Response {
    let Some(file) = ASSETS.get_file(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let octets = file.contents();
    let demande = entetes.get(header::RANGE).and_then(|v| v.to_str().ok());
    let mut r = match plage(demande, octets.len()) {
        None => Response::new(Body::from(octets)),
        Some(Ok((debut, fin))) => {
            let mut r = Response::new(Body::from(&octets[debut..=fin]));
            *r.status_mut() = StatusCode::PARTIAL_CONTENT;
            let valeur = format!("bytes {debut}-{fin}/{}", octets.len());
            r.headers_mut().insert(
                header::CONTENT_RANGE,
                HeaderValue::from_str(&valeur).expect("en-tête valide"),
            );
            r
        }
        Some(Err(())) => {
            let valeur = format!("bytes */{}", octets.len());
            return (
                StatusCode::RANGE_NOT_SATISFIABLE,
                [(header::CONTENT_RANGE, valeur)],
            )
                .into_response();
        }
    };
    let h = r.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&mime(&path)).expect("mime valide"),
    );
    h.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=31536000, immutable"),
    );
    r
}

/// Contenu d'un fichier embarqué (pour les tests et l'image de partage).
pub fn contenu(path: &str) -> Option<&'static [u8]> {
    ASSETS.get_file(path).map(|f| f.contents())
}

/// Empreinte courte (FNV-1a 64 bits) d'un contenu, pour changer l'URL quand il change.
pub fn empreinte(octets: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in octets {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:08x}", h >> 32)
}

/// URL d'un fichier statique avec son empreinte : `/assets/css/site.css?v=1a2b3c4d`.
pub fn url(path: &str) -> String {
    match ASSETS.get_file(path) {
        Some(f) => format!("/assets/{path}?v={}", empreinte(f.contents())),
        None => panic!("fichier statique absent : assets/{path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une police préchargée doit avoir la même adresse dans la CSS, sinon elle est téléchargée deux fois.
    #[test]
    fn polices_a_la_meme_adresse_dans_la_css() {
        let mut vues = 0;
        for f in ASSETS.get_dir("css").expect("dossier css").files() {
            for bout in f.contents_utf8().expect("css en UTF-8").split("url(/assets/").skip(1) {
                let adresse = bout.split(')').next().expect("parenthèse fermante");
                let chemin = adresse.split('?').next().expect("chemin");
                assert_eq!(format!("/assets/{adresse}"), url(chemin), "dans {}", f.path().display());
                vues += 1;
            }
        }
        assert!(vues >= 4, "polices introuvables dans la CSS");
    }
}
