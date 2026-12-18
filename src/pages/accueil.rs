//! La page d'accueil : le projet raconté en six feuilles.

use crate::assets::url;
use crate::pages::gabarit::{feuille, gabarit, video, Page, DEPOT_JEU, DEPOT_SITE, SITE};
use crate::Langue;
use maud::{html, Markup, PreEscaped};

/// Nombre de feuilles de la page (pour « 03 — 06 » en bas de chaque feuille).
pub const FEUILLES: usize = 6;

pub fn page(l: Langue) -> String {
    let (chemin, autre) = (l.t("/", "/en/"), l.t("/en/", "/"));
    let jsonld = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "CreativeWork",
        "name": l.t("Pierre, feuille, ciseau avec un gant à capteurs", "Rock, paper, scissors with a sensor glove"),
        "description": l.t(DESCRIPTION_FR, DESCRIPTION_EN),
        "url": format!("{SITE}{chemin}"),
        "inLanguage": l.code(),
        "dateCreated": "2026-12-17",
        "author": [
            { "@type": "Person", "name": "Arthur Puechberty", "url": l.site("https://portfolio.arthurp.fr") },
            { "@type": "Person", "name": "Amine Jebali" }
        ],
        "isBasedOn": DEPOT_JEU,
        "keywords": "Arduino, Python, three.js, gesture recognition, hackathon"
    });
    gabarit(
        Page {
            langue: l,
            autre,
            chemin,
            titre: l.t(
                "Pierre, feuille, perdu — le gant qui lit dans ta main",
                "Rock, paper, lost — the glove that reads your hand",
            ),
            description: l.t(DESCRIPTION_FR, DESCRIPTION_EN),
            indexable: true,
            jsonld: Some(jsonld),
        },
        html! {
            (couverture(l))
            (principe(l))
            (gant(l))
            (capot(l))
            (rock(l))
            (code(l))
        },
    )
}

const DESCRIPTION_FR: &str = "Un gant à capteurs et un ordinateur qui reconnaît ton geste pendant que ta main s'ouvre, pour jouer le coup gagnant avant la fin. Projet du hackathon de l'IUT de Bordeaux.";
const DESCRIPTION_EN: &str = "A sensor glove and a computer that recognises your move while your hand is still opening, and plays the winning move before you finish. IUT de Bordeaux hackathon project.";

fn couverture(l: Langue) -> Markup {
    html! {
        section.sheet.cover #couverture aria-labelledby="couverture-titre" {
            div.cover-left {
                div.cover-issue { span { (l.t("Hackathon", "Hackathon")) } span.slash {} span { "IUT de Bordeaux" } span.slash {} span { (l.t("Déc. 2026", "Dec. 2026")) } }
                div.cover-title {
                    h1 #couverture-titre aria-label=(l.t("Pierre, feuille, perdu.", "Rock, paper, lost.")) {
                        span aria-hidden="true" { (l.t("Pierre,", "Rock,")) }
                        span aria-hidden="true" { (l.t("feuille,", "paper,")) }
                        span aria-hidden="true" { (l.t("perdu.", "lost.")) }
                    }
                    span.turn { (l.t("l'ordinateur a déjà joué.", "the computer has already played.")) }
                }
                div.cover-desc {
                    span.star aria-hidden="true" { "✳" }
                    div {
                        p { (PreEscaped(l.t(
                            "Un gant bourré de capteurs, et un ordinateur qui <b>lit ta main pendant qu'elle s'ouvre</b>. Il reconnaît pierre, feuille ou ciseau dès le début du geste, et joue le coup qui le bat avant que tes doigts soient arrivés.",
                            "A glove packed with sensors, and a computer that <b>reads your hand while it is opening</b>. It recognises rock, paper or scissors from the start of the move, and plays the one that beats it before your fingers get there.",
                        ))) }
                        p { (l.t("Construit en une journée, à deux, au hackathon de l'IUT de Bordeaux.", "Built in one day, by two of us, at the IUT de Bordeaux hackathon.")) }
                        div.actions {
                            a.bouton href=(DEPOT_JEU) { (l.t("Le code sur GitHub ↗", "Code on GitHub ↗")) }
                            a.bouton.secondaire href="#principe" { (l.t("Comment ça marche ↓", "How it works ↓")) }
                        }
                    }
                }
            }
            div.cover-right {
                (video("partie", l.t("Trois manches à l'écran : à chaque fois, l'ordinateur joue le coup qui bat celui du joueur.", "Three rounds on screen: each time, the computer plays the move that beats the player's."), "ecran"))
                div.pastille aria-hidden="true" { (l.t("codé en", "built in")) br; b { (l.t("1 jour", "1 day")) } }
            }
        }
    }
}

