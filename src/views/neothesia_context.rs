//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const RELEASE: &str = "https://github.com/PolyMeilex/Neothesia/releases/tag/v0.5.1";
const FLATHUB: &str = "https://flathub.org/apps/details/com.github.polymeilex.neothesia";
const AUR: &str = "https://aur.archlinux.org/packages/neothesia";
const SOUNDFONT: &str = "https://github.com/PolyMeilex/Neothesia/blob/v0.5.1/default.sf2";
const SF2_LOOKUP: &str = "https://github.com/PolyMeilex/Neothesia/blob/v0.5.1/neothesia-core/src/utils/resources.rs";
const CLI_ARGS: &str = "https://github.com/PolyMeilex/Neothesia/blob/v0.5.1/neothesia-cli/src/cli.rs";
const ENCODERS: &str = "https://github.com/PolyMeilex/Neothesia/blob/v0.5.1/ffmpeg-encoder/src/video.rs";
const STATIC_FFMPEG: &str = "https://github.com/PolyMeilex/Neothesia/commit/8b452f75284166b9947e8ee32c84d7601c6cb756";
const WINDOWS_DLLS: &str = "https://github.com/PolyMeilex/Neothesia/commit/82df14cc16a27fba7262a73f24c74c65473d9276";
const INSTALL_DOCS: &str = "https://polymeilex.github.io/Neothesia/pages/installation.html";
const VIDEO_DOCS: &str = "https://polymeilex.github.io/Neothesia/pages/video-encoding.html";

const RENDER: &str = "neothesia-cli song.mid song.mp4 --soundfont default.sf2";
const RENDER_720: &str = "neothesia-cli song.mid song-720p.mp4 --soundfont default.sf2 --width 1280 --height 720";
const LIBS: &str = "sudo apt install libavcodec60 libavformat60 libavutil58 libswscale7";

fn download(href: &str, action: &str, label: &str) -> Markup {
    html! {
        a href=(href) rel="noopener nofollow"
            data-ph-capture-attribute-bwr-action=(action)
            data-ph-capture-attribute-bwr-project="neothesia"
            data-ph-capture-attribute-bwr-surface="neothesia_downloads"
            data-ph-capture-attribute-bwr-schema="1" { (label) }
    }
}

