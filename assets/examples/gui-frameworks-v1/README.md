# One task list app, six Rust GUI frameworks

These are the apps behind <https://builtwithrust.com/guides/rust-gui-frameworks>.
Each folder is a separate Cargo project. They were tested with Rust 1.100.1 on Linux.

```sh
cd egui
cargo run --release
TASKS=5000 cargo run --release   # start with a longer list
```

Tauri needs one more flag to include its HTML page in the program:

```sh
cd tauri
cargo run --release --features custom-protocol
```

On Linux, Tauri and Dioxus need the WebKitGTK 4.1 development packages. See the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/#linux).

`cargo build --profile small` uses the size-tuned settings from the guide.
