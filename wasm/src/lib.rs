//! Duenne C-ABI um den Atomwerk-Kern. Dieselben Funktionen taugen als native DLL (z. B. fuer C#):
//! `cargo build -p atomwerk_wasm --release` (Host-Ziel) liefert atomwerk_wasm.dll mit dem gleichen Satz.
//! Konventionen: Zahlen direkt, Text ueber Ein-/Ausgabepuffer (UTF-8), Rueckgabe = Laenge in Bytes.
use kern::api::*;
use kern::koerper::Art;
use kern::teilchen;

static mut INST: Option<Atomwerk> = None;
static mut AUS: Vec<u8> = Vec::new();
static mut EIN: Vec<u8> = Vec::new();
static mut PANIK: Vec<u8> = Vec::new();

fn aw() -> &'static mut Atomwerk {
    unsafe {
        let p = &mut *std::ptr::addr_of_mut!(INST);
        if p.is_none() {
            // Fehlermeldung eines Absturzes aufheben, damit die Oberflaeche sie anzeigen kann
            std::panic::set_hook(Box::new(|info| unsafe { *std::ptr::addr_of_mut!(PANIK) = info.to_string().into_bytes(); }));
            *p = Some(Atomwerk::neu(1));
        }
        p.as_mut().unwrap()
    }
}
fn ausgabe(s: String) -> u32 {
    unsafe {
        let a = &mut *std::ptr::addr_of_mut!(AUS);
        *a = s.into_bytes();
        a.len() as u32
    }
}
fn eingabe_text(len: u32) -> String {
    unsafe {
        let e = &*std::ptr::addr_of!(EIN);
        String::from_utf8_lossy(&e[..(len as usize).min(e.len())]).to_string()
    }
}
fn art(typ: i32, a: i32, b: i32) -> Art { art_aus(typ, a, b) }
fn seed(hi: u32, lo: u32) -> u64 { ((hi as u64) << 32) | lo as u64 }

// ---- Puffer ----
/// Text des letzten Absturzes (leer, wenn keiner)
#[no_mangle] pub extern "C" fn aw_panik_ptr() -> *const u8 { unsafe { (*std::ptr::addr_of!(PANIK)).as_ptr() } }
#[no_mangle] pub extern "C" fn aw_panik_len() -> u32 { unsafe { (*std::ptr::addr_of!(PANIK)).len() as u32 } }
/// Reserviert den Eingabepuffer (fuer Textargumente) und gibt seine Adresse zurueck
#[no_mangle] pub extern "C" fn aw_eingabe(len: u32) -> *mut u8 {
    unsafe { let e = &mut *std::ptr::addr_of_mut!(EIN); e.resize(len as usize, 0); e.as_mut_ptr() }
}
/// Adresse des Ausgabepuffers (Text der letzten Abfrage)
#[no_mangle] pub extern "C" fn aw_ausgabe_ptr() -> *const u8 { unsafe { (*std::ptr::addr_of!(AUS)).as_ptr() } }

// ---- Lebenszyklus ----
#[no_mangle] pub extern "C" fn aw_neu(hi: u32, lo: u32) { unsafe { *std::ptr::addr_of_mut!(INST) = Some(Atomwerk::neu(seed(hi, lo))); } }
#[no_mangle] pub extern "C" fn aw_startwert(hi: u32, lo: u32) { aw().startwert(seed(hi, lo)); }
#[no_mangle] pub extern "C" fn aw_schritt(n: u32) { aw().schritt(n); }
#[no_mangle] pub extern "C" fn aw_leeren() { aw().leeren(); }

// ---- geteilter Speicher fuer die Zeichnung ----
#[no_mangle] pub extern "C" fn aw_exportiere() -> u32 { aw().exportiere() as u32 }
#[no_mangle] pub extern "C" fn aw_ints_ptr() -> *const i32 { aw().ints.as_ptr() }
#[no_mangle] pub extern "C" fn aw_floats_ptr() -> *const f32 { aw().floats.as_ptr() }
#[no_mangle] pub extern "C" fn aw_ints_je_koerper() -> u32 { INTS_JE_KOERPER as u32 }
#[no_mangle] pub extern "C" fn aw_floats_je_koerper() -> u32 { FLOATS_JE_KOERPER as u32 }

// ---- Befehle ----
#[no_mangle] pub extern "C" fn aw_hinzu(typ: i32, a: i32, b: i32, x: f64, y: f64, px: f64, py: f64, anregung: f64, ne: i32) -> u32 { aw().hinzu(art(typ, a, b), x, y, px, py, anregung, ne) }
#[no_mangle] pub extern "C" fn aw_schiesse(typ: i32, a: i32, b: i32, x: f64, y: f64, winkel: f64, ekin: f64, ne: i32) -> u32 { aw().schiesse(art(typ, a, b), x, y, winkel, ekin, ne) }
#[no_mangle] pub extern "C" fn aw_entferne(id: u32) -> i32 { aw().entferne(id) as i32 }
/// Atom in atomare Anregungsstufe setzen (H-artig: n = 2..6, 0 = Grundzustand; Na: 1 = 3p; Hg: 1 = 6 3P1, 2 = 6 1P1, 3..8 siehe SCHNITTSTELLE.md; He 1..12, Ne 1..14, Ar 1..13, siehe SCHNITTSTELLE.md)
#[no_mangle] pub extern "C" fn aw_atomstufe(id: u32, stufe: i32) -> i32 { aw().atomstufe(id, stufe) as i32 }
#[no_mangle] pub extern "C" fn aw_bewege(id: u32, x: f64, y: f64) -> i32 { aw().bewege(id, x, y) as i32 }
#[no_mangle] pub extern "C" fn aw_temperatur(kev: f64) { aw().temperatur(kev); }
#[no_mangle] pub extern "C" fn aw_magnetfeld(b: f64) { aw().magnetfeld(b); }
/// Roehrenspannung in Volt (Anode rechts positiv); ungleich null schaltet die Elektroden der Gasentladungsroehre ein
#[no_mangle] pub extern "C" fn aw_feld(spannung_volt: f64) { aw().feld(spannung_volt); }
/// Elektroden der Roehre ein (1) oder aus (0)
#[no_mangle] pub extern "C" fn aw_roehre(an: i32) { aw().roehre(an != 0); }
/// Soll-Zahl freier Elektronen im Stromkreis (schaltet die Elektroden ein); fehlende kommen mit 0,5 eV aus der Kathode, ueberzaehlige gehen an der Anode ab. Rueckgabe: neu eingespeiste Elektronen
#[no_mangle] pub extern "C" fn aw_roehre_elektronen(n: u32) -> u32 { aw().roehre_elektronen(n) }
#[no_mangle] pub extern "C" fn aw_zeitfaktoren(dt_fm: f64, zerfall_s_pro_schritt: f64) { aw().zeitfaktoren(dt_fm, zerfall_s_pro_schritt); }
#[no_mangle] pub extern "C" fn aw_kammer(b: f64, h: f64) { aw().kammer(b, h); }
#[no_mangle] pub extern "C" fn aw_verstaerkung(v: f64) { aw().welt.verstaerkung = v.max(0.0); }
#[no_mangle] pub extern "C" fn aw_reflektor(an: i32) { aw().welt.reflektor = an != 0; }
#[no_mangle] pub extern "C" fn aw_wand(an: i32) { aw().welt.wand_fest = an != 0; }
#[no_mangle] pub extern "C" fn aw_w_sichtbar(an: i32) { aw().welt.w_sichtbar = an != 0; }
#[no_mangle] pub extern "C" fn aw_kraefte(an: i32) { aw().welt.kraefte = an != 0; }
/// Prozess (Name im Eingabepuffer, `len` Bytes) an- oder abschalten
#[no_mangle] pub extern "C" fn aw_prozess(len: u32, an: i32) -> i32 { let n = eingabe_text(len); aw().schalte(&n, an != 0) as i32 }
/// Teilchen-Id zum Katalogschluessel im Eingabepuffer (-1 = unbekannt)
#[no_mangle] pub extern "C" fn aw_teilchen_id(len: u32) -> i32 { let k = eingabe_text(len); teilchen::finde(&k).map(|t| t.id as i32).unwrap_or(-1) }

