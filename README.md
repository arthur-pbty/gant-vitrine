# gant-vitrine

The showcase site of **[gant-pierre-feuille-ciseau](https://github.com/arthur-pbty/gant-pierre-feuille-ciseau)**, a rock-paper-scissors game played with a sensor glove, where the computer recognises your move while your hand is still opening. Built at the IUT de Bordeaux hackathon by Arthur Puechberty and Amine Jebali.

Live at **https://gant.arthurp.fr** (French) and **https://gant.arthurp.fr/en/** (English).

![Rock, paper, lost](assets/og/card.jpg)

## What's inside

- One Rust binary ([axum](https://github.com/tokio-rs/axum) + [maud](https://maud.lambda.xyz/)): pages, CSS, fonts, photos and videos are all embedded at compile time.
- Same look as the rest of [arthurp.fr](https://portfolio.arthurp.fr): paper sheets, light theme, self-hosted fonts.
- Bilingual: French at `/`, English at `/en/`, with `hreflang` links and a language hint.
- Videos are served with HTTP `Range` support (206 / 416), play only while on screen and never autoplay with *reduced motion*.
- Strict security headers: a `self`-only Content Security Policy, no cookies, no analytics, no third-party requests.

```
src/
  lib.rs            routes, security headers, sitemap
  assets.rs         embedded files, cache busting, byte ranges
  pages/accueil.rs  the page itself, in French and English
  pages/gabarit.rs  shared layout (top bar, “Mes sites”, footer)
assets/             css, js, fonts, media (mp4 + posters), og images
tests/site.rs       routes, languages, links, assets, ranges, headers
```

## Run it

```sh
cargo run                 # http://127.0.0.1:8080
cargo test
docker compose up -d      # container on port 8090
```

`BIND_ADDR` sets the listening address (default `127.0.0.1:8080`).

## Credits

Game: Arthur Puechberty & Amine Jebali. Glove, firmware and starter kit: Grégoire Passault, for the IUT de Bordeaux hackathon. Photos and videos were taken during the hackathon.
