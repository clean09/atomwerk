//! Pruefungen des Optik-Tisches (a bis l laut Pruefkriterium).
use kern::optik::*;
use std::f64::consts::PI;

fn el(typ: i32, id: i64, x: f64, y: f64, w: f64, a: f64, b: f64, c: f64, d: f64) -> Element {
    Element { typ, id, x, y, w, a, b, c, d, e: 0.0 }
}
fn laser(id: i64, x: f64, y: f64, w: f64, nm: f64, phi: f64, breite: f64, n: f64) -> Element { el(1, id, x, y, w, nm, phi, breite, n) }
fn tisch(e: Vec<Element>) -> Aufbau { Aufbau { breite: 1100.0, hoehe: 1000.0, elemente: e } }
fn winkel(s: &[f64; 7]) -> f64 { (s[3] - s[1]).atan2(s[2] - s[0]) }
fn grad(r: f64) -> f64 { r * 180.0 / PI }

// (a) Brechzahlen
#[test]
fn a_brechzahlen() {
    let n = brechzahl(0, 589.3);
    println!("n_BK7(589,3) = {n:.5}");
    assert!((n - 1.5168).abs() < 0.0002);
    let n = brechzahl(1, 587.6);
    println!("n_F2(587,6) = {n:.5}");
    assert!((n - 1.6200).abs() < 0.0005);
    let n = brechzahl(3, 589.0);
    println!("n_Wasser(589) = {n:.5}");
    assert!((n - 1.333).abs() < 0.002);
    let n = brechzahl(4, 589.0);
    println!("n_Diamant(589) = {n:.5}");
    assert!((n - 2.417).abs() < 0.005);
    println!("n_SF11(587,6) = {:.5}, n_Quarz(589) = {:.5}", brechzahl(2, 587.6), brechzahl(5, 589.0));
    assert!((brechzahl(2, 587.6) - 1.7847).abs() < 0.0005);
    assert!((brechzahl(5, 589.0) - 1.4585).abs() < 0.0005);
}