// ---- Abfragen (JSON im Ausgabepuffer, Rueckgabe = Laenge) ----
#[no_mangle] pub extern "C" fn aw_ereignisse() -> u32 { let s = aw().ereignisse_json(); ausgabe(s) }
/// Photonen, die die Kammer seit dem letzten Abruf verlassen haben (JSON-Liste, leert den Puffer)
#[no_mangle] pub extern "C" fn aw_detektor() -> u32 { let s = aw().detektor_json(); ausgabe(s) }
#[no_mangle] pub extern "C" fn aw_bilanz() -> u32 { ausgabe(aw().bilanz_json()) }
#[no_mangle] pub extern "C" fn aw_zustand() -> u32 { ausgabe(aw().zustand_json()) }
#[no_mangle] pub extern "C" fn aw_katalog() -> u32 { let s = aw().katalog_json(); ausgabe(s) }
#[no_mangle] pub extern "C" fn aw_nuklid(z: i32, n: i32) -> u32 { ausgabe(aw().nuklid_json(z, n)) }
#[no_mangle] pub extern "C" fn aw_karte() -> u32 { let s = aw().karte_json(); ausgabe(s) }
#[no_mangle] pub extern "C" fn aw_vorschau(ta: i32, a1: i32, a2: i32, tb: i32, b1: i32, b2: i32, ecm: f64) -> u32 { ausgabe(aw().vorschau_json(art(ta, a1, a2), art(tb, b1, b2), ecm)) }
#[no_mangle] pub extern "C" fn aw_huelle(z: i32, n: i32, ne: i32) -> u32 { ausgabe(aw().huelle_json(z, n, ne)) }
#[no_mangle] pub extern "C" fn aw_orbital(z: i32, n: i32, l: i32, m: i32, anzahl: u32, hi: u32, lo: u32) -> u32 { ausgabe(aw().orbital_json(z, n, l, m, anzahl as usize, seed(hi, lo))) }
#[no_mangle] pub extern "C" fn aw_kettenreaktion() -> u32 { ausgabe(aw().kettenreaktion_json()) }
#[no_mangle] pub extern "C" fn aw_prozesse() -> u32 { ausgabe(aw().prozesse_json()) }
#[no_mangle] pub extern "C" fn aw_szenen() -> u32 { ausgabe(aw().szenen_json()) }
#[no_mangle] pub extern "C" fn aw_szene_laden(len: u32) -> u32 { let id = eingabe_text(len); ausgabe(aw().szene_laden(&id)) }
#[no_mangle] pub extern "C" fn aw_fuehrung(len: u32) -> u32 { let id = eingabe_text(len); ausgabe(aw().fuehrung_json(&id)) }
#[no_mangle] pub extern "C" fn aw_bindungskurve() -> u32 { ausgabe(aw().bindungskurve_json()) }
#[no_mangle] pub extern "C" fn aw_element(z: i32) -> u32 { ausgabe(aw().element_json(z)) }

// ---- Quark-Innenleben ----
#[no_mangle] pub extern "C" fn aw_quark_neu(hadron_id: u32) -> u32 { ausgabe(aw().quark_neu(hadron_id as u16)) }
#[no_mangle] pub extern "C" fn aw_quark_gluon() -> u32 { ausgabe(aw().quark_gluon()) }
#[no_mangle] pub extern "C" fn aw_quark_ziehe(index: u32, dx: f64) -> u32 { ausgabe(aw().quark_ziehe(index as usize, dx)) }
#[no_mangle] pub extern "C" fn aw_quark() -> u32 { ausgabe(aw().quark_json()) }

// ---- Optik-Tisch (unabhaengig von der Teilchen-Welt, braucht aw() nicht) ----
/// Optik-Tisch rechnen. Eingabe: `len_bytes` Bytes im Eingabepuffer (Float64 little endian):
/// [tisch_b, tisch_h, anzahl, anzahl * (typ, id, x, y, w, a, b, c, d, e)]. Ausgabe: JSON (siehe DOKU/SCHNITTSTELLE.md),
/// bei Fehler {"fehler":"..."}.
#[no_mangle] pub extern "C" fn aw_optik(len_bytes: u32) -> u32 {
    let s = unsafe {
        let e = &*std::ptr::addr_of!(EIN);
        kern::optik::rechne_bytes_json(&e[..(len_bytes as usize).min(e.len())])
    };
    ausgabe(s)
}
/// Brechzahl fuer die Anzeige: Glas 0 BK7, 1 F2, 2 SF11, 3 Wasser, 4 Diamant, 5 Quarzglas; 0.0 = unbekannt
#[no_mangle] pub extern "C" fn aw_optik_n(glas: u32, nm: f64) -> f64 { kern::optik::brechzahl(glas.min(1000) as i32, nm) }