pub fn context() -> Markup {
    html! {
        section class="task-guide prose neothesia-context" aria-labelledby="neothesia-downloads" {
            h2 id="neothesia-downloads" { "Which Neothesia download should you use?" }
            p {
                "The latest release is v0.5.1, from October 16, 2026. The download you pick decides whether the built-in synth makes a sound the first time you open a song."
            }
            ul {
                li {
                    strong { "Linux, Flathub: " }
                    (download(FLATHUB, "package_visit", "the Flathub app"))
                    " installs Neothesia's own " code { "default.sf2" } " SoundFont with the app, so songs play with sound straight away. "
                    "On December 13 it was still on 0.5.0. It contains the desktop app only, not the video renderer."
                }
                li {
                    strong { "Arch Linux, AUR: " }
                    "the " (download(AUR, "package_visit", "neothesia AUR package")) " was at 0.5.1. It builds from source and is maintained by a community member; the project labels it unofficial."
                }
                li {
                    strong { "Windows, macOS and Ubuntu: " }
                    "the " (download(RELEASE, "release_visit", "v0.5.1 release")) " has " code { "neothesia.exe" } ", " code { "neothesia-macos.zip" } " and " code { "neothesia-ubuntu.zip" }
                    " for the app, and " code { "neothesia-cli.exe" } " and " code { "neothesia-cli-ubuntu.zip" } " for the command-line video renderer. There is no macOS build of the renderer."
                }
            }
            h3 { "No sound from the built-in synth?" }
            p {
                "The macOS app bundles the SoundFont. The Linux and Windows release downloads do not, so falling notes play in silence until you add one. "
                "Download " a href=(SOUNDFONT) { code { "default.sf2" } } " from the repository, then:"
            }
            ul {
                li { "on Linux, put it in " code { "~/.config/neothesia/" } " (or " code { "$XDG_CONFIG_HOME/neothesia/" } " if you set that variable);" }
                li { "on Windows, put it in the same folder as " code { "neothesia.exe" } ";" }
                li { "or choose any " code { ".sf2" } " file from the menu inside the app." }
            }
            p {
                "Those are the places the app checks in " a href=(SF2_LOOKUP) { "its v0.5.1 source" } ", which match the project's " a href=(INSTALL_DOCS) { "installation page" } ". "
                "If you choose a MIDI device as the output in the main menu, that device makes the sound instead."
            }

            h2 id="neothesia-video" { "Render a MIDI file to MP4 with neothesia-cli" }
            p {
                code { "neothesia-cli" } " draws the same falling-note view without opening a window and saves it as a video at 60 frames per second. "
                "It renders 1920×1080 unless you pass " code { "--width" } " and " code { "--height" } ", which must both be even numbers. Both file paths are required:"
            }
            pre { code { (RENDER) } }
            pre { code { (RENDER_720) } }
            h3 { "What we saw with v0.5.1 on Linux" }
            ol {
                li {
                    strong { "Without " code { "--soundfont" } ", the video is silent. " }
                    "The MP4 still gets a stereo AAC track, but nothing plays on it: FFmpeg's " code { "volumedetect" } " measured −91.0 dB for both the mean and the peak of our eight-note test. "
                    "With " code { "default.sf2" } " the same file peaked at −15.2 dB. The renderer does not look for " code { "default.sf2" }
                    " in the current folder or in " code { "~/.config/neothesia/" } " the way the app does; the option is the only way to give it one."
                }
                li {
                    strong { "The output path is required. " }
                    "The project's " a href=(VIDEO_DOCS) { "video encoding page" } " shows " code { "neothesia-cli ./test.mid" } " writing to an " code { "out" } " folder. "
                    "v0.5.1 instead stops with " code { "error: the following required arguments were not provided: <MP4_FILE>" } "."
                }
                li {
                    strong { "The Linux renderer needs FFmpeg 6 libraries. " }
                    "The binary in " code { "neothesia-cli-ubuntu.zip" } " loads FFmpeg's shared libraries in the versions Ubuntu 24.04 ships. "
                    "On Debian 13, which has FFmpeg 7, it stopped before doing anything with " code { "error while loading shared libraries: libavutil.so.58" } ". "
                    "With Ubuntu 24.04's FFmpeg 6 packages on the library path it ran. On Ubuntu 24.04 those packages are:"
                }
            }
            pre { code { (LIBS) } }
            ol start="4" {
                li {
                    strong { "Video comes out as AV1. " }
                    "The renderer " a href=(ENCODERS) { "picks the first AV1 encoder FFmpeg has" } " (SVT-AV1, then libaom, then rav1e) and falls back to the container's default codec only if none exists. "
                    "With Ubuntu 24.04's FFmpeg it used SVT-AV1 1.7.0. Check that your video editor or upload site accepts AV1 before you render a long piece."
                }
                li {
                    strong { "Every video starts with three seconds of lead-in. " }
                    "Our test had four seconds of notes and produced a 7.08-second video, with the keyboard idle at the start."
                }
                li {
                    strong { "Without a GPU it is slow. " }
                    "The repository's 5 minute 37 second " code { "test.mid" } " took 7 minutes 39 seconds to render at 1280×720 on a 12-core machine with no graphics card, using Mesa's software Vulkan driver. "
                    "The file was about 40 MB. We did not time it on a graphics card."
                }
            }
            p {
                "Since v0.5.1, the main branch has two packaging changes that are not in a release yet: "
                a href=(STATIC_FFMPEG) { "one for the Linux renderer" } ", which the commit describes as fixing the static FFmpeg build, and "
                a href=(WINDOWS_DLLS) { "one that packs FFmpeg's DLLs" } " with the Windows renderer. "
                "Read the next release's notes before installing FFmpeg libraries for it. We have not tested builds from the main branch."
            }
            p {
                "Neothesia draws its window with " a href="/projects/winit" { "Winit" } " and renders with wgpu. "
                "See " a href="/?stack=wgpu" { "other projects built with wgpu" } " or more " a href="/categories/music-and-audio" { "music and audio apps built with Rust" } "."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-13" { "December 13, 2026" }
                " with the official v0.5.1 Linux downloads on Debian 13. The renderer ran on Mesa's software Vulkan driver with Ubuntu 24.04's FFmpeg 6 libraries; the timings above come from that setup. "
                "We rendered the repository's " code { "test.mid" } " and an eight-note scale, read each file with " code { "ffprobe" } " and looked at a frame. "
                "Download routes and versions were read from Flathub, the AUR and GitHub on the same day; command-line options come from " a href=(CLI_ARGS) { "the renderer's source" } ". "
                "We did not test the Windows or macOS downloads."
            }
        }
    }
}
