use axum::{body::Body, http::Request, response::Response};
use gant::{app, assets, pages::mes_sites::SITES};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn get_avec(path: &str, entetes: &[(&str, &str)]) -> Response {
    let mut req = Request::get(path);
    for (k, v) in entetes {
        req = req.header(*k, *v);
    }
    app()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn get(path: &str) -> Response {
    get_avec(path, &[]).await
}

async fn corps(r: Response) -> Vec<u8> {
    r.into_body().collect().await.unwrap().to_bytes().to_vec()
}

async fn texte(path: &str) -> String {
    let r = get(path).await;
    assert_eq!(r.status(), 200, "{path}");
    String::from_utf8(corps(r).await).unwrap()
}

#[tokio::test]
async fn pages_en_francais_et_en_anglais() {
    for (chemin, langue, mot) in [
        ("/", "fr", "perdu."),
        ("/en/", "en", "lost."),
        ("/mentions-legales", "fr", "Mentions légales"),
        ("/confidentialite", "fr", "Confidentialité"),
        ("/en/legal-notice", "en", "Legal notice"),
        ("/en/privacy", "en", "Privacy"),
    ] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 200, "{chemin}");
        assert_eq!(r.headers()["content-language"], langue, "{chemin}");
        let html = String::from_utf8(corps(r).await).unwrap();
        assert!(
            html.contains(&format!("<html lang=\"{langue}\">")),
            "{chemin}"
        );
        assert!(html.contains(mot), "{chemin} : « {mot} » absent");
    }
}

#[tokio::test]
async fn le_bloc_mes_sites_liste_les_onze_sites_dans_l_ordre() {
    let html = texte("/").await;
    let mut depuis = html
        .find("id=\"mes-sites\"")
        .expect("bloc Mes sites absent");
    for (url, ..) in SITES.iter().filter(|s| s.0 != "https://gant.arthurp.fr") {
        let lien = format!("href=\"{url}\"");
        let pos = html[depuis..]
            .find(&lien)
            .unwrap_or_else(|| panic!("{url} absent ou dans le désordre"));
        depuis += pos + lien.len();
    }
    assert!(
        html.contains("aria-current=\"page\""),
        "ce site doit être marqué « vous êtes ici »"
    );
    // En anglais, le bloc mène aux versions anglaises.
    assert!(texte("/en/")
        .await
        .contains("href=\"https://portfolio.arthurp.fr/en/\""));
}

#[tokio::test]
async fn liens_vers_les_depots_github() {
    let html = texte("/").await;
    assert!(html.contains("https://github.com/arthur-pbty/gant-pierre-feuille-ciseau"));
    assert!(html.contains("https://github.com/arthur-pbty/gant-vitrine"));
}

#[tokio::test]
async fn tous_les_fichiers_cites_par_les_pages_existent() {
    for page in ["/", "/en/", "/mentions-legales", "/en/privacy"] {
        let html = texte(page).await;
        let mut n = 0;
        for morceau in html.split("\"/assets/").skip(1) {
            let chemin = morceau.split(['"', '?']).next().unwrap();
            assert_eq!(
                get(&format!("/assets/{chemin}")).await.status(),
                200,
                "{page} cite /assets/{chemin}"
            );
            n += 1;
        }
        assert!(n >= 3, "{page} : trop peu de fichiers cités ({n})");
    }
}

#[tokio::test]
async fn chaque_video_a_son_image_d_attente() {
    let html = texte("/").await;
    let videos = html.matches("<video").count();
    assert_eq!(videos, 5);
    assert_eq!(html.matches("poster=\"/assets/media/").count(), videos);
}

#[tokio::test]
async fn les_videos_se_lisent_par_morceaux() {
    let total = assets::contenu("media/partie.mp4").unwrap().len();
    let r = get_avec("/assets/media/partie.mp4", &[("range", "bytes=0-99")]).await;
    assert_eq!(r.status(), 206);
    assert_eq!(r.headers()["content-type"], "video/mp4");
    assert_eq!(r.headers()["accept-ranges"], "bytes");
    assert_eq!(
        r.headers()["content-range"],
        format!("bytes 0-99/{total}").as_str()
    );
    assert_eq!(corps(r).await.len(), 100);

    let r = get_avec("/assets/media/partie.mp4", &[("range", "bytes=-10")]).await;
    assert_eq!(
        r.headers()["content-range"],
        format!("bytes {}-{}/{total}", total - 10, total - 1).as_str()
    );

    let r = get_avec(
        "/assets/media/partie.mp4",
        &[("range", &format!("bytes={total}-"))],
    )
    .await;
    assert_eq!(r.status(), 416);

    let r = get("/assets/media/partie.mp4").await;
    assert_eq!(r.status(), 200);
    assert_eq!(corps(r).await.len(), total);
}