fn principe(l: Langue) -> Markup {
    let etapes = [
        (l.t("Poing fermé", "Fist closed"), l.t("Tu fermes le poing pour lancer la manche. Pendant le « 1, 2, 3 », le jeu enregistre la forme de ton poing à toi.", "You close your fist to start the round. During the “1, 2, 3” countdown, the game records the shape of your own fist.")),
        (l.t("« Joue ! »", "“Play!”"), l.t("Tu ouvres la main. Le jeu regarde de combien chaque doigt s'est ouvert par rapport à ce poing, 25 fois par seconde.", "You open your hand. The game measures how far each finger has opened compared to that fist, 25 times a second.")),
        (l.t("Deviné", "Guessed"), l.t("Dès que l'index et le majeur ont fait environ 15 % du chemin, le geste est connu : l'ordinateur joue le coup gagnant.", "As soon as the index and middle fingers have travelled about 15 % of the way, the move is known: the computer plays the winning one.")),
    ];
    feuille(
        l,
        "principe",
        "fond-menthe",
        l.t("Chapitre 01 · Le principe", "Chapter 01 · The idea"),
        2,
        l.t("le tour de magie", "the magic trick"),
        html! {
            div.title-row {
                h2.heading #principe-titre { (l.t("Le tour", "The")) br; (l.t("de magie", "magic trick")) span.point { "." } }
                p { (l.t("À la fin de ton geste, il est trop tard. Alors on regarde le début.", "By the end of your move, it's too late. So we look at the start.")) }
            }
            div.deux {
                ol.etapes {
                    @for (i, (titre, texte)) in etapes.iter().enumerate() {
                        li { span.n { (format!("{:02}", i + 1)) } div { h3 { (titre) } p { (texte) } } }
                    }
                }
                div {
                    (video("en-vrai", l.t("Le gant pendant une partie : la main s'ouvre, l'écran affiche déjà le coup de l'ordinateur.", "The glove during a game: the hand opens, the screen already shows the computer's move."), "film"))
                    p.legende { (l.t("En vrai, au hackathon : la main n'a pas fini de s'ouvrir que l'ordinateur a joué.", "For real, at the hackathon: the hand hasn't finished opening and the computer has played.")) }
                }
            }
            p.lire { (PreEscaped(l.t(
                "Pour que la partie reste juste, l'ordinateur ne montre son coup qu'une fois ton geste figé. Changer de geste après coup ne sert à rien : le premier compte. Et un mode <b>« Au hasard »</b> le fait jouer sans regarder.",
                "To keep it fair, the computer only reveals its move once yours is locked in. Changing your move afterwards doesn't help: the first one counts. And an <b>“Au hasard”</b> (random) mode makes it play without looking.",
            ))) }
        },
    )
}

