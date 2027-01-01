# One task list app, four Rust frontend frameworks

These are the apps behind <https://builtwithrust.com/guides/rust-frontend-frameworks>.
Each Rust folder is a separate Cargo project. They were tested with Rust 1.100.1 and
[Trunk](https://github.com/trunk-rs/trunk) 0.22.3.

```sh
rustup target add wasm32-unknown-unknown
cd leptos
trunk serve --release
```

Open <http://127.0.0.1:8080/>, or <http://127.0.0.1:8080/?5000> to start with a longer list.
Trunk uses the size-tuned `small` profile from `Cargo.toml` and runs `wasm-opt`.

`react` is the JavaScript version we compared against: `npm install`, then `npm run dev`.