// (b) Snellius
#[test]
fn b_snellius() {
    let b = tisch(vec![
        laser(1, 350.0, 400.0, PI / 4.0, 589.0, f64::NAN, 0.0, 1.0),
        el(7, 2, 500.0, 500.0, 0.0, 100.0, 100.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let w = grad(winkel(&e.segmente[1]));
    let soll = grad((((45f64).to_radians().sin()) / brechzahl(0, 589.0)).asin());
    println!("Brechungswinkel {w:.3} Grad (Soll {soll:.3}, Vorgabe 27,79)");
    assert!((w - 27.79).abs() < 0.05);
}

fn aussen(s: &[f64; 7], c: f64, h: f64) -> bool {
    let (mx, my) = ((s[0] + s[2]) / 2.0, (s[1] + s[3]) / 2.0);
    (mx - c).abs() > h + 1e-6 || (my - c).abs() > h + 1e-6
}

// (c) Totalreflexion
#[test]
fn c_grenzwinkel() {
    let grenz = grad((1.0 / brechzahl(0, 589.0)).asin());
    println!("Grenzwinkel BK7: {grenz:.3} Grad");
    assert!((grenz - 41.26).abs() < 0.1);
    let lauf = |th: f64| {
        let b = tisch(vec![
            el(7, 2, 500.0, 500.0, 0.0, 100.0, 100.0, 0.0, 0.0),
            laser(1, 500.0, 500.0, th.to_radians(), 589.0, f64::NAN, 0.0, 1.0),
        ]);
        let e = rechne(&b);
        e.segmente.iter().filter(|s| aussen(s, 500.0, 50.0) && s[5] > 0.3).count()
    };
    let (unter, ueber) = (lauf(grenz - 0.3), lauf(grenz + 0.3));
    println!("durchgehende Segmente unter/ueber dem Grenzwinkel: {unter} / {ueber}");
    assert!(unter > 0);
    assert_eq!(ueber, 0);
}

// (d) Brewster
#[test]
fn d_brewster() {
    let ref_i = |phi: f64| {
        let w = 56.6f64.to_radians();
        let b = tisch(vec![
            laser(1, 350.0, 500.0 - 50.0 * w.tan(), w, 589.0, phi, 0.0, 1.0),
            el(7, 2, 500.0, 500.0, 0.0, 200.0, 200.0, 0.0, 0.0),
        ]);
        let e = rechne(&b);
        // reflektiertes Segment: beginnt am Treffpunkt (400, 500) und laeuft nach links
        e.segmente.iter().filter(|s| (s[0] - 400.0).abs() < 1e-3 && (s[1] - 500.0).abs() < 1e-3 && s[2] < s[0]).map(|s| s[5]).sum::<f64>()
    };
    let p = ref_i(0.0);
    let s = ref_i(PI / 2.0);
    println!("Brewster 56,6 Grad: R(p) = {p:.3e}, R(s) = {s:.4} (Brewsterwinkel {:.3})", grad(brechzahl(0, 589.0).atan()));
    assert!(p < 1e-4);
    assert!(s > 0.1);
}

// (e) Prisma
#[test]
fn e_prisma() {
    // Laser startet links vom Prisma; ein Laser mit passender Richtung trifft die linke Flaeche
    let mut best: (f64, f64) = (f64::MAX, 0.0);
    let mut k = -40.0;
    while k <= 10.0 {
        let w = (k as f64).to_radians();
        // Startpunkt so legen, dass der Strahl die linke Flaeche (Mittelpunkt etwa (475, 478)) trifft
        let r = rechne(&tisch(vec![
            el(6, 2, 500.0, 500.0, -PI / 2.0, 100.0, 0.0, 0.0, 0.0),
            laser(1, 475.0 - 150.0 * w.cos(), 478.0 - 150.0 * w.sin(), w, 589.3, f64::NAN, 0.0, 1.0),
        ]));
        let s: Vec<&[f64; 7]> = r.segmente.iter().filter(|s| s[5] > 0.5).collect();
        if s.len() >= 3 {
            let dev = grad(winkel(s[2]) - w).abs();
            if dev < best.0 { best = (dev, k); }
        }
        k += 0.1;
    }
    println!("Minimale Ablenkung (589,3 nm): {:.3} Grad bei Einfallsrichtung {:.1} Grad (Soll 38,6)", best.0, best.1);
    assert!((best.0 - 38.6).abs() < 0.3);
    // Rot weniger als Blau (bei gleicher Einfallsrichtung)
    let w = best.1.to_radians();
    let dev = |nm: f64| {
        let r = rechne(&tisch(vec![
            el(6, 2, 500.0, 500.0, -PI / 2.0, 100.0, 0.0, 0.0, 0.0),
            laser(1, 475.0 - 150.0 * w.cos(), 478.0 - 150.0 * w.sin(), w, nm, f64::NAN, 0.0, 1.0),
        ]));
        let s: Vec<&[f64; 7]> = r.segmente.iter().filter(|s| s[5] > 0.5).collect();
        grad(winkel(s[2]) - w).abs()
    };
    let (rot, blau) = (dev(650.0), dev(450.0));
    println!("Ablenkung rot (650 nm) {rot:.3} Grad < blau (450 nm) {blau:.3} Grad");
    assert!(rot < blau);
}

// (f) Linse
#[test]
fn f_linse() {
    let b = tisch(vec![
        laser(1, 300.0, 500.0, 0.0, 587.6, f64::NAN, 40.0, 5.0),
        el(5, 2, 500.0, 500.0, PI / 2.0, 100.0, 150.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let nach: Vec<&[f64; 7]> = e.segmente.iter().filter(|s| (s[0] - 500.0).abs() < 1e-3).collect();
    assert_eq!(nach.len(), 5);
    let mut xs = vec![];
    for s in &nach {
        let dy = s[3] - s[1];
        if dy.abs() < 1e-9 { xs.push(s[0] + 150.0); continue; } // achsparalleler Strahl bleibt auf der Achse
        // Schnitt mit y = 500
        let t = (500.0 - s[1]) / dy;
        xs.push(s[0] + t * (s[2] - s[0]));
    }
    println!("Schnittpunkte der 5 Strahlen mit der Achse (x, Linse bei 500): {xs:?}");
    for x in &xs { assert!((x - 650.0).abs() < 1.0); }
}

// (g) Gitter
#[test]
fn g_gitter() {
    let b = tisch(vec![
        laser(1, 300.0, 500.0, 0.0, 650.0, f64::NAN, 0.0, 1.0),
        el(10, 2, 500.0, 500.0, PI / 2.0, 60.0, 600.0, 0.5, 1000.0 / 600.0),
    ]);
    let e = rechne(&b);
    let w: Vec<f64> = e.segmente.iter().filter(|s| (s[0] - 500.0).abs() < 1e-3).map(|s| grad(winkel(s))).collect();
    println!("Beugungsordnungen (Grad): {w:?}");
    let soll = grad((650e-6f64 / (1.0 / 600.0)).asin());
    let ok = w.iter().any(|a| (a - 22.95).abs() < 0.1);
    println!("1. Ordnung: Soll {soll:.3} Grad");
    assert!(ok);
    assert!(w.iter().any(|a| (a + 22.95).abs() < 0.1));
    assert!(w.iter().any(|a| a.abs() < 0.01));
}

// (h) Doppelspalt
#[test]
fn h_doppelspalt() {
    let b = tisch(vec![
        laser(1, 300.0, 500.0, 0.0, 600.0, f64::NAN, 0.0, 1.0),
        el(10, 2, 500.0, 500.0, PI / 2.0, 20.0, 2.0, 2.0, 10.0),
        el(11, 3, 1000.0, 500.0, PI / 2.0, 400.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let sc = &e.schirme[0];
    let prof: Vec<f64> = sc.rgb.iter().map(|c| c[0] + c[1] + c[2]).collect();
    let pos = |k: usize| 300.0 + (k as f64 + 0.5) * 1.0 - 500.0; // mm relativ zur Mitte
    // Lage eines Maximums: Schwerpunkt des Profils in einem Fenster von +-10 mm um den erwarteten Ort
    let spitze = |soll: f64| {
        let (mut sw, mut sp) = (0.0, 0.0);
        for k in 0..BINS { let p = pos(k); if (p - soll).abs() <= 10.0 { sw += prof[k]; sp += prof[k] * p; } }
        sp / sw
    };
    for m in 0..=2 {
        let soll = 500.0 * (((m as f64) * 0.6 / 10.0).asin()).tan();
        let klein = 500.0 * (m as f64) * 0.6 / 10.0;
        let ist = spitze(soll);
        println!("Maximum m={m}: gemessen {ist:.1} mm, exakt {soll:.2} mm, Kleinwinkel {klein:.1} mm");
        assert!((ist - soll).abs() < 2.0);
        if m > 0 {
            let neg = spitze(-soll);
            assert!((neg + soll).abs() < 2.0);
        }
    }
    println!("Schirmsumme {:.4}", sc.summe);
}

// (i) Malus
#[test]
fn i_malus() {
    let b = tisch(vec![
        laser(1, 300.0, 500.0, 0.0, 600.0, f64::NAN, 0.0, 1.0),
        el(9, 2, 400.0, 500.0, PI / 2.0, 50.0, 0.0, 0.0, 0.0),
        el(9, 3, 500.0, 500.0, PI / 2.0, 50.0, 60f64.to_radians(), 0.0, 0.0),
        el(11, 4, 700.0, 500.0, PI / 2.0, 100.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let s = e.schirme[0].summe;
    println!("Malus: {s:.5} (Soll 0,125)");
    assert!((s - 0.125).abs() < 0.00125);
}

// (j) Energie
fn bilanz(e: &Ergebnis) -> f64 { e.schirme.iter().map(|s| s.summe).sum::<f64>() + e.ziele.iter().map(|z| z.summe).sum::<f64>() + e.rand }
#[test]
fn j_energie() {
    // weisse Lampe, Prisma, Linse, Schirm, Spiegel
    let b = tisch(vec![
        el(2, 1, 100.0, 500.0, 0.0, 0.0, 10.0, 9.0, 0.0),
        el(6, 2, 300.0, 500.0, -PI / 2.0, 100.0, 0.0, 0.0, 0.0),
        el(5, 3, 500.0, 500.0, PI / 2.0, 200.0, 150.0, 1.0, 0.0),
        el(11, 4, 1000.0, 500.0, PI / 2.0, 900.0, 0.0, 0.0, 0.0),
        el(3, 5, 800.0, 100.0, 1.0, 100.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    println!("Energiebilanz weiss/Prisma/Linse: {:.5}, Segmente {}, gekappt {}", bilanz(&e), e.segmente.len(), e.gekappt);
    assert!((bilanz(&e) - 1.0).abs() < 0.01);
    // Block mit Totalreflexion, Doppelspalt, Filter
    let b = tisch(vec![
        laser(1, 100.0, 450.0, 0.3, 633.0, 0.4, 20.0, 5.0),
        el(7, 2, 400.0, 500.0, 0.2, 150.0, 80.0, 0.0, 0.0),
        el(8, 3, 700.0, 500.0, PI / 2.0, 300.0, 633.0, 50.0, 0.0),
        el(10, 4, 800.0, 500.0, PI / 2.0, 300.0, 2.0, 3.0, 10.0),
        el(11, 5, 1050.0, 500.0, PI / 2.0, 800.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    println!("Energiebilanz Block/Filter/Spalt: {:.5} (Filter absorbiert, deshalb Verlust erlaubt)", bilanz(&e));
    // ohne Filter
    let b = tisch(vec![
        laser(1, 100.0, 450.0, 0.3, 633.0, 0.4, 20.0, 5.0),
        el(7, 2, 400.0, 500.0, 0.2, 150.0, 80.0, 0.0, 0.0),
        el(10, 4, 800.0, 500.0, PI / 2.0, 300.0, 2.0, 3.0, 10.0),
        el(11, 5, 1050.0, 500.0, PI / 2.0, 800.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    println!("Energiebilanz Block/Spalt: {:.5}", bilanz(&e));
    assert!((bilanz(&e) - 1.0).abs() < 0.01);
}

// (k) Laufzeit
#[test]
fn k_laufzeit() {
    let b = tisch(vec![
        el(2, 1, 100.0, 500.0, 0.0, 0.0, 20.0, 9.0, 0.0),
        el(6, 2, 300.0, 500.0, -PI / 2.0, 100.0, 0.0, 0.0, 0.0),
        el(5, 3, 500.0, 500.0, PI / 2.0, 200.0, 250.0, 0.0, 0.0),
        el(11, 4, 1000.0, 500.0, PI / 2.0, 900.0, 0.0, 0.0, 0.0),
    ]);
    let _ = rechne(&b);
    let n = 200;
    let t0 = std::time::Instant::now();
    let mut seg = 0;
    for _ in 0..n { seg = rechne(&b).segmente.len(); }
    let ms = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
    let t1 = std::time::Instant::now();
    let js = rechne_bytes_json(&bytes(&b));
    let ms_json = t1.elapsed().as_secs_f64() * 1000.0;
    println!("Laufzeit weisse Lampe (9 Strahlen x 31 nm), Prisma, Linse, Schirm: {ms:.3} ms je Rechnung, {seg} Segmente; mit JSON {ms_json:.3} ms ({} Bytes)", js.len());
    assert!(ms < 5.0);
}

fn bytes(a: &Aufbau) -> Vec<u8> {
    let mut v: Vec<f64> = vec![a.breite, a.hoehe, a.elemente.len() as f64];
    for e in &a.elemente { v.extend([e.typ as f64, e.id as f64, e.x, e.y, e.w, e.a, e.b, e.c, e.d, e.e]); }
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

// (l) kaputte Eingabe
#[test]
fn l_robust() {
    // leer
    let leer = rechne_bytes_json(&bytes(&tisch(vec![])));
    assert!(leer.starts_with("{\"segmente\":[]"));
    assert!(rechne_bytes_json(&[]).contains("fehler"));
    assert!(rechne_bytes_json(&[1, 2, 3]).contains("fehler"));
    // NaN und negative Laengen
    let nan = f64::NAN;
    let schlecht = tisch(vec![
        el(1, 1, nan, 5.0, 0.0, 600.0, 0.0, 0.0, 1.0),
        el(3, 2, 100.0, 100.0, nan, 10.0, 0.0, 0.0, 0.0),
        el(3, 3, 100.0, 100.0, 0.0, -10.0, 0.0, 0.0, 0.0),
        el(5, 4, 100.0, 100.0, 0.0, 10.0, nan, nan, nan),
        el(7, 5, 100.0, 100.0, 0.0, -1.0, -1.0, 99.0, 0.0),
        el(10, 6, 100.0, 100.0, 0.0, 10.0, nan, -1.0, 0.0),
        el(2, 7, 100.0, 100.0, 0.0, nan, nan, nan, nan),
        el(1, 8, 100.0, 100.0, 0.0, nan, nan, nan, nan),
        el(99, 9, 1e300, -1e300, 1e300, 1e300, 0.0, 0.0, 0.0),
        el(11, 10, 100.0, 100.0, 0.0, f64::INFINITY, 0.0, 0.0, 0.0),
        el(12, 11, 100.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0),
    ]);
    let js = rechne_bytes_json(&bytes(&schlecht));
    println!("kaputte Elemente: {} Bytes Antwort", js.len());
    assert!(js.contains("\"verworfen\":"));
    // Tischgroesse kaputt, Zahl kaputt
    assert!(rechne_bytes_json(&bytes(&Aufbau { breite: nan, hoehe: 10.0, elemente: vec![] })).contains("fehler"));
    assert!(rechne_bytes_json(&bytes(&Aufbau { breite: -5.0, hoehe: 10.0, elemente: vec![] })).contains("fehler"));
    let mut b = bytes(&tisch(vec![]));
    b[16..24].copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(rechne_bytes_json(&b).contains("fehler"));
    b[16..24].copy_from_slice(&5.0f64.to_le_bytes()); // behauptet 5 Elemente, hat 0
    assert!(rechne_bytes_json(&b).contains("fehler"));
    // 500 Elemente, zufaellig
    let mut s = 12345u64;
    let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 33) as f64) / ((1u64 << 31) as f64) };
    let mut v = vec![];
    for k in 0..500 {
        let typ = 1 + (r() * 13.0) as i32;
        v.push(el(typ, k, r() * 1100.0, r() * 1000.0, r() * 6.3, 20.0 + r() * 100.0, 10.0 + r() * 300.0, (r() * 6.0).floor(), 1.0 + r() * 9.0));
    }
    let t = std::time::Instant::now();
    let js = rechne_bytes_json(&bytes(&tisch(v)));
    println!("500 Elemente: {:.1} ms, {} Bytes Antwort, gekappt={}", t.elapsed().as_secs_f64() * 1000.0, js.len(), js.contains("\"gekappt\":true"));
    assert!(js.starts_with("{\"segmente\""));
}

// ================================================================== Erweiterung: alles, was Licht kann
fn tisch_h(h: f64, e: Vec<Element>) -> Aufbau { Aufbau { breite: 1100.0, hoehe: h, elemente: e } }

// (m) Strahlteiler
#[test]
fn m_strahlteiler() {
    let b = tisch(vec![
        laser(1, 100.0, 500.0, 0.0, 600.0, f64::NAN, 0.0, 1.0),
        el(14, 2, 300.0, 500.0, PI / 4.0, 100.0, 0.5, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let nach: Vec<&[f64; 7]> = e.segmente.iter().filter(|s| (s[0] - 300.0).abs() < 1e-6 && (s[1] - 500.0).abs() < 1e-6).collect();
    println!("Strahlteiler: {} Teilstrahlen, I = {:?}", nach.len(), nach.iter().map(|s| s[5]).collect::<Vec<_>>());
    assert_eq!(nach.len(), 2);
    for s in &nach { assert!((s[5] - 0.5).abs() < 1e-6); }
    // R = 0,2
    let b = tisch(vec![
        laser(1, 100.0, 500.0, 0.0, 600.0, f64::NAN, 0.0, 1.0),
        el(14, 2, 300.0, 500.0, PI / 4.0, 100.0, 0.2, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let mut v: Vec<f64> = e.segmente.iter().filter(|s| (s[0] - 300.0).abs() < 1e-6).map(|s| s[5]).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!((v[0] - 0.2).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
}

fn michelson(d_nm: f64, nm: f64) -> Ergebnis {
    rechne(&tisch(vec![
        laser(1, 100.0, 500.0, 0.0, nm, f64::NAN, 0.0, 1.0),
        el(14, 2, 300.0, 500.0, PI / 4.0, 100.0, 0.5, 0.0, 0.0),
        el(3, 3, 300.0, 800.0, 0.0, 100.0, 0.0, 0.0, 0.0),
        el(3, 4, 600.0, 500.0, PI / 2.0, 100.0, d_nm, 0.0, 0.0),
        el(12, 5, 300.0, 200.0, 0.0, 10.0, 0.0, 0.0, 0.0),
    ]))
}

// (n) Michelson und Mach-Zehnder
#[test]
fn n_interferenz() {
    let nm = 632.8;
    let nn = 128;
    let werte: Vec<f64> = (0..nn).map(|k| michelson(k as f64 * nm / 64.0, nm).ziele[0].summe).collect();
    let (mx, mn) = (werte.iter().cloned().fold(0.0, f64::max), werte.iter().cloned().fold(f64::MAX, f64::min));
    let kontrast = (mx - mn) / (mx + mn);
    // Anpassung A + C cos(4 pi d / l) + S sin(...): 128 Punkte = 4 volle Perioden von l/2
    let (mut a, mut c, mut s) = (0.0, 0.0, 0.0);
    for (k, v) in werte.iter().enumerate() {
        let ph = 4.0 * PI * (k as f64 * nm / 64.0) / nm;
        a += v; c += v * ph.cos(); s += v * ph.sin();
    }
    let (a, c, s) = (a / nn as f64, 2.0 * c / nn as f64, 2.0 * s / nn as f64);
    let mut rest = 0.0f64;
    for (k, v) in werte.iter().enumerate() {
        let ph = 4.0 * PI * (k as f64 * nm / 64.0) / nm;
        rest = rest.max((v - (a + c * ph.cos() + s * ph.sin())).abs());
    }
    // Lage der Minima: Abstand zweier aufeinanderfolgender Minima = l/2
    let mut mins = vec![];
    for k in 1..nn - 1 { if werte[k] < werte[k - 1] && werte[k] <= werte[k + 1] { mins.push(k as f64 * nm / 64.0); } }
    println!("Michelson: max {mx:.4}, min {mn:.4}, Kontrast {kontrast:.4}, Abweichung von cos^2-Form {rest:.2e}, Minima bei {mins:?} nm (Periode Soll {:.1})", nm / 2.0);
    assert!(kontrast > 0.95);
    assert!(rest < 1e-6);
    assert!(mins.len() >= 3 && ((mins[1] - mins[0]) - nm / 2.0).abs() < nm / 64.0 + 1e-9);
    assert!(michelson(0.0, nm).ziele[0].kohaerent);
    // lambda/4 Verschiebung: hell <-> dunkel
    let (h0, h1) = (michelson(0.0, nm).ziele[0].summe, michelson(nm / 4.0, nm).ziele[0].summe);
    println!("Michelson: Verschiebung 0 -> {h0:.4}, lambda/4 -> {h1:.4}");
    assert!((h0 - h1).abs() > 0.95);
    // Mach-Zehnder: zwei Ausgaenge, Summe erhalten
    let mz = |d: f64| rechne(&tisch_h(1200.0, vec![
        laser(1, 100.0, 500.0, 0.0, nm, f64::NAN, 0.0, 1.0),
        el(14, 2, 300.0, 500.0, PI / 4.0, 100.0, 0.5, 0.0, 0.0),
        el(3, 3, 300.0, 800.0, PI / 4.0, 100.0, d, 0.0, 0.0),
        el(3, 4, 600.0, 500.0, PI / 4.0, 100.0, 0.0, 0.0, 0.0),
        el(14, 5, 600.0, 800.0, PI / 4.0, 100.0, 0.5, 0.0, 0.0),
        el(12, 6, 800.0, 800.0, 0.0, 10.0, 0.0, 0.0, 0.0),
        el(12, 7, 600.0, 1000.0, 0.0, 10.0, 0.0, 0.0, 0.0),
    ]));
    let mut maxs = 0.0f64; let mut mins_ = 2.0f64; let mut maxabw = 0.0f64;
    for k in 0..32 {
        let e = mz(k as f64 * nm / 32.0);
        let (z1, z2) = (e.ziele[0].summe, e.ziele[1].summe);
        maxs = maxs.max(z1); mins_ = mins_.min(z1); maxabw = maxabw.max((z1 + z2 - 1.0).abs());
        assert!(e.ziele[0].kohaerent);
    }
    println!("Mach-Zehnder: Ausgang 1 zwischen {mins_:.4} und {maxs:.4}, groesste Abweichung der Summe beider Ausgaenge von 1: {maxabw:.2e}");
    assert!(maxabw < 0.01 && maxs > 0.95 && mins_ < 0.05);
}

// (o) Regenbogen
fn bogen(nm: f64) -> (f64, f64) {
    let n = 2000;
    let b = tisch(vec![
        laser(1, 200.0, 500.0, 0.0, nm, f64::NAN, 99.9, n as f64),
        el(15, 2, 500.0, 500.0, 0.0, 50.0, 0.0, 3.0, 0.0),
    ]);
    let e = rechne(&b);
    assert!(!e.gekappt);
    use std::collections::HashMap;
    let mut karte: HashMap<(u64, u64), (u32, bool)> = HashMap::new();
    let mut hist = [vec![0.0f64; 1800], vec![0.0f64; 1800]];
    for s in &e.segmente {
        let (pc, pin) = karte.get(&(s[0].to_bits(), s[1].to_bits())).copied().unwrap_or((0, false));
        let innen = s[6] > 1.0;
        let cnt = if innen { pc + 1 } else { pc };
        karte.insert((s[2].to_bits(), s[3].to_bits()), (cnt, innen));
        if !innen && pin && (cnt == 2 || cnt == 3) {
            let (dx, dy) = (s[2] - s[0], s[3] - s[1]);
            let eps = (-dx / (dx * dx + dy * dy).sqrt()).acos().to_degrees();
            let bin = ((eps * 10.0) as usize).min(1799);
            hist[(cnt - 2) as usize][bin] += s[5];
        }
    }
    let spitze = |h: &Vec<f64>| { let mut k = 0; for j in 0..h.len() { if h[j] > h[k] { k = j; } } (k as f64 + 0.5) / 10.0 };
    (spitze(&hist[0]), spitze(&hist[1]))
}

#[test]
fn o_regenbogen() {
    let sp = kern::optik::spektrum::spektrum(0).unwrap();
    let (mut m1, mut m2, mut w) = (0.0, 0.0, 0.0);
    for &(nm, g) in &sp { let (a, b) = bogen(nm); m1 += g * a; m2 += g * b; w += g; }
    let (m1, m2) = (m1 / w, m2 / w);
    let (r1, r2) = bogen(650.0);
    let (v1, v2) = bogen(400.0);
    println!("Hauptbogen (Mittel Sonnenspektrum): {m1:.2} Grad (Soll 42,0 +-0,6); rot 650: {r1:.2}, violett 400: {v1:.2} (Soll 42,3 / 40,6)");
    println!("Nebenbogen (Mittel): {m2:.2} Grad (Soll 50..53); rot 650: {r2:.2}, violett 400: {v2:.2} (umgekehrte Folge)");
    assert!((m1 - 42.0).abs() < 0.6);
    assert!(r1 > v1);
    assert!(m2 > 50.0 && m2 < 53.0);
    assert!(r2 < v2);
    // weisse Lampe mit Tropfen-Verfeinerung: viele Teilstrahlen im Bereich des Hauptbogens
    let b = tisch(vec![
        el(2, 1, 200.0, 500.0, 0.0, 0.0, 100.0, 11.0, 0.0),
        el(15, 2, 500.0, 500.0, 0.0, 50.0, 0.0, 3.0, 0.0),
    ]);
    let e = rechne(&b);
    let zahl = e.segmente.iter().filter(|s| { let (dx, dy) = (s[2] - s[0], s[3] - s[1]); s[6] == 1.0 && dx < 0.0 && ((-dx / (dx * dx + dy * dy).sqrt()).acos().to_degrees() - 41.5).abs() < 1.5 }).count();
    println!("weisse Lampe (11 Strahlen) + Tropfen: {} Segmente, {zahl} davon im Bereich des Hauptbogens, gekappt {}", e.segmente.len(), e.gekappt);
    assert!(!e.gekappt && zahl > 100);
}

// (p) Streumedium
#[test]
fn p_streuung() {
    let lauf = |nm: f64, art: f64| {
        rechne(&tisch(vec![
            laser(1, 100.0, 500.0, 0.0, nm, f64::NAN, 0.0, 1.0),
            el(16, 2, 500.0, 500.0, 0.0, 400.0, 200.0, 1.5, art),
            el(12, 3, 900.0, 500.0, 0.0, 5.0, 0.0, 0.0, 0.0),
        ]))
    };
    let (e4, e6) = (lauf(450.0, 0.0), lauf(650.0, 0.0));
    let (t4, t6) = (e4.ziele[0].summe, e6.ziele[0].summe);
    let verh = t4.ln() / t6.ln();
    let soll = (650.0f64 / 450.0).powi(4);
    println!("Rayleigh: Durchlass 450 nm {t4:.4}, 650 nm {t6:.4}; optische Tiefen {:.4} / {:.4} = {verh:.4} (Soll {soll:.4})", -t4.ln(), -t6.ln());
    assert!((verh / soll - 1.0).abs() < 0.02);
    for e in [&e4, &e6] { println!("Bilanz Durchlass + Rand = {:.8}", e.ziele[0].summe + e.rand); assert!((e.ziele[0].summe + e.rand - 1.0).abs() < 0.01); }
    // Streulicht ist bei kurzen Wellen staerker: Anteil am Rand
    assert!(e4.rand > e6.rand);
    let n = lauf(450.0, 1.0); let m = lauf(650.0, 1.0);
    println!("neutral: Durchlass {:.4} / {:.4}", n.ziele[0].summe, m.ziele[0].summe);
    assert!((n.ziele[0].summe / m.ziele[0].summe - 1.0).abs() < 1e-6);
    // Abendrot: weisse Lampe durch dickes Rayleigh-Medium, Ziel bekommt mittlere Wellenlaenge > 550
    let w = rechne(&tisch(vec![
        el(2, 1, 100.0, 500.0, 0.0, 0.0, 0.0, 1.0, 0.0),
        el(16, 2, 500.0, 500.0, 0.0, 400.0, 200.0, 3.0, 0.0),
        el(12, 3, 900.0, 500.0, 0.0, 5.0, 0.0, 0.0, 0.0),
    ]));
    let w0 = rechne(&tisch(vec![
        el(2, 1, 100.0, 500.0, 0.0, 0.0, 0.0, 1.0, 0.0),
        el(12, 3, 900.0, 500.0, 0.0, 5.0, 0.0, 0.0, 0.0),
    ]));
    println!("Abendrot: mittlere Wellenlaenge des Durchlichts {:.1} nm (ohne Medium {:.1} nm)", w.ziele[0].nm, w0.ziele[0].nm);
    assert!(w.ziele[0].nm > w0.ziele[0].nm + 10.0);
}

// (q) Leuchtstoff
#[test]
fn q_leuchtstoff() {
    let b = tisch(vec![
        laser(1, 100.0, 500.0, 0.0, 405.0, f64::NAN, 0.0, 1.0),
        el(17, 2, 500.0, 500.0, PI / 2.0, 100.0, 420.0, 520.0, 0.8),
        el(12, 3, 900.0, 500.0, 0.0, 5.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    let em: f64 = e.segmente.iter().filter(|s| (s[4] - 520.0).abs() < 0.05).map(|s| s[5]).sum();
    let anz = e.segmente.iter().filter(|s| (s[4] - 520.0).abs() < 0.05).count();
    let soll = 0.8 * 405.0 / 520.0;
    println!("Leuchtstoff: Emission 520 nm Summe {em:.5} in {anz} Strahlen (Soll {soll:.5}); Ziel hinter dem Stoff: {:.4}", e.ziele[0].summe);
    assert!((em / soll - 1.0).abs() < 0.01);
    assert!(e.segmente.iter().filter(|s| (s[4] - 520.0).abs() < 0.05).all(|s| s[2] < 500.0 + 1e-6));
    let b = tisch(vec![
        laser(1, 100.0, 500.0, 0.0, 600.0, f64::NAN, 0.0, 1.0),
        el(17, 2, 500.0, 500.0, PI / 2.0, 100.0, 420.0, 520.0, 0.8),
        el(12, 3, 900.0, 500.0, 0.0, 5.0, 0.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    println!("600 nm geht durch: Ziel {:.6}", e.ziele[0].summe);
    assert!((e.ziele[0].summe - 1.0).abs() < 1e-9);
}

// (r) Fotozelle
#[test]
fn r_fotozelle() {
    let zelle = |nm: f64, mat: f64| {
        rechne(&tisch(vec![
            laser(1, 100.0, 500.0, 0.0, nm, f64::NAN, 0.0, 1.0),
            el(18, 2, 500.0, 500.0, PI / 2.0, 100.0, mat, 0.0, 0.0),
        ])).zellen[0].clone()
    };
    let z = zelle(650.0, 0.0);
    println!("Cs 650 nm: Strom {}, E = {:.3} eV", z.strom, 1239.841984 / 650.0);
    assert_eq!(z.strom, 0.0); assert_eq!(z.ekin_max_ev, 0.0); assert!(z.photonen > 0.0);
    let z = zelle(400.0, 0.0);
    println!("Cs 400 nm: Strom {:.4}, ekin_max {:.4} eV (Soll 0,96), grenz_nm {:.1} (Soll 579), Austritt {} eV", z.strom, z.ekin_max_ev, z.grenz_nm, z.austritt_ev);
    assert!((z.ekin_max_ev - 0.96).abs() < 0.02);
    assert!((z.grenz_nm - 579.0).abs() < 1.0);
    assert!((z.strom - 1.0).abs() < 1e-9);
    let z = zelle(400.0, 3.0);
    println!("Zink 400 nm: Strom {}", z.strom);
    assert_eq!(z.strom, 0.0);
    // bei gleicher Leistung mehr Photonen bei groesserem lambda
    let (a, b) = (zelle(500.0, 0.0), zelle(450.0, 0.0));
    assert!(a.strom > b.strom);
    let z = zelle(250.0, 3.0);
    println!("Zink 250 nm: ekin_max {:.3} eV (hc/250 - 4,33 = {:.3})", z.ekin_max_ev, 1239.841984 / 250.0 - 4.33);
    assert!((z.ekin_max_ev - (1239.841984 / 250.0 - 4.33)).abs() < 0.01);
}

// (s) Kalkspat
#[test]
fn s_kalkspat() {
    let dicke = 20.0;
    let bau = |pol_achse: Option<f64>| {
        let mut v = vec![
            laser(1, 300.0, 500.0, 0.0, 589.0, f64::NAN, 0.0, 1.0),
            el(19, 2, 500.0, 500.0, PI / 2.0, 100.0, dicke, -PI / 4.0, 0.0),
        ];
        if let Some(a) = pol_achse { v.push(el(9, 3, 600.0, 500.0, PI / 2.0, 100.0, a, 0.0, 0.0)); }
        tisch(v)
    };
    let e = rechne(&bau(None));
    // austretende Strahlen: Segmente, die an der Austrittsflaeche x = 510 beginnen und in Luft laufen
    let aus: Vec<&[f64; 7]> = e.segmente.iter().filter(|s| (s[0] - 510.0).abs() < 1e-6 && s[6] == 1.0 && s[2] > s[0]).collect();
    println!("Kalkspat: {} austretende Strahlen, I = {:?}, y = {:?}", aus.len(), aus.iter().map(|s| s[5]).collect::<Vec<_>>(), aus.iter().map(|s| s[1]).collect::<Vec<_>>());
    assert_eq!(aus.len(), 2);
    for s in &aus { assert!(s[5] > 0.40 && s[5] < 0.5); assert!((s[3] - s[1]).abs() < 1e-9); }
    let versatz = (aus[0].get(1).unwrap() - aus[1].get(1).unwrap()).abs();
    let wo = (versatz / dicke).atan().to_degrees();
    println!("seitlicher Versatz {versatz:.4} mm = Dicke * tan({wo:.3} Grad) (Soll 6,2 +-0,2)");
    assert!((wo - 6.2).abs() < 0.2);
    // Innen: zwei Segmente mit n = n_o bzw. n_gruppe, Brechzahlen
    let (no, ne) = kern::optik::kristall::calcit(589.0);
    println!("n_o = {no:.4}, n_e = {ne:.4}");
    assert!((no - 1.6584).abs() < 0.001 && (ne - 1.4861).abs() < 0.001);
    // Polarisation: Polfilter 0 laesst nur e durch (der versetzte Strahl), pi/2 nur o
    let y_e = aus.iter().map(|s| s[1]).fold(f64::MAX, f64::min); // e-Strahl weicht nach oben (kleineres y) ab
    let hinter = |a: f64| -> Vec<(f64, f64)> {
        let e = rechne(&bau(Some(a)));
        e.segmente.iter().filter(|s| (s[0] - 600.0).abs() < 1e-6 && s[2] > s[0]).map(|s| (s[1], s[5])).collect()
    };
    let (p0, p90) = (hinter(0.0), hinter(PI / 2.0));
    println!("hinter Polfilter 0: {p0:?}, hinter Polfilter pi/2: {p90:?}");
    assert!(p0.len() == 1 && (p0[0].0 - y_e).abs() < 1e-6 && p0[0].1 > 0.4);
    assert!(p90.len() == 1 && (p90[0].0 - 500.0).abs() < 1e-6 && p90[0].1 > 0.4);
    // polarisiertes Licht (phi = 0): nur e-Strahl
    let b = tisch(vec![laser(1, 300.0, 500.0, 0.0, 589.0, 0.0, 0.0, 1.0), el(19, 2, 500.0, 500.0, PI / 2.0, 100.0, dicke, -PI / 4.0, 0.0)]);
    let e = rechne(&b);
    assert_eq!(e.segmente.iter().filter(|s| (s[0] - 510.0).abs() < 1e-6 && s[6] == 1.0 && s[2] > s[0]).count(), 1);
}

// (t) Abbildung
#[test]
fn t_abbildung() {
    let b = tisch(vec![
        el(20, 1, 200.0, 500.0, 0.0, 20.0, 2.0, 7.0, 0.12),
        el(5, 2, 500.0, 500.0, PI / 2.0, 200.0, 100.0, 0.0, 0.0),
    ]);
    let e = rechne(&b);
    // Spitze bei (200, 520): Strahlen mit der ersten Na-Linie; Fortsetzung hinter der Linse
    let mut aus: Vec<[f64; 4]> = vec![];
    for k in 0..e.segmente.len() - 1 {
        let s = &e.segmente[k];
        if (s[0] - 200.0).abs() < 1e-6 && (s[1] - 520.0).abs() < 1e-6 && (s[4] - 588.995).abs() < 0.01 {
            let t = &e.segmente[k + 1];
            assert!((t[0] - 500.0).abs() < 1e-6);
            aus.push([t[0], t[1], t[2] - t[0], t[3] - t[1]]);
        }
    }
    assert_eq!(aus.len(), 7);
    let (r1, r2) = (aus[0], aus[6]);
    // Schnitt der Geraden: p1 + t d1 = p2 + u d2
    let den = r1[2] * r2[3] - r1[3] * r2[2];
    let t = ((r2[0] - r1[0]) * r2[3] - (r2[1] - r1[1]) * r2[2]) / den;
    let (x, y) = (r1[0] + t * r1[2], r1[1] + t * r1[3]);
    let g = 300.0; let f = 100.0;
    let bsoll = 1.0 / (1.0 / f - 1.0 / g);
    let m = (y - 500.0) / 20.0;
    println!("Bild der Spitze bei x = {x:.2} (b = {:.2} mm, Soll {bsoll:.1}), y = {y:.2}, Massstab {m:.3} (Soll -0,5, umgekehrt)", x - 500.0);
    assert!((x - 500.0 - bsoll).abs() < 2.0);
    assert!(m < 0.0 && (m + 0.5).abs() < 0.02);
    // alle 7 Strahlen laufen durch denselben Bildpunkt
    for r in &aus { let tt = (x - r[0]) / r[2]; assert!((r[1] + tt * r[3] - y).abs() < 0.2); }
}

fn alle_typen() -> Vec<Element> {
    vec![
        el(2, 1, 60.0, 500.0, 0.0, 3.0, 60.0, 5.0, 0.0),
        el(14, 2, 200.0, 500.0, PI / 4.0, 100.0, 0.5, 0.0, 0.0),
        el(3, 3, 200.0, 800.0, 0.0, 100.0, 0.0, 0.0, 0.0),
        el(16, 4, 450.0, 500.0, 0.0, 200.0, 100.0, 1.5, 0.0),
        el(15, 5, 650.0, 500.0, 0.0, 40.0, 0.0, 3.0, 0.0),
        el(17, 6, 900.0, 300.0, PI / 2.0, 100.0, 420.0, 520.0, 0.8),
        el(18, 7, 900.0, 700.0, PI / 2.0, 100.0, 0.0, 0.0, 0.0),
        el(19, 8, 500.0, 200.0, PI / 2.0, 80.0, 20.0, -PI / 4.0, 0.0),
        el(20, 9, 100.0, 150.0, 0.0, 20.0, 2.0, 7.0, 0.12),
        el(5, 10, 400.0, 150.0, PI / 2.0, 100.0, 120.0, 0.0, 0.0),
        el(12, 11, 1000.0, 500.0, 0.0, 10.0, 0.0, 0.0, 0.0),
    ]
}

// (u) Laufzeit mit allen neuen Typen
#[test]
fn u_laufzeit() {
    let b = tisch(alle_typen());
    let e0 = rechne(&b);
    let n = 50;
    let t0 = std::time::Instant::now();
    for _ in 0..n { let _ = rechne(&b); }
    let ms = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
    let t1 = std::time::Instant::now();
    let js = rechne_bytes_json(&bytes(&b));
    let ms_json = t1.elapsed().as_secs_f64() * 1000.0;
    println!("Aufbau mit allen neuen Typen: {ms:.3} ms je Rechnung ({} Segmente, gekappt {}), mit JSON {ms_json:.3} ms ({} Bytes)", e0.segmente.len(), e0.gekappt, js.len());
    assert!(js.contains("\"zellen\":[{") && js.contains("\"kohaerent\":"));
    if !cfg!(debug_assertions) { assert!(ms < 10.0); }
}

// (v) kaputte Werte bei allen neuen Typen
#[test]
fn v_robust_neu() {
    let nan = f64::NAN; let inf = f64::INFINITY;
    let werte = [nan, inf, -inf, -1.0, 0.0, 1e300, -1e300, 1e-300, 7.5];
    let mut s = 987654321u64;
    let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((s >> 33) as f64) / ((1u64 << 31) as f64) };
    let mut v = vec![laser(1, 100.0, 500.0, 0.0, 600.0, nan, 20.0, 5.0)];
    for typ in 14..=20 {
        for k in 0..60 {
            let mut w = [r() * 1000.0, r() * 1000.0, r() * 6.3, 20.0 + r() * 100.0, r() * 3.0, (r() * 6.0).floor(), r() * 10.0];
            // einzelne Felder kaputt machen
            for f in 0..7 { if r() < 0.25 { w[f] = werte[(r() * werte.len() as f64) as usize % werte.len()]; } }
            v.push(el(typ, (typ * 100 + k) as i64, w[0], w[1], w[2], w[3], w[4], w[5], w[6]));
        }
    }
    let js = rechne_bytes_json(&bytes(&tisch(v)));
    println!("kaputte neue Typen: {} Bytes Antwort", js.len());
    assert!(js.starts_with("{\"segmente\"") && js.contains("\"verworfen\":"));
    // gezielt: jeder neue Typ mit lauter NaN
    for typ in 14..=20 {
        let js = rechne_bytes_json(&bytes(&tisch(vec![el(typ, 1, 500.0, 500.0, 0.0, nan, nan, nan, nan), laser(2, 100.0, 500.0, 0.0, 600.0, nan, 0.0, 1.0)])));
        assert!(js.starts_with("{\"segmente\""));
    }
    // viele zufaellige gueltige Elemente aller Typen
    let mut v = vec![];
    for k in 0..400 {
        let typ = 1 + (r() * 20.0) as i32;
        v.push(el(typ, k, r() * 1100.0, r() * 1000.0, r() * 6.3, 20.0 + r() * 100.0, 10.0 + r() * 300.0, (r() * 6.0).floor(), 1.0 + r() * 9.0));
    }
    let js = rechne_bytes_json(&bytes(&tisch(v)));
    assert!(js.starts_with("{\"segmente\""));
}