fn gant(l: Langue) -> Markup {
    let faits = [
        (
            l.t("Doigts", "Fingers"),
            l.t(
                "4 capteurs de flexion (le pouce n'en a pas)",
                "4 flex sensors (no sensor on the thumb)",
            ),
        ),
        (
            l.t("Mouvement", "Motion"),
            l.t(
                "accéléromètre et gyroscope sur le dos de la main",
                "accelerometer and gyroscope on the back of the hand",
            ),
        ),
        (
            l.t("Carte", "Board"),
            l.t("Arduino Uno, reliée en USB", "Arduino Uno, over USB"),
        ),
        (
            l.t("Cadence", "Rate"),
            l.t("25 mesures par seconde", "25 readings a second"),
        ),
    ];
    feuille(
        l,
        "gant",
        "fond-papier",
        l.t("Chapitre 02 · Le matériel", "Chapter 02 · The hardware"),
        3,
        l.t("le matériel", "the hardware"),
        html! {
            div.title-row {
                h2.heading #gant-titre { (l.t("Le gant", "The glove")) span.point { "." } }
                p { (l.t("Du plastique souple imprimé en 3D, des fils et quatre capteurs.", "Soft 3D-printed plastic, wires and four sensors.")) }
            }
            div.galerie {
                figure.photo.penche.zoom { img src=(url("media/gant-porte.jpg")) alt=(l.t("Le gant porté : un capteur sur chaque doigt et la carte électronique sur le dos de la main.", "The glove worn: a sensor on each finger and the circuit board on the back of the hand.")) loading="lazy" width="825" height="1100"; figcaption { (l.t("Porté", "Worn")) } }
                (video("gant", l.t("La main se ferme et s'ouvre avec le gant.", "The hand closes and opens with the glove on."), "photo"))
                figure.photo.penche-autre.zoom { img src=(url("media/kit.jpg")) alt=(l.t("Les pièces avant montage : les bagues des doigts, la carte et l'Arduino.", "The parts before assembly: the finger rings, the board and the Arduino.")) loading="lazy" width="825" height="1100"; figcaption { (l.t("En pièces", "In parts")) } }
            }
            dl.faits {
                @for (cle, valeur) in faits { div { dt { (cle) } dd { (valeur) } } }
            }
            p.note { (PreEscaped(l.t(
                "Le gant, sa carte et la bibliothèque pour le lire faisaient partie du kit fourni par l'organisation du hackathon (Grégoire Passault). <b>Le jeu, la reconnaissance et l'anticipation des gestes, c'est nous.</b>",
                "The glove, its board and the library to read it came in the kit provided by the hackathon organisers (Grégoire Passault). <b>The game, the gesture recognition and the anticipation are ours.</b>",
            ))) }
        },
    )
}

