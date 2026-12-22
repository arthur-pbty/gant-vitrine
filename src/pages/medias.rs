//! Les vidéos et photos du site, décrites une seule fois : la page, les données
//! structurées (VideoObject) et le sitemap vidéo/image s'en servent.

use crate::assets::url;
use crate::pages::gabarit::SITE;
use crate::Langue;

/// Date de mise en ligne (sitemap `lastmod`, `uploadDate` des vidéos).
pub const MISE_A_JOUR: &str = "2026-12-18";

pub struct Video {
    pub nom: &'static str,
    pub titre: (&'static str, &'static str),
    /// Description complète, aussi texte alternatif de la vidéo dans la page.
    pub description: (&'static str, &'static str),
    pub secondes: u32,
}

impl Video {
    pub fn titre(&self, l: Langue) -> &'static str {
        l.t(self.titre.0, self.titre.1)
    }
    pub fn description(&self, l: Langue) -> &'static str {
        l.t(self.description.0, self.description.1)
    }
    pub fn fichier(&self) -> String {
        format!("{SITE}{}", url(&format!("media/{}.mp4", self.nom)))
    }
    pub fn image(&self) -> String {
        format!("{SITE}{}", url(&format!("media/{}.webp", self.nom)))
    }
    pub fn duree_iso(&self) -> String {
        format!("PT{}S", self.secondes)
    }
}

pub const VIDEOS: [Video; 5] = [
    Video {
        nom: "partie",
        titre: ("Une partie contre l'ordinateur", "A game against the computer"),
        description: (
            "Trois manches à l'écran : à chaque fois, l'ordinateur joue le coup qui bat celui du joueur.",
            "Three rounds on screen: each time, the computer plays the move that beats the player's.",
        ),
        secondes: 16,
    },
    Video {
        nom: "en-vrai",
        titre: ("Le gant en vrai, au hackathon", "The glove for real, at the hackathon"),
        description: (
            "Le gant pendant une partie : la main s'ouvre, l'écran affiche déjà le coup de l'ordinateur.",
            "The glove during a game: the hand opens, the screen already shows the computer's move.",
        ),
        secondes: 8,
    },
    Video {
        nom: "gant",
        titre: ("Le gant à capteurs de flexion", "The flex-sensor glove"),
        description: ("La main se ferme et s'ouvre avec le gant.", "The hand closes and opens with the glove on."),
        secondes: 2,
    },
    Video {
        nom: "main-3d",
        titre: ("La main 3D suit la vraie main", "The 3D hand follows the real hand"),
        description: (
            "La main 3D à l'écran suit les doigts et le poignet de la vraie main.",
            "The 3D hand on screen follows the fingers and wrist of the real hand.",
        ),
        secondes: 7,
    },
    Video {
        nom: "rock",
        titre: ("Le signe rock'n'roll caché", "The hidden rock'n'roll sign"),
        description: (
            "Le signe rock avec le gant : à l'écran, flammes, projecteurs et guitares.",
            "The rock sign with the glove: on screen, fire, spotlights and guitars.",
        ),
        secondes: 7,
    },
];

pub fn video(nom: &str) -> &'static Video {
    VIDEOS
        .iter()
        .find(|v| v.nom == nom)
        .expect("vidéo inconnue")
}

/// Photos de la page (fichier, légende FR, légende EN).
pub const PHOTOS: [(&str, &str, &str); 2] = [
    (
        "gant-porte",
        "Le gant porté : un capteur sur chaque doigt et la carte électronique sur le dos de la main.",
        "The glove worn: a sensor on each finger and the circuit board on the back of the hand.",
    ),
    (
        "kit",
        "Les pièces avant montage : les bagues des doigts, la carte et l'Arduino.",
        "The parts before assembly: the finger rings, the board and the Arduino.",
    ),
];

/// Données structurées schema.org d'une vidéo.
pub fn video_jsonld(v: &Video, l: Langue) -> serde_json::Value {
    serde_json::json!({
        "@type": "VideoObject",
        "name": v.titre(l),
        "description": v.description(l),
        "thumbnailUrl": v.image(),
        "contentUrl": v.fichier(),
        "uploadDate": format!("{MISE_A_JOUR}T00:00:00+01:00"),
        "duration": v.duree_iso(),
        "inLanguage": l.code(),
    })
}