// ---- Wellenmodus des Optik-Tisches (FDTD, eigener Zustand, siehe kern/src/wellen.rs) ----
// Mehrere Farben: je Farbe ein Gitter (Kanal). Die Exporte ohne _k beziehen sich auf Kanal 0.
static mut WELLEN: Option<kern::wellen::Farbwellen> = None;
fn fw() -> &'static mut kern::wellen::Farbwellen {
    unsafe {
        let p = &mut *std::ptr::addr_of_mut!(WELLEN);
        if p.is_none() { *p = Some(kern::wellen::Farbwellen::fuer_tisch(1200.0, 700.0, 3.0, kern::wellen::MM_PRO_NM, 14)); }
        p.as_mut().unwrap()
    }
}
fn wl() -> &'static mut kern::wellen::Wellen { fw().kanal(0) }
fn wk(k: u32) -> &'static mut kern::wellen::Wellen { fw().kanal(k as usize) }
/// Neues Wellengitter fuer einen Tisch (mm) mit Zellgroesse zelle_mm und Vergroesserung mm_pro_nm (0,075 = 75 000-fach); PML 14 Zellen. Rueckgabe: Zellen je Kanal
#[no_mangle] pub extern "C" fn aw_wellen_neu(tisch_b: f64, tisch_h: f64, zelle_mm: f64, mm_pro_nm: f64) -> u32 {
    unsafe { *std::ptr::addr_of_mut!(WELLEN) = Some(kern::wellen::Farbwellen::fuer_tisch(tisch_b, tisch_h, zelle_mm, mm_pro_nm, 14)); }
    let w = wl(); (w.nx * w.ny) as u32
}
/// Bauteile malen (alle Farbkanaele). Eingabe wie aw_optik: `len_bytes` Bytes Float64 [tisch_b, tisch_h, anzahl, anzahl * 10 Werte]. Rueckgabe: verworfene Elemente (-1 = Eingabe ungueltig)
#[no_mangle] pub extern "C" fn aw_wellen_aufbau(len_bytes: u32) -> i32 {
    let a = unsafe { let e = &*std::ptr::addr_of!(EIN); kern::optik::aufbau_aus_bytes(&e[..(len_bytes as usize).min(e.len())]) };
    match a { Ok(a) => { let f = fw(); f.aufbau(&a.elemente); f.verworfen as i32 } Err(_) => -1 }
}
/// n Zeitschritte in allen Kanaelen
#[no_mangle] pub extern "C" fn aw_wellen_schritt(n: u32) { fw().schritte_n(n); }
#[no_mangle] pub extern "C" fn aw_wellen_nx() -> u32 { wl().nx as u32 }
#[no_mangle] pub extern "C" fn aw_wellen_ny() -> u32 { wl().ny as u32 }
/// Dicke der PML in Zellen (Tisch-Ursprung liegt bei Zelle (rand, rand))
#[no_mangle] pub extern "C" fn aw_wellen_rand() -> u32 { wl().rand as u32 }
/// Feld Ez (Float32, nx * ny, Zeile fuer Zeile), Kanal 0
#[no_mangle] pub extern "C" fn aw_wellen_ez_ptr() -> *const f32 { wl().ez.as_ptr() }
/// zeitlich gemitteltes Ez^2 (Float32, nx * ny), Kanal 0
#[no_mangle] pub extern "C" fn aw_wellen_int_ptr() -> *const f32 { wl().iq.as_ptr() }
/// Materialart je Zelle (Uint8: 0 leer, 1 Glas, 2 Metall, 3 Schlucker, 4 Schirm, 5 Teiler)
#[no_mangle] pub extern "C" fn aw_wellen_art_ptr() -> *const u8 { wl().art.as_ptr() }
/// Permittivitaet eps = n^2 je Zelle (Float32), Kanal 0
#[no_mangle] pub extern "C" fn aw_wellen_eps_ptr() -> *const f32 { wl().eps.as_ptr() }
/// Schirmprofile neu fuellen (Kanal 0); Rueckgabe Anzahl Schirme. Danach aw_wellen_schirm_ptr: je Schirm [id, BINS Werte <Ez^2>]
#[no_mangle] pub extern "C" fn aw_wellen_schirme() -> u32 { wl().profile_fuellen() as u32 }
#[no_mangle] pub extern "C" fn aw_wellen_schirm_ptr() -> *const f32 { wl().profile.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wellen_bins() -> u32 { kern::wellen::BINS as u32 }
/// Anzahl Farbkanaele (1..3)
#[no_mangle] pub extern "C" fn aw_wellen_kanaele() -> u32 { fw().kanaele.len() as u32 }
/// Wellenlaenge (nm) des Kanals k
#[no_mangle] pub extern "C" fn aw_wellen_nm_k(k: u32) -> f64 { wk(k).nm_ref }
/// Ez und <Ez^2> des Kanals k
#[no_mangle] pub extern "C" fn aw_wellen_ez_ptr_k(k: u32) -> *const f32 { wk(k).ez.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wellen_int_ptr_k(k: u32) -> *const f32 { wk(k).iq.as_ptr() }
/// Schirmprofile des Kanals k neu fuellen (Aufbau wie aw_wellen_schirme)
#[no_mangle] pub extern "C" fn aw_wellen_schirme_k(k: u32) -> u32 { wk(k).profile_fuellen() as u32 }
#[no_mangle] pub extern "C" fn aw_wellen_schirm_ptr_k(k: u32) -> *const f32 { wk(k).profile.as_ptr() }
/// Kurzer Lichtpuls aus allen Quellen (danach dunkel); aw_wellen_dauer schaltet zurueck auf Dauerlicht
#[no_mangle] pub extern "C" fn aw_wellen_puls() { fw().puls(); }
#[no_mangle] pub extern "C" fn aw_wellen_dauer() { fw().dauer(); }
#[no_mangle] pub extern "C" fn aw_wellen_leeren() { fw().felder_leeren(); }
#[no_mangle] pub extern "C" fn aw_wellen_zeit() -> f64 { wl().schritte as f64 }
/// Feldenergie aller Kanaele zusammen
#[no_mangle] pub extern "C" fn aw_wellen_energie() -> f64 { fw().energie() }
/// Wellenlaenge (nm) des Kanals 0 (erste, staerkste Farbe)
#[no_mangle] pub extern "C" fn aw_wellen_nm() -> f64 { wl().nm_ref }
/// Wellenlaenge der ersten Quelle in Zellen (0 = keine Quelle)
#[no_mangle] pub extern "C" fn aw_wellen_lambda() -> f64 { wl().quellen.first().map(|q| q.lambda).unwrap_or(0.0) }
/// Vergroesserungsfaktor des Darstellungstricks
#[no_mangle] pub extern "C" fn aw_wellen_faktor() -> f64 { wl().faktor() }
// -- Hertzscher Dipol (zweite Polarisation TE: Hz, Ex, Ey; nur Kanal 0, nur solange ein Dipol liegt)
/// 1 = TE-Felder vorhanden (sonst sind die Zeiger unten ungueltig)
#[no_mangle] pub extern "C" fn aw_wellen_te() -> u32 { wl().te as u32 }
/// Hz (bei i+1/2, j+1/2), Ex (i+1/2, j), Ey (i, j+1/2), <Hz^2> und Feldlinien-Stromfunktion psi (Float32, nx * ny)
#[no_mangle] pub extern "C" fn aw_wellen_hz_ptr() -> *const f32 { wl().hz.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wellen_ex_ptr() -> *const f32 { wl().ex.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wellen_ey_ptr() -> *const f32 { wl().ey.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wellen_ib_ptr() -> *const f32 { wl().ib.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wellen_psi_ptr() -> *const f32 { wl().psi.as_ptr() }
/// Dipolmoment des ersten Dipols jetzt (normiert -1..1; 0 = kein Dipol) und seine Lage in Zellen
#[no_mangle] pub extern "C" fn aw_wellen_dipol_p() -> f64 { wl().dipole.first().map(|d| d.p).unwrap_or(0.0) }
#[no_mangle] pub extern "C" fn aw_wellen_dipol_i() -> f64 { wl().dipole.first().map(|d| d.i as f64).unwrap_or(-1.0) }
#[no_mangle] pub extern "C" fn aw_wellen_dipol_j() -> f64 { wl().dipole.first().map(|d| d.j as f64).unwrap_or(-1.0) }
/// Abstrahlcharakteristik: n Werte <Hz^2> auf dem Kreis mit Radius r (Zellen), Winkel ab der Dipolachse; Rueckgabe Anzahl, dann aw_wellen_kennlinie_ptr
#[no_mangle] pub extern "C" fn aw_wellen_kennlinie(n: u32, r: f64) -> u32 { wl().dipol_kennlinie(n as usize, r) as u32 }
#[no_mangle] pub extern "C" fn aw_wellen_kennlinie_ptr() -> *const f32 { wl().kennlinie.as_ptr() }
// -- Einzelne Photonen (Born-Regel, Modell) und Welcher-Weg-Detektor
/// n Photonen am Schirm `id` nachweisen; Rueckgabe Anzahl Treffer, dann aw_wellen_photonen_ptr: je Treffer [Ort 0..1, Kanal]
#[no_mangle] pub extern "C" fn aw_wellen_photonen(id: f64, n: u32) -> u32 { fw().photonen(id as i64, n as usize) as u32 }
#[no_mangle] pub extern "C" fn aw_wellen_photonen_ptr() -> *const f32 { fw().treffer.as_ptr() }
/// 1 = Welcher-Weg-Modell aktiv (Kanaele sind dann die einzelnen Spalte)
#[no_mangle] pub extern "C" fn aw_wellen_weg() -> u32 { fw().weg as u32 }