fn capot(l: Langue) -> Markup {
    let chaine = [
        (
            l.t("Le gant", "The glove"),
            l.t("4 capteurs + centrale inertielle", "4 sensors + IMU"),
        ),
        ("Arduino", l.t("port série USB, 25 Hz", "USB serial, 25 Hz")),
        (
            l.t("Moniteur", "Monitor"),
            l.t(
                "calibrage, orientation ; diffusion ZeroMQ",
                "calibration, orientation; ZeroMQ broadcast",
            ),
        ),
        (
            l.t("Le jeu", "The game"),
            l.t(
                "règles en Python, serveur Flask",
                "rules in Python, Flask server",
            ),
        ),
        (
            l.t("Navigateur", "Browser"),
            l.t(
                "scène 3D three.js, flux SSE",
                "three.js 3D scene, SSE stream",
            ),
        ),
    ];
    feuille(
        l,
        "capot",
        "fond-brume",
        l.t("Chapitre 03 · La technique", "Chapter 03 · The tech"),
        4,
        l.t("sous le capot", "under the hood"),
        html! {
            div.title-row {
                h2.heading #capot-titre { (l.t("Sous le", "Under the")) br; (l.t("capot", "hood")) span.point { "." } }
                p { (l.t("Du doigt qui plie à la main 3D à l'écran, en cinq étapes.", "From a bending finger to the 3D hand on screen, in five steps.")) }
            }
            ol.chaine aria-label=(l.t("Le chemin des données", "The data path")) {
                @for (nom, detail) in chaine { li { b { (nom) } span { (detail) } } }
            }
            div.deux {
                div.explications {
                    h3 { (l.t("Reconnaître une main", "Recognising a hand")) }
                    p { (l.t(
                        "Chaque doigt donne une valeur entre 0 (à plat) et 1 (poing fermé). Nous avons enregistré quelques secondes de chaque geste ; la médiane de chaque doigt donne une main de référence. Une main est classée comme la référence la plus proche, ou « inconnue » si elle ne ressemble à aucune.",
                        "Each finger gives a value between 0 (flat) and 1 (closed fist). We recorded a few seconds of each move; the median of each finger gives a reference hand. A hand is classified as the nearest reference, or “unknown” if it looks like none of them.",
                    )) }
                    h3 { (l.t("Anticiper le geste", "Anticipating the move")) }
                    p { (l.t(
                        "Le jeu compare la main à ton poing du départ. Si l'annulaire et l'auriculaire s'ouvrent beaucoup moins que l'index et le majeur, c'est ciseau ; sinon, feuille. Si la main est toujours fermée 0,6 s après « Joue ! », c'est pierre.",
                        "The game compares your hand to your starting fist. If the ring and little fingers open much less than the index and middle fingers, it's scissors; otherwise, paper. If the hand is still closed 0.6 s after “Play!”, it's rock.",
                    )) }
                }
                figure.extrait {
                    figcaption { "pfc/gestes.py" }
                    pre { code { (EXTRAIT) } }
                }
            }
            div.deux.inverse {
                (video("main-3d", l.t("La main 3D à l'écran suit les doigts et le poignet de la vraie main.", "The 3D hand on screen follows the fingers and wrist of the real hand."), "film vertical"))
                div.explications {
                    h3 { (l.t("La main 3D suit la tienne", "The 3D hand follows yours")) }
                    p { (l.t(
                        "La page du jeu reçoit l'état du gant en continu et anime une main en three.js : la flexion des doigts, et l'orientation du poignet calculée à partir de l'accéléromètre et du gyroscope. En face, la main de l'ordinateur.",
                        "The game page receives the glove's state continuously and animates a three.js hand: finger bending, and wrist orientation computed from the accelerometer and gyroscope. Opposite, the computer's hand.",
                    )) }
                    p { (l.t(
                        "Le calibrage (main ouverte, main fermée) se fait directement depuis la page du jeu.",
                        "Calibration (open hand, closed hand) is done directly from the game page.",
                    )) }
                }
            }
        },
    )
}

const EXTRAIT: &str = r#"def ouverture(poing, main):
    """De combien la main s'est ouverte depuis le poing."""
    ecarts = [p - m for p, m in zip(poing, main)]
    return (ecarts[0] + ecarts[1]) / 2, (ecarts[2] + ecarts[3]) / 2


def feuille_ou_ciseau(avant, arriere):
    """Annulaire et auriculaire nettement en retard : ciseau."""
    return "CISEAU" if arriere < RAPPORT_CISEAU * avant else "FEUILLE""#;

