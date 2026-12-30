//! Native, cached page in Spanish: apps written mostly in Rust that have a Spanish interface.
//! Coverage was counted from the translation files of each app's newest release on `CHECKED`.
use maud::{Markup, PreEscaped, html};

pub const PATH: &str = "/es/aplicaciones-hechas-en-rust";
pub const TITLE: &str = "Aplicaciones hechas en Rust que puedes usar en español";
pub const DESCRIPTION: &str = "Editores, reproductores, juegos y utilidades escritos en Rust para Windows, macOS, Linux y Android: qué parte está en español y cómo cambiar el idioma.";
const CHECKED: &str = "2026-12-30";
const CHECKED_LABEL: &str = "30 de diciembre de 2026";

/// Share of the interface text that has a Spanish translation, in percent.
#[derive(Clone, Copy)]
enum Spanish {
    /// 99% or more.
    Full,
    /// 90–98%.
    Nearly(u8),
    /// Under 90%.
    Partly(u8),
}
use Spanish::{Full, Nearly, Partly};

struct App {
    slug: &'static str,
    name: &'static str,
    job: &'static str,
    spanish: Spanish,
    runs_on: &'static str,
}

const fn app(
    slug: &'static str,
    name: &'static str,
    job: &'static str,
    spanish: Spanish,
    runs_on: &'static str,
) -> App {
    App { slug, name, job, spanish, runs_on }
}

const ALL_THREE: &str = "Windows, macOS, Linux";

const CREATIVE: &[App] = &[
    app(
        "photocraft",
        "PhotoCraft",
        "Editor de fotos que abre archivos PSD con capas",
        Partly(40),
        "Windows, macOS, Linux, FreeBSD, navegador",
    ),
    app("filmcraft", "FilmCraft", "Editor de vídeo", Nearly(93), "Windows, macOS, Linux, FreeBSD, navegador"),
    app(
        "concat",
        "Concat",
        "Editor de vídeo con subtítulos automáticos, en beta",
        Full,
        "Windows, macOS, Linux, Android",
    ),
    app("solidcraft", "SolidCraft", "Diseño 3D (CAD)", Full, "Windows, macOS, Linux, FreeBSD, navegador"),
    app("cap", "Cap", "Graba la pantalla y comparte el vídeo con un enlace", Partly(78), ALL_THREE),
    app("gyroflow", "Gyroflow", "Estabilizador de vídeo", Full, "Windows, macOS, Linux, Android, iOS"),
    app("rnote", "Rnote", "Notas a mano y bocetos", Nearly(95), ALL_THREE),
    app(
        "rustgis",
        "RustGIS",
        "Mapas y análisis de datos geográficos",
        Full,
        "Windows, macOS, Linux, Android, iOS, navegador",
    ),
];

const EVERYDAY: &[App] = &[
    app("rustdesk", "RustDesk", "Escritorio remoto", Full, "Windows, macOS, Linux, Android, iOS"),
    app("krokiet", "Krokiet", "Busca archivos duplicados e imágenes parecidas", Full, ALL_THREE),
    app("ludusavi", "Ludusavi", "Copias de seguridad de partidas guardadas", Nearly(93), ALL_THREE),
    app("sonora", "Sonora", "Reproductor de música en streaming y de archivos locales", Nearly(96), ALL_THREE),
    app("koharu", "Koharu", "Traduce manga y coloca el texto en los globos", Full, ALL_THREE),
    app("sniffnet", "Sniffnet", "Muestra el tráfico de red de tu equipo", Nearly(96), ALL_THREE),
    app("cartero", "Cartero", "Cliente HTTP para probar API", Full, ALL_THREE),
    app("jan", "Jan", "Chat con modelos de IA en tu propio equipo", Partly(62), ALL_THREE),
];

const GAMES: &[App] = &[
    app("arnis", "Arnis", "Convierte lugares reales en mundos de Minecraft", Full, ALL_THREE),
    app(
        "ruffle",
        "Ruffle",
        "Abre juegos y animaciones de Flash",
        Full,
        "Windows, macOS, Linux, extensión de navegador",
    ),
    app(
        "openfoot-manager",
        "Openfoot Manager",
        "Dirige un club de fútbol; se juega sin conexión",
        Nearly(97),
        ALL_THREE,
    ),
    app("veloren", "Veloren", "Juego de rol multijugador en un mundo de vóxeles", Partly(57), ALL_THREE),
];

