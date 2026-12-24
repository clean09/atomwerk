// Bettet alle Dateien aus ../web in das Programm ein (include_bytes).
use std::fs;
use std::path::{Path, PathBuf};

fn sammle(dir: &Path, wurzel: &Path, aus: &mut Vec<(String, PathBuf)>) {
    if let Ok(es) = fs::read_dir(dir) {
        for e in es.flatten() {
            let p = e.path();
            if p.is_dir() { sammle(&p, wurzel, aus); } else {
                let rel = p.strip_prefix(wurzel).unwrap().to_string_lossy().replace('\\', "/");
                aus.push((format!("/{}", rel), p));
            }
        }
    }
}
fn mime(pfad: &str) -> &'static str {
    match pfad.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let web = manifest.parent().unwrap().join("web");
    let mut dateien = Vec::new();
    sammle(&web, &web, &mut dateien);
    dateien.sort();
    let mut code = String::from("pub static DATEIEN: &[(&str, &str, &[u8])] = &[\n");
    for (url, pfad) in &dateien {
        code.push_str(&format!("    ({:?}, {:?}, include_bytes!({:?})),\n", url, mime(url), pfad.to_string_lossy().replace('\\', "/")));
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("eingebettet.rs");
    fs::write(out, code).unwrap();
    println!("cargo:rerun-if-changed={}", web.display());
    for (_, p) in &dateien { println!("cargo:rerun-if-changed={}", p.display()); }
}