fn rock(l: Langue) -> Markup {
    feuille(
        l,
        "rock",
        "fond-jaune",
        l.t("Bonus · Le signe caché", "Bonus · The hidden sign"),
        5,
        l.t("rock'n'roll", "rock'n'roll"),
        html! {
            div.title-row {
                h2.heading #rock-titre { "Rock'n'" br; "roll" span.point { "." } }
                p { (l.t("Fais les cornes avec la main, et le jeu part en concert.", "Make the horns with your hand, and the game turns into a concert.")) }
            }
            div.deux {
                (video("rock", l.t("Le signe rock avec le gant : à l'écran, flammes, projecteurs et guitares.", "The rock sign with the glove: on screen, fire, spotlights and guitars."), "film"))
                div.explications {
                    p { (l.t(
                        "Index et auriculaire tendus, majeur et annulaire pliés : la scène passe de nuit, des flammes montent, deux guitares arrivent en tournoyant, et les deux mains secouent la tête en rythme. Le concert dure tant que tu gardes le signe.",
                        "Index and little finger out, middle and ring fingers bent: the scene goes dark, flames rise, two guitars spin in, and both hands headbang in time. The concert lasts as long as you hold the sign.",
                    )) }
                    p { (l.t(
                        "Tout est fabriqué dans la page, sans aucun fichier : les guitares sont modélisées en code, et la musique (riff saturé, batterie, foule) est synthétisée en direct avec la Web Audio API.",
                        "Everything is made in the page, with no files at all: the guitars are modelled in code, and the music (distorted riff, drums, crowd) is synthesised live with the Web Audio API.",
                    )) }
                }
            }
        },
    )
}

fn code(l: Langue) -> Markup {
    let chiffres = [
        ("1", l.t("journée de hackathon", "day of hackathon")),
        (
            "25",
            l.t("mesures du gant par seconde", "glove readings per second"),
        ),
        ("24", l.t("tests automatiques", "automated tests")),
    ];
    let techno = [
        "Python",
        "Flask",
        "ZeroMQ",
        "three.js",
        "Web Audio",
        "Arduino",
        "pytest",
        "GitHub Actions",
    ];
    feuille(
        l,
        "code",
        "fond-papier",
        l.t(
            "Chapitre 04 · Le code et l'équipe",
            "Chapter 04 · The code and the team",
        ),
        6,
        l.t("le code", "the code"),
        html! {
            div.title-row {
                h2.heading #code-titre { (l.t("Le code", "The code")) span.point { "." } }
                p { (l.t("Tout est ouvert, avec les enregistrements du gant et les tests.", "It's all open, with the glove recordings and the tests.")) }
            }
            div.chiffres {
                @for (n, texte) in chiffres { div.chiffre { b { (n) } small { (texte) } } }
            }
            ul.technos aria-label=(l.t("Technologies", "Technologies")) { @for t in techno { li { (t) } } }
            div.deux {
                div.explications {
                    h3 { (l.t("Testé sans gant", "Tested without a glove")) }
                    p { (l.t(
                        "Les tests rejouent des manches complètes avec des mains tirées des vrais enregistrements : poing, compte à rebours, geste. Ils tournent sur GitHub à chaque modification. Un mode simulation lance aussi le jeu sans matériel.",
                        "The tests replay full rounds with hands taken from the real recordings: fist, countdown, move. They run on GitHub on every change. A simulation mode also runs the game without any hardware.",
                    )) }
                    div.actions {
                        a.bouton href=(DEPOT_JEU) { (l.t("Le dépôt du jeu ↗", "Game repository ↗")) }
                        a.bouton.secondaire href=(DEPOT_SITE) { (l.t("Le code de ce site (Rust) ↗", "This site's code (Rust) ↗")) }
                    }
                }
                div.explications {
                    h3 { (l.t("L'équipe", "The team")) }
                    ul.equipe {
                        li { a href=(l.site("https://portfolio.arthurp.fr")) { b { "Arthur Puechberty" } } }
                        li { b { "Amine Jebali" } }
                    }
                    p { (l.t("Le jeu, la reconnaissance des gestes et l'anticipation ont été écrits à deux, pendant la journée du hackathon.", "The game, the gesture recognition and the anticipation were written by the two of us, during the day of the hackathon.")) }
                    p.note { (l.t(
                        "Kit de départ (gant, firmware, bibliothèque smart_glove, modèle 3D de la main) : Grégoire Passault, pour le hackathon de l'IUT de Bordeaux.",
                        "Starter kit (glove, firmware, smart_glove library, 3D hand model): Grégoire Passault, for the IUT de Bordeaux hackathon.",
                    )) }
                }
            }
        },
    )
}