// === Wellenwanne ===
// Wellenwanne (2D-Wasserwellen) und Seilwelle, eigener Zustand, siehe kern/src/wasserwellen.rs. Laengen in m, Zeit in s.
static mut WANNE: Option<kern::wasserwellen::Wanne> = None;
static mut SEIL: Option<kern::wasserwellen::Seil> = None;
fn wn() -> &'static mut kern::wasserwellen::Wanne {
    unsafe { let p = &mut *std::ptr::addr_of_mut!(WANNE); if p.is_none() { *p = Some(kern::wasserwellen::Wanne::neu(0.48, 0.30, 0.0012, 30)); } p.as_mut().unwrap() }
}
fn sl() -> &'static mut kern::wasserwellen::Seil {
    unsafe { let p = &mut *std::ptr::addr_of_mut!(SEIL); if p.is_none() { *p = Some(kern::wasserwellen::Seil::neu(2.0, 8.0, 0.5, 240)); } p.as_mut().unwrap() }
}
/// Neue Wanne breite × hoehe (m), Zelle dx (m), Schluckrand in Zellen; Rueckgabe nx
#[no_mangle] pub extern "C" fn aw_wanne_neu(breite: f64, hoehe: f64, dx: f64, rand: u32) -> u32 { unsafe { *std::ptr::addr_of_mut!(WANNE) = Some(kern::wasserwellen::Wanne::neu(breite, hoehe, dx, rand as usize)); } wn().nx as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_nx() -> u32 { wn().nx as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_ny() -> u32 { wn().ny as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_rand() -> u32 { wn().rand as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_dx() -> f64 { wn().dx }
/// Frequenz (Hz) und Wassertiefe (m); c aus der Dispersionsrelation
#[no_mangle] pub extern "C" fn aw_wanne_parameter(f: f64, tiefe: f64) { wn().parameter(f, tiefe); }
/// Schalter: Bit 0 schluckende Raender, Bit 1 Zaehigkeit, Bit 2 Bugwelle (Quelle drueckt statt zu schwingen)
#[no_mangle] pub extern "C" fn aw_wanne_schalter(bits: u32) { let w = wn(); if w.schluckend != (bits & 1 != 0) { w.raender(bits & 1 != 0); } w.zaeh_an = bits & 2 != 0; w.bugwelle = bits & 4 != 0; }
#[no_mangle] pub extern "C" fn aw_wanne_c() -> f64 { wn().c }
#[no_mangle] pub extern "C" fn aw_wanne_lambda() -> f64 { wn().lambda() }
#[no_mangle] pub extern "C" fn aw_wanne_dt() -> f64 { wn().dt }
#[no_mangle] pub extern "C" fn aw_wanne_courant() -> f64 { wn().courant() }
#[no_mangle] pub extern "C" fn aw_wanne_zeit() -> f64 { wn().t }
#[no_mangle] pub extern "C" fn aw_wanne_gamma() -> f64 { wn().zaeh_gamma() }
#[no_mangle] pub extern "C" fn aw_wanne_energie() -> f64 { wn().energie() }
/// Echte Wasserwelle ohne Gitter: Phasen-/Gruppengeschwindigkeit und Wellenlaenge zu f, h
#[no_mangle] pub extern "C" fn aw_wasser_c(f: f64, h: f64) -> f64 { kern::wasserwellen::c_wasser(f, h) }
#[no_mangle] pub extern "C" fn aw_wasser_cgr(f: f64, h: f64) -> f64 { kern::wasserwellen::cgr_wasser(f, h) }
#[no_mangle] pub extern "C" fn aw_wasser_lambda(f: f64, h: f64) -> f64 { kern::wasserwellen::lambda_wasser(f, h) }
#[no_mangle] pub extern "C" fn aw_wanne_leeren() { wn().felder_leeren(); }
#[no_mangle] pub extern "C" fn aw_wanne_quellen_leeren() { wn().quellen_leeren(); }
#[no_mangle] pub extern "C" fn aw_wanne_waende_leeren() { wn().waende_leeren(); }
/// Punktquelle bei (x, y) m mit Geschwindigkeit (vx, vy) m/s und Phase (rad); Rueckgabe Nummer
#[no_mangle] pub extern "C" fn aw_wanne_quelle(x: f64, y: f64, vx: f64, vy: f64, phase: f64) -> u32 { wn().quelle(x, y, vx, vy, phase) as u32 }
/// Wellenbalken (senkrechte Linie) bei x, Mitte y, Laenge l
#[no_mangle] pub extern "C" fn aw_wanne_balken(x: f64, y: f64, l: f64) -> u32 { wn().balken(x, y, l) as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_quellen() -> u32 { wn().quellen.len() as u32 }
/// aktuelle Position der Quelle i (0 = x, 1 = y), 2 = 1 wenn sie noch schwingt
#[no_mangle] pub extern "C" fn aw_wanne_quelle_wert(i: u32, was: u32) -> f64 { let w = wn(); let Some(q) = w.quellen.get(i as usize) else { return 0.0 }; let (x, y) = q.pos(w.t.min(q.t_aus)); match was { 0 => x, 1 => y, _ => q.an as u32 as f64 } }
#[no_mangle] pub extern "C" fn aw_wanne_tropfen(x: f64, y: f64, hoehe: f64, sigma: f64) { wn().tropfen(x, y, hoehe, sigma); }
/// Hindernis-Rechteck setzen (wert 1) oder entfernen (0)
#[no_mangle] pub extern "C" fn aw_wanne_wand(x0: f64, y0: f64, x1: f64, y1: f64, wert: u32) { wn().wand_rechteck(x0, y0, x1, y1, wert as u8); }
/// Wannenzeit sek weiterrechnen (hoechstens max Schritte); Rueckgabe Zahl der Schritte
#[no_mangle] pub extern "C" fn aw_wanne_laufe(sek: f64, max: u32) -> u32 { wn().laufe(sek, max) }
/// Felder als Zeiger: Hoehe (f64, nx·ny), Amplitudenbild (f32), Waende (u8). Nach jedem Schritt neu holen.
#[no_mangle] pub extern "C" fn aw_wanne_u_ptr() -> *const f64 { wn().u.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wanne_amax_ptr() -> *const f32 { wn().amax.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wanne_wand_ptr() -> *const u8 { wn().wand.as_ptr() }
/// Abklingzeit (s) des Amplitudenbilds; 0 = festhalten
#[no_mangle] pub extern "C" fn aw_wanne_amax_tau(tau: f64) { wn().amax_tau = tau; }
/// gemessene Wellenlaenge (m) laengs eines Strahls ab (x, y) in Richtung (ux, uy), Laenge l; 0 = zu wenige Kaemme
#[no_mangle] pub extern "C" fn aw_wanne_lambda_messen(x: f64, y: f64, ux: f64, uy: f64, l: f64) -> f64 { wn().wellenlaenge_entlang(x, y, ux, uy, l) }
/// Lage der Wellenberge (m ab Startpunkt) der letzten Messung
#[no_mangle] pub extern "C" fn aw_wanne_kaemme(x: f64, y: f64, ux: f64, uy: f64, l: f64) -> u32 { wn().kaemme(x, y, ux, uy, l) as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_mess_ptr() -> *const f64 { wn().mess.as_ptr() }
/// gemessener halber Mach-Winkel (Grad) hinter Quelle i; -1 = keine Messung
#[no_mangle] pub extern "C" fn aw_wanne_mach(i: u32) -> f64 { wn().mach_winkel(i as usize) }
/// Flache Stelle (Brechung): Kreis (x, y, Radius r) bzw. Halbebene (Punkt x0, y0, Normale nx, ny) mit Tiefe h (m); h <= 0 = Grundtiefe
#[no_mangle] pub extern "C" fn aw_wanne_flach_kreis(x: f64, y: f64, r: f64, h: f64) { wn().flach_kreis(x, y, r, h); }
#[no_mangle] pub extern "C" fn aw_wanne_flach_halbebene(x0: f64, y0: f64, nx: f64, ny: f64, h: f64) { wn().flach_halbebene(x0, y0, nx, ny, h); }
#[no_mangle] pub extern "C" fn aw_wanne_flach_leeren() { wn().flach_leeren(); }
/// Tiefenkarte (f32 je Zelle, 0 = Grundtiefe), c (m/s) an einem Ort
#[no_mangle] pub extern "C" fn aw_wanne_tiefe_ptr() -> *const f32 { wn().tiefe_feld.as_ptr() }
#[no_mangle] pub extern "C" fn aw_wanne_c_bei(x: f64, y: f64) -> f64 { wn().c_bei(x, y) }
/// Lock-in-Messung (komplexe Amplitude je Zelle) an/aus
#[no_mangle] pub extern "C" fn aw_wanne_lockin(an: u32) { wn().lockin(an != 0); }
/// Laufrichtung (was = 0: Grad gegen +x) bzw. Wellenlaenge (was = 1: m) der Welle um (x, y), Quadrat ±r
#[no_mangle] pub extern "C" fn aw_wanne_richtung(x: f64, y: f64, r: f64, was: u32) -> f64 { let (w, l) = wn().richtung_bei(x, y, r); if was == 0 { w } else { l } }
/// Fernfeld hinter einem Gitter aus dem Winkelspektrum laengs der Linie bei x: n Winkel −90°..+90°, normiert
#[no_mangle] pub extern "C" fn aw_wanne_fernfeld(x: f64, n: u32) -> u32 { wn().fernfeld(x, n as usize) as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_fern_ptr() -> *const f64 { wn().fern.as_ptr() }
/// Maxima des Fernfelds ueber der Schwelle (Winkel in Grad in aw_wanne_mess_ptr), Halbwertsbreite (Grad) nahe Winkel w
#[no_mangle] pub extern "C" fn aw_wanne_fern_maxima(schwelle: f64) -> u32 { wn().fern_maxima(schwelle) as u32 }
#[no_mangle] pub extern "C" fn aw_wanne_fern_breite(w: f64) -> f64 { wn().fern_breite(w) }

