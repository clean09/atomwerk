//! Atomwerk.exe: liefert die eingebettete Weboberflaeche (web/) auf 127.0.0.1 aus, oeffnet den
//! Browser und beendet sich, wenn 15 s kein Ping der Seite (/lebt) kam. Nur std.
//! Aufruf: Atomwerk.exe [--port N] [--kein-browser]
//! Mit --kein-browser wird nur gedient (kein automatisches Beenden).
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod eingebettet {
    include!(concat!(env!("OUT_DIR"), "/eingebettet.rs"));
}

struct Ping { zuletzt: Instant, gesehen: bool }

fn antwort(s: &mut TcpStream, status: &str, typ: &str, body: &[u8], mit_body: bool) {
    let kopf = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", status, typ, body.len());
    let _ = s.write_all(kopf.as_bytes());
    if mit_body { let _ = s.write_all(body); }
    let _ = s.flush();
}

fn bediene(mut s: TcpStream, ping: Arc<Mutex<Ping>>) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let mut puffer = Vec::new();
    let mut tmp = [0u8; 2048];
    loop {
        match s.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => { puffer.extend_from_slice(&tmp[..n]); if puffer.windows(4).any(|w| w == b"\r\n\r\n") || puffer.len() > 16384 { break; } }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&puffer).to_string();
    let zeile = text.lines().next().unwrap_or("");
    let teile: Vec<&str> = zeile.split_whitespace().collect();
    if teile.len() < 2 { return; }
    let (methode, ziel) = (teile[0], teile[1]);
    let mit_body = methode != "HEAD";
    if methode != "GET" && methode != "HEAD" { antwort(&mut s, "405 Method Not Allowed", "text/plain", b"nur GET", true); return; }
    let pfad = ziel.split('?').next().unwrap_or("/");
    if pfad == "/lebt" {
        if let Ok(mut p) = ping.lock() { p.zuletzt = Instant::now(); p.gesehen = true; }
        antwort(&mut s, "200 OK", "text/plain", b"ok", mit_body);
        return;
    }
    let pfad = if pfad == "/" { if eingebettet::DATEIEN.iter().any(|d| d.0 == "/index.html") { "/index.html" } else { "/test.html" } } else { pfad };
    if pfad.contains("..") { antwort(&mut s, "400 Bad Request", "text/plain", b"ungueltig", true); return; }
    match eingebettet::DATEIEN.iter().find(|d| d.0 == pfad) {
        Some(d) => antwort(&mut s, "200 OK", d.1, d.2, mit_body),
        None => antwort(&mut s, "404 Not Found", "text/plain; charset=utf-8", "nicht gefunden".as_bytes(), mit_body),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let kein_browser = args.iter().any(|a| a == "--kein-browser");
    let port: u16 = args.iter().position(|a| a == "--port").and_then(|i| args.get(i + 1)).and_then(|p| p.parse().ok()).unwrap_or(0);
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => { eprintln!("Port {} nicht verfuegbar: {}", port, e); std::process::exit(1); }
    };
    let port = listener.local_addr().unwrap().port();
    let url = format!("http://127.0.0.1:{}/", port);
    println!("Atomwerk laeuft auf {}", url);
    listener.set_nonblocking(true).unwrap();
    let ping = Arc::new(Mutex::new(Ping { zuletzt: Instant::now(), gesehen: false }));
    if !kein_browser {
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", &url]).spawn();
    }
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((s, _)) => { let p = ping.clone(); std::thread::spawn(move || bediene(s, p)); }
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
        if !kein_browser {
            let (zuletzt, gesehen) = { let p = ping.lock().unwrap(); (p.zuletzt, p.gesehen) };
            // Vor dem ersten Ping 45 s Anlaufzeit fuer den Browser, danach 15 s ohne Ping
            let grenze = if gesehen { Duration::from_secs(15) } else { Duration::from_secs(45) };
            let seit = if gesehen { zuletzt.elapsed() } else { start.elapsed() };
            if seit > grenze { println!("Kein Ping mehr: beende."); break; }
        }
    }
}