#[test]
fn lecture_de_l_en_tete_range() {
    use assets::plage;
    assert_eq!(plage(None, 100), None);
    assert_eq!(plage(Some("bytes=10-19"), 100), Some(Ok((10, 19))));
    assert_eq!(plage(Some("bytes=90-"), 100), Some(Ok((90, 99))));
    assert_eq!(plage(Some("bytes=90-500"), 100), Some(Ok((90, 99))));
    assert_eq!(plage(Some("bytes=-5"), 100), Some(Ok((95, 99))));
    assert_eq!(plage(Some("bytes=100-"), 100), Some(Err(())));
    assert_eq!(plage(Some("bytes=20-10"), 100), Some(Err(())));
    assert_eq!(plage(Some("bytes=0-1,5-6"), 100), None);
    assert_eq!(plage(Some("pommes=0-1"), 100), None);
}

#[tokio::test]
async fn en_tetes_de_securite() {
    let r = get("/").await;
    assert_eq!(r.headers()["content-security-policy"], gant::CSP);
    assert!(gant::CSP.contains("media-src 'self'"));
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
    assert_eq!(r.headers()["x-frame-options"], "DENY");
}

#[tokio::test]
async fn aucune_ressource_externe() {
    for page in ["/", "/en/"] {
        let html = texte(page).await;
        for balise in [
            "<script src=\"http",
            "<link rel=\"stylesheet\" href=\"http",
            "src=\"https://",
        ] {
            assert!(
                !html.contains(balise),
                "{page} charge une ressource externe : {balise}"
            );
        }
    }
}

#[tokio::test]
async fn introuvable_et_redirections() {
    let r = get("/nexiste-pas").await;
    assert_eq!(r.status(), 404);
    assert!(String::from_utf8(corps(r).await)
        .unwrap()
        .contains("noindex"));
    assert_eq!(
        get("/en/nexiste-pas").await.headers()["content-language"],
        "en"
    );
    let r = get("/en").await;
    assert_eq!(r.status(), 308);
    assert_eq!(r.headers()["location"], "/en/");
}

#[tokio::test]
async fn sitemap_robots_sante() {
    let s = texte("/sitemap.xml").await;
    assert!(
        s.contains("<loc>https://gant.arthurp.fr/</loc>")
            && s.contains("<loc>https://gant.arthurp.fr/en/</loc>")
    );
    assert!(texte("/robots.txt")
        .await
        .contains("Sitemap: https://gant.arthurp.fr/sitemap.xml"));
    assert_eq!(texte("/healthz").await, "ok\n");
    assert_eq!(get("/favicon.ico").await.status(), 200);
}

#[tokio::test]
async fn photos_et_videos_s_ouvrent_dans_la_visionneuse() {
    for page in ["/", "/en/"] {
        let html = texte(page).await;
        assert!(
            html.contains("id=\"zoom-dialog\""),
            "{page} : visionneuse absente"
        );
        // 2 photos + 5 vidéos, toutes cliquables
        assert_eq!(html.matches(" zoom\"").count(), 7, "{page}");
    }
}

#[tokio::test]
async fn referencement_videos_et_sitemap() {
    use gant::pages::medias::VIDEOS;
    let html = texte("/").await;
    assert_eq!(
        html.matches("\"@type\":\"VideoObject\"").count(),
        VIDEOS.len()
    );
    let s = texte("/sitemap.xml").await;
    assert_eq!(s.matches("<lastmod>").count(), 6);
    assert_eq!(s.matches("<video:video>").count(), 2 * VIDEOS.len());
    assert_eq!(s.matches("<image:image>").count(), 4);
    assert!(
        !s.contains("l'"),
        "apostrophes non échappées dans le sitemap"
    );
    // Toutes les adresses du sitemap répondent.
    for loc in s
        .split("<loc>")
        .skip(1)
        .chain(s.split("_loc>").skip(1))
        .chain(s.split("<image:loc>").skip(1))
    {
        let url = loc.split('<').next().unwrap();
        if !url.starts_with("https://") {
            continue;
        }
        let chemin = url.strip_prefix("https://gant.arthurp.fr").unwrap();
        assert_eq!(get(chemin).await.status(), 200, "{url}");
    }
    // Description courte (Google coupe vers 155 caractères).
    for page in ["/", "/en/"] {
        let h = texte(page).await;
        let d = h
            .split("name=\"description\" content=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert!(
            d.chars().count() <= 160,
            "{page} : description de {} caractères",
            d.chars().count()
        );
    }
}