/// Seil: Laenge (m), Spannkraft (N), Massenbelag (kg/m), Abschnitte
#[no_mangle] pub extern "C" fn aw_seil_neu(l: f64, kraft: f64, mu: f64, n: u32) { unsafe { *std::ptr::addr_of_mut!(SEIL) = Some(kern::wasserwellen::Seil::neu(l, kraft, mu, n as usize)); } }
/// Frequenz (Hz), Amplitude (m), loses Ende (1/0), Daempfung gamma (1/s), Spannkraft (N)
#[no_mangle] pub extern "C" fn aw_seil_parameter(f: f64, amp: f64, lose: u32, gamma: f64, kraft: f64) { let s = sl(); s.f = f; s.amp = amp; s.lose = lose != 0; s.gamma = gamma; if (kraft - s.kraft).abs() > 1e-12 { let mu = s.mu; s.spannen(kraft, mu); } }
#[no_mangle] pub extern "C" fn aw_seil_erreger(an: u32) { sl().erreger_an(an != 0); }
#[no_mangle] pub extern "C" fn aw_seil_puls() { sl().puls(); }
#[no_mangle] pub extern "C" fn aw_seil_leeren() { sl().leeren(); }
#[no_mangle] pub extern "C" fn aw_seil_laufe(sek: f64, max: u32) -> u32 { sl().laufe(sek, max) }
#[no_mangle] pub extern "C" fn aw_seil_n() -> u32 { sl().n as u32 }
#[no_mangle] pub extern "C" fn aw_seil_u_ptr() -> *const f64 { sl().u.as_ptr() }
#[no_mangle] pub extern "C" fn aw_seil_amax_ptr() -> *const f64 { sl().amax.as_ptr() }
#[no_mangle] pub extern "C" fn aw_seil_c() -> f64 { sl().c }
#[no_mangle] pub extern "C" fn aw_seil_zeit() -> f64 { sl().t }
#[no_mangle] pub extern "C" fn aw_seil_energie() -> f64 { sl().energie() }
#[no_mangle] pub extern "C" fn aw_seil_eigen(n: u32) -> f64 { sl().eigenfrequenz(n.max(1)) }
/// gemessene Verstaerkung (max Auslenkung / Erregeramplitude) und Rechnung bei Frequenz f
#[no_mangle] pub extern "C" fn aw_seil_verstaerkung() -> f64 { sl().verstaerkung() }
#[no_mangle] pub extern "C" fn aw_seil_theorie(f: f64) -> f64 { sl().verstaerkung_theorie(f) }