/// Linux apps built on GNOME's libraries.
const GNOME: &[App] = &[
    app("loupe", "Loupe", "visor de imágenes", Full, ""),
    app("snapshot", "Snapshot", "cámara", Full, ""),
    app("video-trimmer", "Video Trimmer", "recorta vídeos", Full, ""),
    app("kooha", "Kooha", "graba la pantalla", Full, ""),
    app("amberol", "Amberol", "reproductor de música", Full, ""),
    app("shortwave", "Shortwave", "radio por internet", Full, ""),
    app("mousai", "Mousai", "reconoce canciones", Nearly(96), ""),
    app("fragments", "Fragments", "descargas de BitTorrent", Full, ""),
    app("newsflash", "NewsFlash", "lector de noticias RSS", Full, ""),
    app("fractal", "Fractal", "mensajería con Matrix", Full, ""),
    app("resources", "Resources", "monitor del sistema", Full, ""),
    app("pika-backup", "Pika Backup", "copias de seguridad", Full, ""),
    app("impression", "Impression", "graba imágenes de disco en un USB", Full, ""),
    app("authenticator", "Authenticator", "códigos de verificación en dos pasos", Full, ""),
    app("decoder", "Decoder", "lee y crea códigos QR", Full, ""),
    app("obfuscate", "Obfuscate", "tapa datos privados en una imagen", Full, ""),
    app("identity", "Identity", "compara imágenes y vídeos", Full, ""),
    app("hieroglyphic", "Hieroglyphic", "encuentra símbolos de LaTeX dibujándolos", Full, ""),
];

const TABLES: &[(&str, &str, &[App])] = &[
    ("foto-video-diseno", "Foto, vídeo, diseño y mapas", CREATIVE),
    ("uso-diario", "Archivos, música y uso diario", EVERYDAY),
    ("juegos", "Juegos y Minecraft", GAMES),
];

fn link(slug: &str, name: &str) -> Markup {
    html! {
        a href=(format!("/projects/{slug}"))
            data-ph-capture-attribute-bwr-action="project_open"
            data-ph-capture-attribute-bwr-project=(slug)
            data-ph-capture-attribute-bwr-surface="spanish_guide"
            data-ph-capture-attribute-bwr-schema="1" { (name) }
    }
}

fn coverage(spanish: Spanish) -> String {
    match spanish {
        Full => "Completo".into(),
        Nearly(share) => format!("Casi completo ({share} %)"),
        Partly(share) => format!("A medias ({share} %)"),
    }
}

fn table(title: &str, apps: &[App]) -> Markup {
    html! {
        div class="task-table-wrap" tabindex="0" role="region" aria-label={ (title) ", desplázate en horizontal" } {
            table class="task-table" {
                thead { tr { th scope="col" { "Aplicación" } th scope="col" { "Para qué sirve" } th scope="col" { "En español" } th scope="col" { "Funciona en" } } }
                tbody { @for a in apps {
                    tr {
                        th scope="row" { (link(a.slug, a.name)) }
                        td { (a.job) }
                        td { (coverage(a.spanish)) }
                        td { (a.runs_on) }
                    }
                } }
            }
        }
    }
}

