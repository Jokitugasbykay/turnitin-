//! Run with cargo run --locked --bin pack. This only writes static files.
use std::{env, fs, io, path::Path, process::Command};
fn copy_dir(dir: &str, output: &Path) -> io::Result<()> {
    let out = output.join(dir);
    fs::create_dir_all(&out)?;
    for file in fs::read_dir(dir)? {
        let file = file?;
        if file.file_type()?.is_file() {
            fs::copy(file.path(), out.join(file.file_name()))?;
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    env::set_current_dir(root)?;
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--locked",
            "--lib",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
            "target",
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other(
            "Wasm build failed. Run rustup target add wasm32-unknown-unknown.",
        ));
    }
    let out = root.join("dist");
    fs::create_dir_all(&out)?;
    for dir in ["assets", "styles"] {
        copy_dir(dir, &out)?
    }
    fs::copy(
        "target/wasm32-unknown-unknown/release/turnitin_free.wasm",
        out.join("turnitin_free.wasm"),
    )?;
    fs::copy("src/dom.js", out.join("dom.js"))?;
    fs::write(
        out.join("index.html"),
        r##"<!doctype html>
<html lang="id"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="robots" content="noindex,nofollow"><meta name="theme-color" content="#0b0d10">
<title>JOKI.IN • Christmas Special 2026</title>
<link rel="icon" href="data:,"><link rel="stylesheet" href="./styles/base.css">
<link rel="stylesheet" href="./styles/home.css"><link rel="stylesheet" href="./styles/dashboard.css">
<link rel="stylesheet" href="./styles/brand.css"></head>
<body><div id="root"><p class="wrap section" role="status">Memuat kampanye JOKI.IN…</p></div>
<dialog class="wide" id="preview" aria-label="Pratinjau bukti"><div class="dialogHead"><h2>Bukti</h2><button aria-label="Tutup" class="icon" data-dismiss>✕</button></div><img class="large" alt="Pratinjau bukti"></dialog>
<div id="notice" aria-live="polite"></div><script type="module" src="./dom.js"></script></body></html>"##,
    )?;
    println!("Static Rust/Wasm frontend ready in dist/");
    Ok(())
}