// === Radar ===
// Monostatischer Radarquerschnitt (RCS) aus Facetten, siehe kern/src/radar.rs. Laengen in m, Winkel in Grad, RCS in m² bzw. dBsm.
static mut RADAR: Option<kern::radar::Radar> = None;
fn rd() -> &'static mut kern::radar::Radar {
    unsafe { let p = &mut *std::ptr::addr_of_mut!(RADAR); if p.is_none() { *p = Some(kern::radar::Radar::neu()); } p.as_mut().unwrap() }
}
/// Vorlage 0 Platte, 1 Kugel, 2 Zylinder, 3 Dieder, 4 Tripelspiegel, 5 Facetten-Tarnkoerper, 6 Rundkoerper (Ellipsoid), 7 Kegel; Rueckgabe Zahl der Rechenfacetten
#[no_mangle] pub extern "C" fn aw_radar_koerper(vorlage: u32, groesse: f64) -> u32 { rd().koerper(vorlage, groesse) as u32 }
/// Darstellungsnetz: Zahl der Dreiecke, dann aw_radar_facetten_ptr (f32, je 9 Zahlen)
#[no_mangle] pub extern "C" fn aw_radar_facetten() -> u32 { (rd().facetten_f32.len() / 9) as u32 }
#[no_mangle] pub extern "C" fn aw_radar_facetten_ptr() -> *const f32 { rd().facetten_f32.as_ptr() }
/// scharfe Kanten: Zahl, dann aw_radar_kanten_ptr (f32, je 6 Zahlen)
#[no_mangle] pub extern "C" fn aw_radar_kanten() -> u32 { (rd().kanten_f32.len() / 6) as u32 }
#[no_mangle] pub extern "C" fn aw_radar_kanten_ptr() -> *const f32 { rd().kanten_f32.as_ptr() }
/// 0 Metall, 1 Absorber (wert = Reflexionsfaktor dB), 2 Dielektrikum (wert = eps_r)
#[no_mangle] pub extern "C" fn aw_radar_material(typ: u32, wert: f64) { rd().material_setzen(typ, wert); }
#[no_mangle] pub extern "C" fn aw_radar_frequenz(ghz: f64) { rd().frequenz(ghz); }
/// 0 HH, 1 VV
#[no_mangle] pub extern "C" fn aw_radar_pol(p: u32) { rd().polarisation(p); }
#[no_mangle] pub extern "C" fn aw_radar_rcs(az: f64, el: f64) -> f64 { rd().rcs(az, el) }
/// Polardiagramm (dBsm) fuer Azimut 0..360; Rueckgabe Anzahl, dann aw_radar_polar_ptr (f64)
#[no_mangle] pub extern "C" fn aw_radar_polar(el: f64, n: u32) -> u32 { rd().polar(el, n as usize).len() as u32 }
#[no_mangle] pub extern "C" fn aw_radar_polar_ptr() -> *const f64 { rd().polar_db.as_ptr() }
/// rechnet RCS bei (az, el); danach aw_radar_anteil(i): 0 Flaechen (PO), 1 Kanten (PTD), 2 Mehrfach (SBR), 3 gesamt, in m²
#[no_mangle] pub extern "C" fn aw_radar_anteile(az: f64, el: f64) -> f64 { rd().rcs(az, el) }
#[no_mangle] pub extern "C" fn aw_radar_anteil(i: u32) -> f64 { rd().anteile.get(i as usize).copied().unwrap_or(0.0) }
/// Radargleichung: Empfangsleistung in dBm
#[no_mangle] pub extern "C" fn aw_radar_empfang(pt_w: f64, gewinn_db: f64, ghz: f64, r_m: f64, sigma_m2: f64) -> f64 { kern::radar::empfang_dbm(pt_w, gewinn_db, ghz, r_m, sigma_m2) }
/// Mie-Reihe ideal leitende Kugel: sigma/(pi a²) bei ka
#[no_mangle] pub extern "C" fn aw_radar_mie(ka: f64) -> f64 { kern::radar::mie_pec(ka) }
/// Kennzahlen: 0 Wellenlaenge (m), 1 Rechenfacetten, 2 scharfe Kanten (Rechnung), 3 konvex (1/0), 4 Strahlen je Seite (SBR), 5 Netz begrenzt (1/0), 6 Huellradius (m), 7 Vorlage, 8 Groesse (m), 9 Frequenz (GHz)
#[no_mangle] pub extern "C" fn aw_radar_info(i: u32) -> f64 {
    let r = rd();
    match i { 0 => r.lambda(), 1 => r.facetten.len() as f64, 2 => r.kanten.len() as f64, 3 => r.konvex as u32 as f64, 4 => if r.konvex { 0.0 } else { r.strahlen as f64 },
              5 => r.netz_begrenzt as u32 as f64, 6 => r.radius, 7 => r.vorlage as f64, 8 => r.groesse, 9 => r.ghz, _ => 0.0 }
}
/// Strahlen je Seite des SBR-Gitters (8..400, Vorgabe 100)
#[no_mangle] pub extern "C" fn aw_radar_strahlen(n: u32) { rd().strahlen = n.clamp(8, 400) as usize; }