pub fn body(site_url: &str) -> Markup {
    let url = format!("{site_url}{PATH}");
    let apps = || TABLES.iter().flat_map(|(_, _, apps)| apps.iter()).chain(GNOME);
    let total = apps().count();
    let partly = apps().filter(|a| matches!(a.spanish, Partly(_))).count();
    let ready = total - partly;
    let schema = serde_json::json!({
        "@context": "https://schema.org", "@graph": [
            {"@type": "Article", "@id": url, "url": url, "headline": TITLE, "inLanguage": "es",
             "datePublished": CHECKED, "dateModified": CHECKED,
             "author": {"@type": "Organization", "name": "Built with Rust editorial", "url": site_url}},
            {"@type": "ItemList", "name": "Aplicaciones hechas en Rust con interfaz en español", "numberOfItems": total,
             "itemListElement": apps().enumerate().map(|(i, a)| serde_json::json!({
                "@type": "ListItem", "position": i + 1, "name": a.name, "url": format!("{site_url}/projects/{}", a.slug)
             })).collect::<Vec<_>>()},
            {"@type": "BreadcrumbList", "itemListElement": [
                {"@type": "ListItem", "position": 1, "name": "Built with Rust", "item": site_url},
                {"@type": "ListItem", "position": 2, "name": TITLE, "item": url}]}
        ]
    });
    html! {
        article class="python-guide spanish-guide page" {
            nav class="small muted" aria-label="Ruta de navegación" { a href="/" hreflang="en" { "Built with Rust" } " / Español" }
            h1 { (TITLE) }
            p class="small muted" { "Built with Rust · " time datetime=(CHECKED) { (CHECKED_LABEL) } }
            p class="guide-lead" {
                "Estas " (total) " aplicaciones están escritas sobre todo en Rust y tienen traducción al español. Contamos los textos traducidos de cada una: en "
                (ready) " la interfaz está completa o casi completa, y en " (partly) " verás una mezcla de español e inglés."
            }
            p {
                "Cada nombre abre su ficha en este directorio, que está en inglés. Allí encontrarás el sitio oficial, el código fuente y qué parte del repositorio es Rust."
            }
            p class="python-table-hint small muted" { "Desplaza las tablas hacia los lados para ver todas las columnas." }

            @for (id, title, apps) in TABLES {
                h2 id=(id) { (title) }
                (table(title, apps))
            }
            p class="small muted" {
                "«Completo» significa que al menos el 99 % de los textos tiene traducción. "
                "En PhotoCraft, los menús están en español en un 85 %, pero solo un tercio de los demás textos está traducido."
            }

            h2 id="linux" { "Aplicaciones para Linux con GNOME" }
            p {
                "Estas se instalan desde Flathub y también funcionan en otros escritorios. Las " (GNOME.len()) " tienen el español completo, salvo Mousai (96 %)."
            }
            ul class="spanish-linux-apps" {
                @for a in GNOME { li { (link(a.slug, a.name)) ": " (a.job) } }
            }

            h2 id="cambiar-idioma" { "Cómo ponerlas en español" }
            p { "La mayoría usa el idioma de tu sistema, así que no tienes que hacer nada. Estas seis empiezan en inglés:" }
            ul {
                li { strong { "Ludusavi: " } "pestaña " strong { "Other" } ", opción " strong { "Language" } "." }
                li { strong { "Sniffnet: " } strong { "Settings" } ", sección " strong { "General" } "." }
                li { strong { "Jan: " } strong { "Settings" } ", sección " strong { "General" } "." }
                li { strong { "Concat" } ", " strong { "Openfoot Manager" } " y " strong { "Veloren" } ": opción " strong { "Language" } " en los ajustes." }
            }

            h2 id="sin-espanol" { "Las que todavía no están en español" }
            p {
                "No encontramos ninguna traducción en el código de " (link("zed", "Zed")) ", " (link("warp", "Warp")) ", " (link("lapce", "Lapce")) ", "
                (link("halloy", "Halloy")) ", " (link("espanso", "Espanso")) " ni " (link("yaak", "Yaak")) ". Solo están en inglés."
            }
            p {
                (link("mailcraft", "MailCraft")) ", un programa de correo y calendario, ofrece el español como versión preliminar; puedes cambiar el idioma en " strong { "File › Options" }
                ". Sus autores avisan de que casi toda la traducción es un borrador que ningún hablante nativo ha revisado."
            }

            h2 id="parte-en-rust" { "Con una parte en Rust" }
            p {
                "En estas, Rust es menos de la mitad del código. " (link("anki", "Anki")) " (tarjetas para memorizar), "
                (link("vibe", "Vibe")) " (convierte audio en texto) y " (link("modrinth-app", "Modrinth App"))
                " (mods de Minecraft) están en español casi por completo. " (link("appflowy", "AppFlowy")) " (notas y proyectos) está traducida en un 44 %."
            }

            h2 id="discord-spotify" { "¿Discord y Spotify están hechos en Rust?" }
            p {
                strong { "Discord, en parte. " } "Usa Rust desde al menos 2019. En diciembre de 2026 empezó a probar Phoenix, una versión de sus aplicaciones reescrita en Rust, con suscriptores de Nitro. "
                a href="https://discord.com/blog/discord-patch-notes-december-14-2026" hreflang="en" { "Lo cuenta en sus notas del 14 de diciembre" } "."
            }
            p {
                strong { "Spotify no ha dicho que lo esté. " } "En 2021 "
                a href="https://engineering.atspotify.com/2021/04/building-the-future-of-our-desktop-apps" hreflang="en" { "describió su aplicación de escritorio" }
                " como una interfaz web en React y TypeScript sobre código en C++. Lo que sí existe son clientes no oficiales escritos en Rust, como "
                (link("psst", "Psst")) " y " (link("spotify-player", "spotify_player")) ". Necesitan Spotify Premium."
            }

            h2 id="metodo" { "Cómo lo comprobamos" }
            p {
                "El " (CHECKED_LABEL) " buscamos archivos en español en los repositorios de GitHub y GitLab de las aplicaciones de este directorio. En cada una comparamos la versión publicada más reciente con su lista de textos en inglés o, en PhotoCraft y FilmCraft, con los textos de su código. "
                "Si una frase de tres o más palabras era igual en los dos idiomas, la contamos como no traducida."
            }
            p {
                "El porcentaje indica cuánto está traducido, no si está bien traducido. Tampoco instalamos las aplicaciones: el idioma con el que empiezan sale de su código. "
                "Incluimos solo las que tienen al menos la mitad del código en Rust, y elegimos una variedad de usos, no todas las que existen."
            }
            p {
                "¿Falta alguna? " a href="/submit" hreflang="en" { "Envíanosla" } " o mira "
                a href="/" hreflang="en" { "el directorio completo" } " y " a href="/categories/games" hreflang="en" { "los juegos hechos en Rust" } ", en inglés."
            }

            script type="application/ld+json" { (PreEscaped(schema.to_string().replace('<', "\\u003c"))) }
        }
    }
}