// === Nukleosynthese ===
// r-Prozess / s-Prozess als Reaktionsnetz (kern/src/nukleosynthese.rs) und Radiokarbon (kern/src/radiokarbon.rs).
// Haeufigkeiten je Saatkern, Zeiten in s (Radiokarbon: Jahre), Dichten als log10(n_n / cm^-3).
static mut NOVA: Option<kern::nukleosynthese::Netz> = None;
static mut NOVA_F32: Vec<f32> = Vec::new();
static mut NOVA_F64: Vec<f64> = Vec::new();
fn nv() -> &'static mut kern::nukleosynthese::Netz {
    unsafe { let p = &mut *std::ptr::addr_of_mut!(NOVA); if p.is_none() { *p = Some(kern::nukleosynthese::Netz::neu(26, 30)); } p.as_mut().unwrap() }
}
fn nv_f32(v: Vec<f32>) -> u32 { unsafe { let p = &mut *std::ptr::addr_of_mut!(NOVA_F32); *p = v; p.len() as u32 } }
fn nv_f64(v: Vec<f64>) -> u32 { unsafe { let p = &mut *std::ptr::addr_of_mut!(NOVA_F64); *p = v; p.len() as u32 } }
#[no_mangle] pub extern "C" fn aw_nova_f32_ptr() -> *const f32 { unsafe { (*std::ptr::addr_of!(NOVA_F32)).as_ptr() } }
#[no_mangle] pub extern "C" fn aw_nova_f64_ptr() -> *const f64 { unsafe { (*std::ptr::addr_of!(NOVA_F64)).as_ptr() } }
/// Netz neu mit Saatkern (z, n), Haeufigkeit 1
#[no_mangle] pub extern "C" fn aw_nova_neu(z: i32, n: i32) { let k = nv(); k.saat(z, n, 1.0); k.neutronen_an = true; }
/// Bedingungen: log10 Neutronendichte, T9 (GK), mittlere Verweilzeit im Neutronenbad (s, 0 = kein Ausstroemen), Neutronen an (1/0)
#[no_mangle] pub extern "C" fn aw_nova_setze(lg_nn: f64, t9: f64, tau_strom: f64, an: u32) { let k = nv(); k.lg_nn = lg_nn; k.t9 = t9; k.tau_strom = tau_strom; k.neutronen_an = an != 0; }
/// anzahl Schritte der Laenge dt (s); Rueckgabe Zeit
#[no_mangle] pub extern "C" fn aw_nova_schritt(dt: f64, anzahl: u32) -> f64 { let k = nv(); for _ in 0..anzahl { k.schritt(dt); } k.t }
/// ein Rueckzerfall-Schritt mit dt = faktor·t (mindestens dt_min); Rueckgabe Zeit
#[no_mangle] pub extern "C" fn aw_nova_zerfall_schritt(faktor: f64, dt_min: f64) -> f64 { let k = nv(); let dt = (k.t * faktor).max(dt_min); k.schritt(dt); k.t }
/// Kennzahlen: 0 t, 1 lg n_n, 2 T9, 3 Anteil im Bad, 4 mittleres A, 5 Neutronen netto, 6 Einfaenge, 7 β⁻-Zerfaelle, 8 Spaltungen, 9 α-Zerfaelle,
/// 10 Energie frei (MeV), 11..13 Bilanz Baryonen/Ladung/Energie (ist − soll), 14 ¹⁹⁷Au jetzt, 15 ¹⁹⁷Au nach Rueckzerfall, 16 schwerstes A (Y > 1e-6),
/// 17 Kerne im Netz, 18 Neutronen an, 19 Pt-195 nach Rueckzerfall, 20 ¹³⁰Te nach Rueckzerfall, 21 ⁸⁰Se nach Rueckzerfall
#[no_mangle] pub extern "C" fn aw_nova_info(i: u32) -> f64 {
    let k = nv();
    match i {
        0 => k.t, 1 => k.lg_nn, 2 => k.t9, 3 => k.anteil_im_bad(), 4 => k.mittel_a(), 5 => k.neutronen_netto, 6 => k.einfaenge, 7 => k.elektronen, 8 => k.spaltungen, 9 => k.alphas,
        10 => k.energie_frei, 11 => k.bilanz().0, 12 => k.bilanz().1, 13 => k.bilanz().2, 14 => k.haeufigkeit(79, 118), 15 => k.nach_zerfall(79, 118),
        16 => k.besetzt(1e-6).iter().map(|b| b.0 + b.1).max().unwrap_or(0) as f64, 17 => k.anzahl_kerne() as f64, 18 => k.neutronen_an as u32 as f64,
        19 => k.nach_zerfall(78, 117), 20 => k.nach_zerfall(52, 78), 21 => k.nach_zerfall(34, 46), _ => 0.0,
    }
}
/// besetzte Kerne (Y > min): Zahl der Eintraege, dann aw_nova_f32_ptr mit je [z, n, log10 Y]
#[no_mangle] pub extern "C" fn aw_nova_karte(min: f64) -> u32 { let v = nv().besetzt(min).iter().flat_map(|&(z, n, y)| [z as f32, n as f32, y.log10() as f32]).collect::<Vec<_>>(); nv_f32(v) / 3 }
/// r-Pfad (haeufigster Kern je Element im Bad): Zahl, dann aw_nova_f32_ptr mit je [z, n, Anteil]
#[no_mangle] pub extern "C" fn aw_nova_pfad() -> u32 { let v = nv().pfad().iter().flat_map(|&(z, n, a)| [z as f32, n as f32, a as f32]).collect::<Vec<_>>(); nv_f32(v) / 3 }
/// stabile Kerne im Netz: Zahl, dann aw_nova_f32_ptr mit je [z, n]
#[no_mangle] pub extern "C" fn aw_nova_tal() -> u32 { let v = nv().tal().iter().flat_map(|&(z, n)| [z as f32, n as f32]).collect::<Vec<_>>(); nv_f32(v) / 2 }
/// Netzgrenzen je Element: Zahl, dann aw_nova_f32_ptr mit je [z, n_lo, n_hi]
#[no_mangle] pub extern "C" fn aw_nova_grenzen() -> u32 { let k = nv(); let v = (kern::nukleosynthese::Z_MIN..=kern::nukleosynthese::Z_MAX).flat_map(|z| [z as f32, k.n_lo(z) as f32, k.n_hi(z) as f32]).collect::<Vec<_>>(); nv_f32(v) / 3 }
/// Haeufigkeit je Massenzahl A = 0..300 (nach Rueckzerfall dieselbe, β⁻ erhaelt A): Zahl, dann aw_nova_f64_ptr
#[no_mangle] pub extern "C" fn aw_nova_a() -> u32 { nv_f64(nv().haeufigkeit_a()) }
/// Haeufigkeit je Element Z = 0..94 jetzt: Zahl, dann aw_nova_f64_ptr
#[no_mangle] pub extern "C" fn aw_nova_z() -> u32 { nv_f64(nv().haeufigkeit_z()) }
/// Sonnensystem r-Anteil log10 N_r (Si = 10^6) je Isotop nach Goriely 1999 (NaN ausserhalb 70..209)
#[no_mangle] pub extern "C" fn aw_nova_sonne(a: i32) -> f64 { kern::nukleosynthese::sonne_r(a) }
/// Kern im Netz: 0 S_n (MeV), 1 T½ (s), 2 T½ gemessen, 3 Masse gemessen, 4 <σv> (cm³/s), 5 Haeufigkeit; NaN = nicht im Netz
#[no_mangle] pub extern "C" fn aw_nova_kern(z: i32, n: i32, i: u32) -> f64 {
    let k = nv();
    match k.kern_info(z, n) { None => f64::NAN, Some(x) => match i { 0 => x.0, 1 => x.1, 2 => x.2 as u32 as f64, 3 => x.3 as u32 as f64, 4 => x.4, 5 => k.haeufigkeit(z, n), _ => f64::NAN } }
}
static mut C14_MESS: Option<kern::radiokarbon::Messung> = None;
/// Radiokarbon-Konstanten: 0 T½ (a), 1 ±T½, 2 Q(¹⁴N(n,p)¹⁴C) MeV, 3 Q(β⁻) MeV, 4 A0 (Bq/g C), 5 ¹⁴C-Atome je g, 6 Ausbeute, 7 Nulleffekt (1/s), 8 ¹⁴C/¹²C heute, 9 Libby-T½
#[no_mangle] pub extern "C" fn aw_c14_info(i: u32) -> f64 {
    use kern::radiokarbon as rk;
    match i { 0 => rk::T_HALB_A, 1 => rk::T_HALB_UNSICHER_A, 2 => rk::q_entstehung(), 3 => rk::q_zerfall(), 4 => rk::aktivitaet_heute(), 5 => rk::c14_je_gramm(),
              6 => rk::AUSBEUTE, 7 => rk::NULLEFFEKT_HZ, 8 => rk::VERHAELTNIS_HEUTE, 9 => rk::T_LIBBY_A, _ => f64::NAN }
}
/// Zaehlrohrmessung (wahres Alter a, Kohlenstoff g, Dauer s); Rueckgabe Impulse; Ergebnis mit aw_c14_mess, Klickzeiten mit aw_c14_klicks
#[no_mangle] pub extern "C" fn aw_c14_messen(alter_a: f64, masse_g: f64, dauer_s: f64, s_hi: u32, s_lo: u32) -> f64 {
    let mut rng = kern::typen::Zufall::neu(seed(s_hi, s_lo));
    let m = kern::radiokarbon::messen(alter_a, masse_g, dauer_s, &mut rng);
    let n = m.impulse as f64;
    unsafe { *std::ptr::addr_of_mut!(C14_MESS) = Some(m); }
    n
}
/// 0 Impulse, 1 Nettorate (1/s), 2 ±, 3 Aktivitaet (Bq/g), 4 ±, 5 Alter (a), 6 ± (NaN bei Untergrenze), 7 Untergrenze (1/0), 8 Dauer (s)
#[no_mangle] pub extern "C" fn aw_c14_mess(i: u32) -> f64 {
    let m = unsafe { (*std::ptr::addr_of!(C14_MESS)).as_ref() };
    let Some(m) = m else { return f64::NAN };
    match i { 0 => m.impulse as f64, 1 => m.netto_hz, 2 => m.netto_fehler_hz, 3 => m.a_g, 4 => m.a_g_fehler, 5 => m.alter_a, 6 => m.alter_fehler_a, 7 => m.untergrenze as u32 as f64, 8 => m.dauer_s, _ => f64::NAN }
}
/// Klickzeiten der letzten Messung (s, hoechstens 4000): Zahl, dann aw_nova_f64_ptr
#[no_mangle] pub extern "C" fn aw_c14_klicks() -> u32 { let v = unsafe { (*std::ptr::addr_of!(C14_MESS)).as_ref().map(|m| m.klicks.clone()).unwrap_or_default() }; nv_f64(v) }
/// Altersformel t = T½/ln2 · ln(A0/A)
#[no_mangle] pub extern "C" fn aw_c14_alter(a0: f64, a: f64) -> f64 { kern::radiokarbon::alter_aus(a0, a) }
/// Monte-Carlo-Zerfallszeiten (Jahre, sortiert) fuer n0 Kerne: Zahl, dann aw_nova_f64_ptr
#[no_mangle] pub extern "C" fn aw_c14_zerfall(n0: u32, s_hi: u32, s_lo: u32) -> u32 { let mut rng = kern::typen::Zufall::neu(seed(s_hi, s_lo)); nv_f64(kern::radiokarbon::zerfallszeiten(n0 as usize, &mut rng)) }
/// Probe i: k = 0 Kohlenstoff (g), 1 Alter von, 2 Alter bis (a); k = 3 schreibt den Namen in den Ausgabepuffer (Rueckgabe Laenge)
#[no_mangle] pub extern "C" fn aw_c14_probe(i: u32, k: u32) -> f64 {
    let Some(p) = kern::radiokarbon::PROBEN.get(i as usize) else { return f64::NAN };
    match k { 0 => p.1, 1 => p.2, 2 => p.3, 3 => ausgabe(p.0.to_string()) as f64, _ => f64::NAN }
}

// === Beschleuniger ===
// Teilchenbeschleuniger (kern/src/beschleuniger.rs): Collider e+e-, pp, pp-quer, fester Strahl. Energien in GeV, Laengen in m, σ in nb.
static mut COL: Option<kern::beschleuniger::Beschleuniger> = None;
fn col() -> &'static mut kern::beschleuniger::Beschleuniger {
    unsafe { let p = &mut *std::ptr::addr_of_mut!(COL); if p.is_none() { *p = Some(kern::beschleuniger::Beschleuniger::neu(1)); } p.as_mut().unwrap() }
}
/// Maschine 0 e+e-, 1 pp, 2 pp-quer; energie = √s (Collider) bzw. Strahlenergie (fest = 1); Rueckgabe √s
#[no_mangle] pub extern "C" fn aw_col_einstellen(maschine: u32, energie: f64, fest: u32) -> f64 { col().einstellen(maschine, energie, fest != 0) }
#[no_mangle] pub extern "C" fn aw_col_startwert(hi: u32, lo: u32) { col().startwert(seed(hi, lo)); }
/// Anreicherung seltener Prozesse (Darstellungstrick): jeder offene harte Prozess gleich oft
#[no_mangle] pub extern "C" fn aw_col_anreichern(an: u32) { col().anreichern = an != 0; }
/// n Ereignisse erzeugen (Statistik), das letzte bleibt fuer die Anzeige; Rueckgabe Zahl der erzeugten
#[no_mangle] pub extern "C" fn aw_col_stoss(n: u32) -> u32 { let c = col(); let mut k = 0; for _ in 0..n { if c.stoss() { k += 1; } } c.teile_export(); k }
#[no_mangle] pub extern "C" fn aw_col_leeren() { col().leeren(); }
/// Teilchen des letzten Ereignisses: Anzahl, dann aw_col_teile_ptr (f64, 16 je Teilchen, siehe Beschleuniger::teile_export)
#[no_mangle] pub extern "C" fn aw_col_teile() -> u32 { (col().export.len() / 16) as u32 }
#[no_mangle] pub extern "C" fn aw_col_teile_ptr() -> *const f64 { col().export.as_ptr() }
/// Bahnpunkte (f32, je 3: x, y, z in m): Zahl der Punkte, dann aw_col_punkte_ptr
#[no_mangle] pub extern "C" fn aw_col_punkte() -> u32 { (col().ev.punkte.len() / 3) as u32 }
#[no_mangle] pub extern "C" fn aw_col_punkte_ptr() -> *const f32 { col().ev.punkte.as_ptr() }
/// Kalorimeter: 72 Tuerme ECAL (art 0) bzw. HCAL (art 1), GeV
#[no_mangle] pub extern "C" fn aw_col_kalo_ptr(art: u32) -> *const f64 { let e = &col().ev; if art == 0 { e.ecal.as_ptr() } else { e.hcal.as_ptr() } }
#[no_mangle] pub extern "C" fn aw_col_kalo_n() -> u32 { col().ev.ecal.len() as u32 }
/// Histogramm der invarianten Masse (art 0 μ+μ-, 1 e+e-, 2 γγ, 3 vier Leptonen): 300 Klassen log10(m/GeV) von -1 bis 3,5
#[no_mangle] pub extern "C" fn aw_col_hist_ptr(art: u32) -> *const u32 { col().hist[(art as usize).min(3)].as_ptr() }
#[no_mangle] pub extern "C" fn aw_col_hist_n() -> u32 { kern::beschleuniger::HIST_N as u32 }
/// Kurve ueber √s: art 0 R, 1 σ_had, 2 σ_μμ, 3 σ gesamt, 4 σ(W), 5 σ(Z), 6 σ(tt̄), 7 σ(H), 8 σ_WW, 9 σ_ZH; Rueckgabe Punktzahl
#[no_mangle] pub extern "C" fn aw_col_kurve(art: u32, n: u32, lo: f64, hi: f64) -> u32 { col().kurve(art, n as usize, lo, hi) as u32 }
#[no_mangle] pub extern "C" fn aw_col_kurve_x_ptr() -> *const f64 { col().kurve_x.as_ptr() }
#[no_mangle] pub extern "C" fn aw_col_kurve_y_ptr() -> *const f64 { col().kurve_y.as_ptr() }
/// JSON: 0 letztes Ereignis, 1 Statistik, 2 Kanaele bei √s, 3 Namen der Teilchencodes
#[no_mangle] pub extern "C" fn aw_col_json(art: u32) -> u32 {
    let c = col();
    ausgabe(match art { 0 => c.ereignis_json(), 1 => c.statistik_json(), 2 => c.kanaele_json(), _ => kern::beschleuniger::namen_json() })
}
/// Kennzahlen: 0 √s, 1 eingestellte Energie, 2 Strahlenergie fuer dasselbe √s am festen Ziel, 3 σ gesamt (nb), 4 Luminositaet (nb⁻¹),
/// 5 Ereignisse, 6 Entdeckungen (Bitmaske), 7 B-Feld (T), 8 Maschine, 9 fest, 10 W des letzten Ereignisses, 11 Masse des Strahlteilchens
#[no_mangle] pub extern "C" fn aw_col_info(i: u32) -> f64 {
    use kern::beschleuniger as b;
    let c = col();
    match i { 0 => c.w, 1 => c.energie, 2 => b::energie_fest(c.w, b::masse_strahl(c.maschine)), 3 => c.sigma_tot(), 4 => c.lumi, 5 => c.n as f64,
              6 => c.entdeckt as f64, 7 => b::B_FELD, 8 => c.maschine as f64, 9 => c.fest as u32 as f64, 10 => c.ev.w, 11 => b::masse_strahl(c.maschine), _ => 0.0 }
}
/// √s am festen Ziel fuer Strahlenergie e (GeV) und Maschine
#[no_mangle] pub extern "C" fn aw_col_sqrts_fest(e: f64, maschine: u32) -> f64 { kern::beschleuniger::sqrts_fest(e, kern::beschleuniger::masse_strahl(maschine)) }
