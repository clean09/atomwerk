//! Pruefungen des Wellenmodus (FDTD). Physik-Pruefkriterien (a) bis (g), dazu ein Aufbau-Test mit allen Bauteilen.
//! Gitter: 1 Zelle = 1 mm, Wellenlaenge 16 Zellen (640 nm * 0,025 mm/nm).
use kern::optik::Element;
use kern::wellen::*;

const LAM: f64 = 16.0;
const NM: f64 = 640.0;
const MMNM: f64 = 0.025;
const R: usize = 16;

fn gitter(nx: usize, ny: usize) -> Wellen { Wellen::neu(nx, ny, R, 1.0, MMNM) }
/// vor Schritte laufen lassen, dann n Schritte lang Ez^2 mitteln
fn mittel(w: &mut Wellen, vor: u32, n: u32) -> Vec<f64> {
    w.schritte_n(vor);
    let mut s = vec![0.0; w.ez.len()];
    for _ in 0..n { w.schritt(); for (a, e) in s.iter_mut().zip(w.ez.iter()) { *a += (*e as f64) * (*e as f64); } }
    for a in s.iter_mut() { *a /= n as f64; }
    s
}
fn probe(w: &Wellen, f: &[f64], x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor() as usize, y.floor() as usize); let (fx, fy) = (x - i as f64, y - j as f64);
    let g = |i: usize, j: usize| f[w.idx(i, j)];
    g(i, j) * (1.0 - fx) * (1.0 - fy) + g(i + 1, j) * fx * (1.0 - fy) + g(i, j + 1) * (1.0 - fx) * fy + g(i + 1, j + 1) * fx * fy
}
/// ebene Welle nach rechts: Linienquelle ueber die ganze Hoehe
fn ebene_welle(w: &mut Wellen, x: f64) { let yc = w.ny as f64 / 2.0; w.quelle_strahl(1, [x, yc], 0.0, NM, 1e5); }
fn grad(r: f64) -> f64 { r.to_degrees() }

// (a) Einzelspalt: erstes Minimum bei sin(theta) = lambda / b
#[test]
fn a_einzelspalt() {
    let (nx, ny) = (380, 500);
    let mut w = gitter(nx, ny);
    let (x0, yc) = ((R + 40) as f64, (R + ny / 2) as f64);
    let b = 3.0 * LAM;
    w.metall_band([x0, 0.0], [x0, yc - b / 2.0], 1.0);
    w.metall_band([x0, yc + b / 2.0], [x0, (w.ny - 1) as f64], 1.0);
    ebene_welle(&mut w, x0 - 25.0);
    w.koeffizienten();
    let f = mittel(&mut w, 1100, 128);
    let rr = 300.0;
    let kurve: Vec<(f64, f64)> = (-160..=160).map(|k| { let th = (k as f64 * 0.25).to_radians(); (th, probe(&w, &f, x0 + rr * th.cos(), yc + rr * th.sin())) }).collect();
    let mitte = 160;
    let erstes_min = |dir: i32| -> f64 {
        let mut k = mitte as i32;
        loop { let a = kurve[k as usize].1; let b = kurve[(k + dir) as usize].1; if b > a { return kurve[k as usize].0.abs(); } k += dir; if k + dir < 0 || (k + dir) as usize >= kurve.len() { return f64::NAN; } }
    };
    let (l, r) = (erstes_min(-1), erstes_min(1));
    let s_mess = ((l.sin() + r.sin()) / 2.0).abs();
    let s_soll = LAM / b;
    println!("(a) Einzelspalt b = 3 lambda, R = 300 Zellen: erstes Minimum bei {:.2} / {:.2} Grad, sin = {:.4}, soll {:.4} ({:.2} Grad), Abweichung {:.1} %",
        grad(l), grad(r), s_mess, s_soll, grad(s_soll.asin()), 100.0 * (s_mess / s_soll - 1.0));
    let i0 = kurve[mitte].1; let imin = probe(&w, &f, x0 + rr * l.cos(), yc - rr * l.sin());
    println!("    Intensitaet im Minimum / Mitte = {:.3}", imin / i0);
    assert!((s_mess / s_soll - 1.0).abs() < 0.10);
}

// (b) Doppelspalt: Streifenabstand ~ lambda L / g
#[test]
fn b_doppelspalt() {
    let (nx, ny) = (380, 460);
    let mut w = gitter(nx, ny);
    let (x0, yc) = ((R + 40) as f64, (R + ny / 2) as f64);
    let (b, g) = (LAM, 4.0 * LAM);
    let top = 0.0; let bot = (w.ny - 1) as f64;
    w.metall_band([x0, top], [x0, yc - g / 2.0 - b / 2.0], 1.0);
    w.metall_band([x0, yc - g / 2.0 + b / 2.0], [x0, yc + g / 2.0 - b / 2.0], 1.0);
    w.metall_band([x0, yc + g / 2.0 + b / 2.0], [x0, bot], 1.0);
    ebene_welle(&mut w, x0 - 25.0);
    w.koeffizienten();
    let f = mittel(&mut w, 1100, 128);
    let l = 300.0;
    let prof: Vec<f64> = (0..=400).map(|k| probe(&w, &f, x0 + l, yc - 200.0 + k as f64)).collect();
    // Maxima suchen
    let maxima: Vec<f64> = (2..prof.len() - 2).filter(|&k| prof[k] > prof[k - 1] && prof[k] >= prof[k + 1] && prof[k] > prof[k - 2] && prof[k] >= prof[k + 2]).map(|k| k as f64 - 200.0).collect();
    let naechstes = |soll: f64| maxima.iter().cloned().min_by(|a, b| (a - soll).abs().partial_cmp(&(b - soll).abs()).unwrap()).unwrap();
    let m0 = naechstes(0.0);
    let (mp, mm) = (naechstes(80.0), naechstes(-80.0));
    let abstand = (mp - mm) / 2.0;
    let soll_klein = LAM * l / g;
    let soll_genau = l * (LAM / g).asin().tan();
    println!("(b) Doppelspalt b = lambda, g = 4 lambda, L = 300: Maxima bei {:.0}, {:.0}, {:.0} Zellen; Streifenabstand {:.1}, lambda L/g = {:.1} (Abw. {:.1} %), genau L tan(asin(lambda/g)) = {:.1} (Abw. {:.1} %)",
        mm, m0, mp, abstand, soll_klein, 100.0 * (abstand / soll_klein - 1.0), soll_genau, 100.0 * (abstand / soll_genau - 1.0));
    assert!(m0.abs() < 4.0);
    assert!((abstand / soll_klein - 1.0).abs() < 0.10);
}

// (c) Halbebene: an der Schattengrenze 1/4 der freien Intensitaet, Licht im Schatten, Streifen auf der hellen Seite
#[test]
fn c_kante() {
    let (nx, ny) = (380, 420);
    let l = 300.0;
    let lauf = |kante: bool| -> (Wellen, Vec<f64>) {
        let mut w = gitter(nx, ny);
        let (x0, yc) = ((R + 40) as f64, (R + ny / 2) as f64);
        if kante { let bot = (w.ny - 1) as f64; w.metall_band([x0, yc], [x0, bot], 1.0); }
        ebene_welle(&mut w, x0 - 25.0);
        w.koeffizienten();
        let f = mittel(&mut w, 1000, 128);
        (w, f)
    };
    let (w0, f0) = lauf(false);
    let (w, f) = lauf(true);
    let (x0, yc) = ((R + 40) as f64, (R + ny / 2) as f64);
    let frei = probe(&w0, &f0, x0 + l, yc);
    let i = |dy: f64| probe(&w, &f, x0 + l, yc + dy) / frei;
    let grenze = i(0.0);
    let fz = (LAM * l / 2.0).sqrt(); // Fresnel-Laenge
    let schatten = i(1.2 * fz);
    // helle Seite (dy < 0): erstes Maximum und folgendes Minimum
    let prof: Vec<f64> = (0..200).map(|k| i(-(k as f64))).collect();
    let kmax = (1..199).find(|&k| prof[k] >= prof[k - 1] && prof[k] > prof[k + 1]).unwrap();
    let kmin = (kmax + 1..199).find(|&k| prof[k] <= prof[k - 1] && prof[k] < prof[k + 1]).unwrap();
    println!("(c) Kante, L = 300 Zellen, Fresnel-Laenge sqrt(lambda L/2) = {:.1}: I(Schattengrenze)/I_frei = {:.3} (Theorie 0,25); im Schatten (1,2 F tief) {:.4} (Theorie ~0,03);",
        fz, grenze, schatten);
    println!("    helle Seite: 1. Maximum {:.3} bei {} Zellen (Theorie 1,37 bei {:.0}), 1. Minimum {:.3} bei {} (Theorie 0,78 bei {:.0})",
        prof[kmax], kmax, 1.217 * fz, prof[kmin], kmin, 1.872 * fz);
    assert!(grenze > 0.18 && grenze < 0.32);
    assert!(schatten > 0.003);
    assert!(prof[kmax] > 1.2 && prof[kmin] < 0.9);
}

/// Gauss-Strahl auf eine Grenzflaeche bei x = xg (Glas links oder rechts); Rueckgabe gemittelte Intensitaet
fn grenzflaeche(nx: usize, ny: usize, n_links: f64, n_rechts: f64, xg: f64, treff_y: f64, winkel: f64, w0: f64, abstand: f64) -> (Wellen, Vec<f64>) {
    let mut w = gitter(nx, ny);
    let (x1, y1) = (w.nx as f64 + 5.0, w.ny as f64 + 5.0);
    if n_links > 1.0 { w.glas_polygon(&[[-5.0, -5.0], [xg, -5.0], [xg, y1], [-5.0, y1]], n_links); }
    if n_rechts > 1.0 { w.glas_polygon(&[[xg, -5.0], [x1, -5.0], [x1, y1], [xg, y1]], n_rechts); }
    let q = [xg - abstand * winkel.cos(), treff_y - abstand * winkel.sin()];
    w.quelle_strahl(1, q, winkel, NM, w0);
    w.koeffizienten();
    let f = mittel(&mut w, 1300, 128);
    (w, f)
}
fn schwerpunkt(w: &Wellen, f: &[f64], x: f64) -> f64 {
    let (mut s, mut sy) = (0.0, 0.0);
    for j in R..w.ny - R { let v = probe(w, f, x, j as f64); s += v; sy += v * j as f64; }
    sy / s
}

// (d) Snellius an einem Block n = 1,5
#[test]
fn d_snellius() {
    let (nx, ny) = (400, 520);
    let xg = (R + 170) as f64; let yc = (R + 330) as f64;
    let th = 30f64.to_radians();
    let (w, f) = grenzflaeche(nx, ny, 1.0, 1.5, xg, yc, -th, 3.0 * LAM, 140.0);
    let (a, b) = (xg + 50.0, xg + 170.0);
    let (ya, yb) = (schwerpunkt(&w, &f, a), schwerpunkt(&w, &f, b));
    let mess = ((ya - yb) / (b - a)).atan();
    let soll = (th.sin() / 1.5).asin();
    println!("(d) Snellius n = 1,5, Einfall 30 Grad: Brechungswinkel gemessen {:.2} Grad, soll asin(sin 30/1,5) = {:.2} Grad, Abweichung {:.2} Grad", grad(mess), grad(soll), grad(mess - soll));
    assert!((mess - soll).abs() < 3f64.to_radians());
}

// (e) Totalreflexion von n = 1,5 nach 1 oberhalb von 41,8 Grad
#[test]
fn e_totalreflexion() {
    let (nx, ny) = (340, 640);
    let xg = (R + 250) as f64; let yc = (R + 420) as f64;
    let fluss = |grad_e: f64| -> f64 {
        let th = grad_e.to_radians();
        let (w, f) = grenzflaeche(nx, ny, 1.5, 1.0, xg, yc, -th, 5.0 * LAM, 200.0);
        // Intensitaet im Vakuum, 3 Wellenlaengen hinter der Grenzflaeche, ueber die ganze Hoehe
        (R..w.ny - R).map(|j| probe(&w, &f, xg + 3.0 * LAM, j as f64)).sum::<f64>()
    };
    let grenz = (1.0f64 / 1.5).asin().to_degrees();
    let werte: Vec<(f64, f64)> = [30.0, 36.0, 40.0, 44.0, 48.0].iter().map(|&g| (g, fluss(g))).collect();
    let bezug = werte[0].1;
    print!("(e) Totalreflexion n = 1,5 -> 1, Grenzwinkel {:.1} Grad; Licht hinter der Flaeche relativ zu 30 Grad:", grenz);
    for (g, v) in &werte { print!("  {:.0} Grad: {:.4}", g, v / bezug); }
    println!();
    assert!(werte[1].1 / bezug > 0.5, "unter dem Grenzwinkel muss Licht durchkommen");
    assert!(werte[4].1 / bezug < 0.01, "ueber dem Grenzwinkel (48 Grad) bleibt das Licht drin");
    assert!(werte[3].1 / bezug < 0.05, "ueber dem Grenzwinkel (44 Grad) bleibt das Licht fast ganz drin");
}

// (f) Energie: geschlossener Metallkasten ohne Schlucker, mit Glas und Metall darin, bleibt stabil
#[test]
fn f_energie() {
    let mut w = Wellen::neu(220, 200, 0, 1.0, MMNM);
    w.glas_polygon(&[[120.0, 40.0], [190.0, 40.0], [190.0, 160.0], [120.0, 160.0]], 1.5);
    w.glas_kreis([60.0, 150.0], 25.0, 2.42);
    w.metall_band([40.0, 30.0], [90.0, 80.0], 1.0);
    w.quelle_punkt(1, [80.0, 100.0], NM);
    w.puls = Some(0);
    w.koeffizienten();
    w.schritte_n(500);
    let e0 = w.energie();
    let mut emin = e0; let mut emax = e0;
    for _ in 0..40 { w.schritte_n(250); let e = w.energie(); emin = emin.min(e); emax = emax.max(e); }
    println!("(f) Energie nach dem Puls: Start {:.4e}, ueber 10 000 Schritte min {:.4} / max {:.4} des Startwerts, Ez endlich: {}",
        e0, emin / e0, emax / e0, w.ez.iter().all(|v| v.is_finite()));
    assert!(e0 > 0.0);
    assert!(emin / e0 > 0.97 && emax / e0 < 1.03);
}

// (g) Randreflexion der PML
#[test]
fn g_pml() {
    // klein: Quelle 60 Zellen vom Rand, Proben 10 Zellen vor der PML; gross: gleiche Lage, Rand weit weg
    let messe = |n: usize, q: [f64; 2], proben: &[[f64; 2]], rand: usize| -> Vec<Vec<f32>> {
        let mut w = Wellen::neu(n + 2 * (R - rand), n + 2 * (R - rand), rand, 1.0, MMNM);
        w.quelle_punkt(1, q, NM);
        w.puls = Some(0);
        w.koeffizienten();
        let mut reihen = vec![Vec::new(); proben.len()];
        for _ in 0..700 { w.schritt(); for (r, p) in reihen.iter_mut().zip(proben) { r.push(w.ez[w.idx(p[0] as usize, p[1] as usize)]); } }
        reihen
    };
    let r = R as f64;
    let rel = [[50.0, 0.0], [50.0, 50.0], [0.0, -50.0]]; // senkrecht, 45 Grad (Ecke), senkrecht oben
    let qk = [r + 60.0, r + 60.0];
    let pk: Vec<[f64; 2]> = rel.iter().map(|d| [qk[0] + d[0], qk[1] + d[1]]).collect();
    let qg = [r + 300.0, r + 300.0];
    let pg: Vec<[f64; 2]> = rel.iter().map(|d| [qg[0] + d[0], qg[1] + d[1]]).collect();
    let klein = messe(120, qk, &pk, R);
    let gross = messe(600, qg, &pg, R);
    // Gegenprobe: ohne PML (Metallrand an derselben Stelle) muss die Reflexion gross sein
    let ohne = messe(120, qk, &pk, 0);
    let maxb = gross[0].iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
    let d0 = ohne[0].iter().zip(&gross[0]).fold(0f32, |m, (x, y)| m.max((x - y).abs())) as f64;
    println!("(g) Gegenprobe ohne PML (Metallrand): Reflexion {:.1} % (max Ez am Messpunkt {:.3e})", 100.0 * d0 / maxb, maxb);
    assert!(d0 / maxb > 0.3);
    let mut schlimmst: f64 = 0.0;
    for (k, (a, b)) in klein.iter().zip(gross.iter()).enumerate() {
        let maxb = b.iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
        let diff = a.iter().zip(b).fold(0f32, |m, (x, y)| m.max((x - y).abs())) as f64;
        println!("(g) PML 16 Zellen, Probe {}: Restreflexion (Amplitude) {:.4} %", ["senkrecht", "Ecke 45 Grad", "senkrecht oben"][k], 100.0 * diff / maxb);
        schlimmst = schlimmst.max(diff / maxb);
    }
    assert!(schlimmst < 0.02);
}

// Aufbau aus den Optik-Datensaetzen: alle Bauteile lassen sich malen, Feld entsteht, Schirme messen
#[test]
fn h_aufbau_alle_bauteile() {
    let e = |typ: i32, id: i64, x: f64, y: f64, wg: f64, a: f64, b: f64, c: f64, d: f64| Element { typ, id, x, y, w: wg.to_radians(), a, b, c, d, e: 0.0 };
    let el = vec![
        e(1, 1, 100.0, 350.0, 0.0, 632.8, f64::NAN, 300.0, 1.0),
        e(10, 2, 400.0, 350.0, 90.0, 640.0, 2.0, 0.6, 2.4),
        e(11, 3, 1000.0, 350.0, 90.0, 640.0, 0.0, 0.0, 0.0),
        e(3, 4, 600.0, 100.0, 45.0, 120.0, 0.0, 0.0, 0.0), e(4, 5, 700.0, 600.0, 0.0, 140.0, 200.0, 0.0, 0.0),
        e(5, 6, 800.0, 200.0, 90.0, 120.0, 200.0, 0.0, 0.0), e(6, 7, 900.0, 550.0, -90.0, 120.0, 0.0, 1.0, 0.0),
        e(7, 8, 250.0, 600.0, 0.0, 200.0, 80.0, 0.0, 0.0), e(8, 9, 1100.0, 150.0, 90.0, 100.0, 530.0, 40.0, 0.0),
        e(9, 10, 1150.0, 150.0, 90.0, 100.0, 0.5, 0.0, 0.0), e(13, 11, 500.0, 650.0, 0.0, 120.0, 0.0, 0.0, 0.0),
        e(14, 12, 300.0, 150.0, -45.0, 100.0, 0.5, 0.0, 0.0), e(15, 13, 600.0, 450.0, 0.0, 50.0, 0.0, 3.0, 0.0),
        e(16, 14, 1050.0, 600.0, 0.0, 200.0, 100.0, 3.0, 0.0), e(17, 15, 150.0, 100.0, 90.0, 100.0, 430.0, 520.0, 0.8),
        e(18, 16, 200.0, 200.0, 90.0, 80.0, 0.0, 0.0, 0.0), e(19, 17, 950.0, 100.0, 90.0, 100.0, 80.0, 0.7, 0.0),
        e(12, 18, 1150.0, 650.0, 0.0, 18.0, 0.0, 0.0, 0.0), e(2, 19, 50.0, 600.0, 0.0, 1.0, 40.0, 5.0, 0.0),
        e(20, 20, 50.0, 100.0, 0.0, -50.0, 0.0, 7.0, 0.12),
    ];
    let mut w = Wellen::fuer_tisch(1200.0, 700.0, 3.0, MM_PRO_NM, 14);
    w.aufbau(&el);
    println!("Aufbau: {} x {} Zellen, {} Quellen, {} Schirme, verworfen {}, Faktor {:.0}, lambda(632,8 nm) = {:.2} Zellen",
        w.nx, w.ny, w.quellen.len(), w.schirme.len(), w.verworfen, w.faktor(), w.lambda_zellen(632.8));
    assert_eq!(w.verworfen, 0);
    assert_eq!(w.quellen.len(), 3);
    let t0 = std::time::Instant::now();
    w.schritte_n(900);
    let ms = t0.elapsed().as_secs_f64() * 1000.0 / 900.0;
    // Bauteil verschieben: Feld laeuft weiter
    let mut el2 = el.clone(); el2[3].x += 30.0; w.aufbau(&el2);
    w.schritte_n(100);
    assert!(w.ez.iter().all(|v| v.is_finite()));
    let maxe = w.ez.iter().fold(0f32, |m, v| m.max(v.abs()));
    let n = w.profile_fuellen();
    let pmax = w.profile[1..1 + BINS].iter().fold(0f32, |m, v| m.max(*v));
    println!("  {:.3} ms je Schritt (nativ), max |Ez| = {:.3}, Schirmprofil max {:.4}", ms, maxe, pmax);
    assert!(maxe > 0.01 && n == 1 && pmax > 0.0);
    // Strahlteiler-Modell: Brechzahl fuer R = 0,5 bei 16 Zellen
    println!("  Teilerschicht R = 0,5: n = {:.3}", teiler_n(0.5, 16.0).unwrap());
}

// (i) Zwei Farben am Doppelspalt: je Farbe ein Gitter; die Streifenabstaende verhalten sich wie die Wellenlaengen
#[test]
fn i_zwei_farben_doppelspalt() {
    let el = |typ: i32, id: i64, x: f64, y: f64, wg: f64, a: f64, b: f64, c: f64, d: f64| Element { typ, id, x, y, w: wg.to_radians(), a, b, c, d, e: 0.0 };
    let (nx, ny) = (380usize, 460usize);
    let mut f = Farbwellen::neu(nx, ny, R, 1.0, MMNM);
    let yc = (ny / 2) as f64; // Tisch-mm (1 Zelle = 1 mm)
    let um = MMNM * 1000.0; // Zellen je Mikrometer
    let (b, g) = (LAM, 4.0 * LAM);
    let elemente = vec![
        el(1, 1, 15.0, yc, 0.0, 640.0, f64::NAN, 2000.0, 0.0),
        el(1, 2, 15.0, yc, 0.0, 480.0, f64::NAN, 2000.0, 0.0),
        el(10, 3, 40.0, yc, 90.0, (ny + 2 * R + 20) as f64, 2.0, b / um, g / um), // Blende ueber die ganze Hoehe (auch in die PML)
    ];
    f.aufbau(&elemente);
    assert_eq!(f.verworfen, 0);
    assert_eq!(f.kanaele.len(), 2);
    let nms: Vec<f64> = f.kanaele.iter().map(|w| w.nm_ref).collect();
    assert!((nms[0] - 640.0).abs() < 1e-9 && (nms[1] - 480.0).abs() < 1e-9, "Kanaele {:?}", nms);
    assert!(f.kanaele.iter().all(|w| w.quellen.len() == 1));
    f.schritte_n(1100);
    let n = 192; // ganzzahlig viele Perioden beider Farben (32 und 24 Schritte)
    let mut s: Vec<Vec<f64>> = vec![vec![0.0; f.kanaele[0].ez.len()]; 2];
    for _ in 0..n { f.schritte_n(1); for k in 0..2 { for (a, e) in s[k].iter_mut().zip(f.kanaele[k].ez.iter()) { *a += (*e as f64).powi(2); } } }
    let (x0, ycz) = ((R + 40) as f64, (R + ny / 2) as f64);
    let l = 300.0;
    let mut abst = [0.0; 2];
    for k in 0..2 {
        let w = &f.kanaele[k];
        let prof: Vec<f64> = (0..=400).map(|j| probe(w, &s[k], x0 + l, ycz - 200.0 + j as f64)).collect();
        let maxima: Vec<f64> = (2..prof.len() - 2).filter(|&j| prof[j] > prof[j - 1] && prof[j] >= prof[j + 1] && prof[j] > prof[j - 2] && prof[j] >= prof[j + 2]).map(|j| j as f64 - 200.0).collect();
        let lam = nms[k] * MMNM;
        let soll = l * (lam / g).asin().tan();
        let naechstes = |z: f64| maxima.iter().cloned().min_by(|a, b| (a - z).abs().partial_cmp(&(b - z).abs()).unwrap()).unwrap();
        let (m0, mp, mm) = (naechstes(0.0), naechstes(soll), naechstes(-soll));
        assert!(m0.abs() < 4.0, "Hauptmaximum Kanal {} bei {}, Maxima {:?}", k, m0, maxima);
        abst[k] = (mp - mm) / 2.0;
        println!("(i) Kanal {} ({} nm, lambda {:.1} Zellen): Maxima {:.0}, {:.0}, {:.0}; Abstand {:.1}, genau L tan(asin(lambda/g)) = {:.1}", k, nms[k], lam, mm, m0, mp, abst[k], soll);
    }
    let v = abst[0] / abst[1];
    let soll_v = 640.0 / 480.0;
    println!("(i) Verhaeltnis der Streifenabstaende {:.3}, Verhaeltnis der Wellenlaengen {:.3} (Abw. {:.1} %)", v, soll_v, 100.0 * (v / soll_v - 1.0));
    assert!((v / soll_v - 1.0).abs() < 0.05);
}

// (j) Farbanteile und Kanalwahl: weisses Licht -> drei Stuetzwellenlaengen; ein Laser -> ein Kanal wie bisher
#[test]
fn j_kanalwahl() {
    let el = |typ: i32, id: i64, a: f64| Element { typ, id, x: 100.0, y: 100.0, w: 0.0, a, b: 40.0, c: 0.0, d: 0.0, e: 0.0 };
    let weiss = quell_anteile(&el(2, 1, 0.0)).unwrap();
    let nm: Vec<f64> = weiss.iter().map(|p| p.0).collect();
    assert_eq!(nm, WEISS_NM.to_vec());
    // Sonne 5800 K: die drei Baender sind etwa gleich stark (innerhalb Faktor 1,5)
    assert!(weiss.iter().all(|p| p.1 > 0.66), "{:?}", weiss);
    // Gluehlampe 2800 K: Rot staerker als Blau
    let gl = quell_anteile(&el(2, 1, 6.0)).unwrap();
    assert!(gl[2].1 > 2.0 * gl[0].1, "{:?}", gl);
    // Natrium: D1 und D2 liegen 0,6 nm auseinander -> ein Kanal
    let na = quell_anteile(&el(2, 1, 2.0)).unwrap();
    assert_eq!(na.len(), 1); assert!((na[0].0 - 589.19).abs() < 0.1, "{:?}", na);
    // Weiss + gruener Laser 532 nm: drei Kanaele (der Laser faellt nicht in 550, Abstand 18 nm > 12 nm, also hoechstens drei)
    let (k, zu) = kanaele_waehlen(&[el(2, 1, 0.0), el(1, 2, 532.0)]);
    assert_eq!(k.len(), MAX_KANAELE);
    assert_eq!(zu.iter().map(|z| z.len()).sum::<usize>(), 4);
    // Ein Laser: Farbwellen rechnet genau wie das einfache Gitter
    let es = vec![Element { typ: 1, id: 7, x: 30.0, y: 60.0, w: 0.0, a: 640.0, b: f64::NAN, c: 50.0, d: 0.0, e: 0.0 }, Element { typ: 6, id: 8, x: 90.0, y: 60.0, w: 0.3, a: 50.0, b: 0.0, c: 1.0, d: 0.0, e: 0.0 }];
    let mut a = Wellen::neu(160, 120, R, 1.0, MMNM); a.aufbau(&es);
    let mut f = Farbwellen::neu(160, 120, R, 1.0, MMNM); f.aufbau(&es);
    assert_eq!(f.kanaele.len(), 1);
    a.schritte_n(300); f.schritte_n(300);
    assert!(a.ez.iter().zip(f.kanaele[0].ez.iter()).all(|(x, y)| x == y));
}

// (k) Ausgleich der Gitter-Dispersion: gemessene Wellenlaenge im Glas = lambda / n (echt), Gegenprobe ohne Ausgleich
#[test]
fn k_dispersion_ausgleich() {
    // Blau 450 nm bei 3-mm-Zellen: 11,25 Zellen; SF11 n = 1,819
    let lam = 450.0 * 0.075 / 3.0;
    let n = kern::optik::glas::brechzahl(2, 450.0);
    let messe = |ng: f64| -> f64 {
        let (nx, ny) = (420usize, 40usize);
        let mut w = Wellen::neu(nx, ny, R, 3.0, 0.075);
        let yc = (R + ny / 2) as f64;
        w.glas_polygon(&[[(R + 100) as f64, 0.0], [(nx + 2 * R) as f64, 0.0], [(nx + 2 * R) as f64, (ny + 2 * R) as f64], [(R + 100) as f64, (ny + 2 * R) as f64]], ng);
        w.quelle_strahl(1, [(R + 20) as f64, yc], 0.0, 450.0, 1e5);
        w.koeffizienten();
        // Phase ueber 200 Zellen im Glas: Nulldurchgaenge von Ez zaehlen
        w.schritte_n(1600);
        let j = yc as usize;
        let row: Vec<f32> = (R + 130..R + 330).map(|i| w.ez[w.idx(i, j)]).collect();
        let nulls: Vec<f64> = (0..row.len() - 1).filter(|&i| row[i] != 0.0 && (row[i] > 0.0) != (row[i + 1] > 0.0)).map(|i| i as f64 + row[i] as f64 / (row[i] - row[i + 1]) as f64).collect();
        2.0 * (nulls[nulls.len() - 1] - nulls[0]) / (nulls.len() - 1) as f64
    };
    let lam_luft = { // Gitter-Wellenlaenge in Luft (auch etwas kuerzer als lam)
        let w = 2.0 * std::f64::consts::PI / lam; 2.0 * std::f64::consts::PI / (2.0 * ((w * S / 2.0).sin() / S).asin()) };
    let mit = messe(n_ausgleich(n, lam));
    let ohne = messe(n);
    println!("(k) SF11 bei 450 nm (n = {:.4}): Gitter-lambda Luft {:.3}, im Glas mit Ausgleich {:.3} (n_eff = {:.4}), ohne {:.3} (n_eff = {:.4}); n_gitter = {:.4}",
        n, lam_luft, mit, lam_luft / mit, ohne, lam_luft / ohne, n_ausgleich(n, lam));
    assert!((lam_luft / mit / n - 1.0).abs() < 0.01);
    assert!(lam_luft / ohne / n - 1.0 > 0.02);
}

// (l) Farbgleichgewicht: Jeder Farbkanal leuchtet mit der Leistung seines Farbanteils, unabhaengig von der Wellenlaenge
// (Ausgleich des Quellgewinns im Gitter, quell_gewinn). Weisses Sonnenlicht (Strahl) und zwei Punktquellen 450/630 nm.
#[test]
fn l_quellgleichgewicht() {
    let el = |typ: i32, id: i64, x: f64, y: f64, a: f64, b: f64| Element { typ, id, x, y, w: 0.0, a, b, c: 0.0, d: 0.0, e: 0.0 };
    // Strahl: Sonne (Spektrum 0), breiter Strahl nach rechts
    let (nx, ny) = (240usize, 140usize);
    let mut f = Farbwellen::neu(nx, ny, R, 1.0, MMNM);
    let yc = (ny / 2) as f64;
    let lampe = el(2, 1, 30.0, yc, 0.0, 2000.0);
    let anteile = quell_anteile(&lampe).unwrap();
    f.aufbau(&[lampe]);
    assert_eq!(f.kanaele.len(), 3);
    f.schritte_n(900);
    let n = 3465; // ganzzahlig viele Perioden aller drei Farben (lambda/S = 22,5 / 27,5 / 31,5 Schritte)
    let mut s: Vec<Vec<f64>> = vec![vec![0.0; f.kanaele[0].ez.len()]; 3];
    for _ in 0..n { f.schritte_n(1); for k in 0..3 { for (a, e) in s[k].iter_mut().zip(f.kanaele[k].ez.iter()) { *a += (*e as f64).powi(2); } } }
    let x = (R + 170) as f64; let ycz = (R + ny / 2) as f64;
    let rel: Vec<f64> = (0..3).map(|k| {
        let w = &f.kanaele[k];
        let i: f64 = (0..40).map(|j| (0..64).map(|d| probe(w, &s[k], x - 63.0 + d as f64, ycz - 20.0 + j as f64)).sum::<f64>() / 64.0).sum::<f64>() / 40.0;
        let i = i / n as f64; // ueber 64 Zellen in x gemittelt: Stehwellen-Rest durch PML-Reflexion faellt heraus
        let soll = anteile.iter().find(|p| (p.0 - w.nm_ref).abs() < 1e-6).unwrap().1;
        println!("(l) Strahl {} nm: <Ez^2> {:.5}, Anteil {:.3}, Verhaeltnis {:.4}", w.nm_ref, i, soll, i / soll);
        i / soll
    }).collect();
    let m = rel.iter().sum::<f64>() / 3.0;
    assert!(rel.iter().all(|r| (r / m - 1.0).abs() < 0.03), "Strahl: {:?}", rel);
    // Punktquellen 450 und 630 nm, gleich stark: gleiche Leistung durch einen Kreis (~ r <Ez^2>)
    let (px, py) = (300usize, 300usize);
    let mut p = Farbwellen::neu(px, py, R, 1.0, MMNM);
    let c = 150.0;
    p.aufbau(&[el(21, 1, c, c, 450.0, 0.0), el(21, 2, c, c, 630.0, 0.0)]);
    assert_eq!(p.kanaele.len(), 2);
    p.schritte_n(700);
    let n = 315; // 14 bzw. 10 Perioden (22,5 und 31,5 Schritte)
    let mut s: Vec<Vec<f64>> = vec![vec![0.0; p.kanaele[0].ez.len()]; 2];
    for _ in 0..n { p.schritte_n(1); for k in 0..2 { for (a, e) in s[k].iter_mut().zip(p.kanaele[k].ez.iter()) { *a += (*e as f64).powi(2); } } }
    let cz = R as f64 + c; let r = 100.0;
    let ring: Vec<f64> = (0..2).map(|k| (0..360).map(|g| { let a = (g as f64).to_radians(); probe(&p.kanaele[k], &s[k], cz + r * a.cos(), cz + r * a.sin()) }).sum::<f64>() / 360.0 * r / n as f64).collect();
    println!("(l) Punkt {} / {} nm: r<Ez^2> {:.5} / {:.5}, Verhaeltnis {:.4}", p.kanaele[0].nm_ref, p.kanaele[1].nm_ref, ring[0], ring[1], ring[0] / ring[1]);
    assert!((ring[0] / ring[1] - 1.0).abs() < 0.03);
}

// (m) Hertzscher Dipol (TE-Polarisation): Abstrahlung im Fernfeld ~ sin^2(theta), theta = Winkel zur Dipolachse.
// Gemessen <Hz^2> (B-Feld, im Fernfeld gleich |E|^2) auf einem Kreis mit r = 7,5 lambda an 24 Winkeln. Dazu: E und c B
// laufen im Fernfeld gleichphasig und gleich gross (|E| = c |B|), E steht senkrecht auf B (E in der Ebene, B senkrecht dazu).
#[test]
fn m_dipol_abstrahlung() {
    let n = 300usize;
    let mut w = gitter(n, n);
    let c = (R + n / 2) as f64;
    w.quelle_dipol(1, [c, c], std::f64::consts::FRAC_PI_2, NM); // Achse in y-Richtung
    w.koeffizienten();
    assert!(w.te && !w.hz.is_empty());
    w.schritte_n(800);
    let nmit = 128; // 4 Perioden (lambda / S = 32 Schritte)
    let mut s = vec![0.0; w.hz.len()];
    for _ in 0..nmit { w.schritt(); for (a, h) in s.iter_mut().zip(w.hz.iter()) { *a += (*h as f64).powi(2); } }
    let r = 7.5 * LAM;
    // Hz liegt bei (i + 1/2, j + 1/2): Probe um eine halbe Zelle verschoben
    let mess: Vec<(f64, f64)> = (0..24).map(|k| { let th = (k as f64 * 15.0).to_radians(); (th, probe(&w, &s, c + r * th.sin() - 0.5, c + r * th.cos() - 0.5)) }).collect();
    let imax = mess.iter().map(|m| m.1).fold(0.0, f64::max);
    let mut fmax: f64 = 0.0;
    for &(th, i) in &mess {
        let soll = th.sin().powi(2);
        let f = i / imax - soll;
        fmax = fmax.max(f.abs());
        println!("(m) theta {:5.1} Grad: I/Imax = {:.4}, sin^2 = {:.4}, Abweichung {:+.4}", grad(th), i / imax, soll, f);
    }
    println!("(m) groesste Abweichung von sin^2 theta: {:.2} % des Maximums", 100.0 * fmax);
    assert!(fmax < 0.10);
    // Fernfeld quer zur Achse (Strahl in +x): E_t = Ey (z x x = y), c B = Hz; Momentaufnahme r = 5..9 lambda
    let j = c as usize;
    let (mut see, mut shh, mut seh) = (0.0, 0.0, 0.0);
    for i in (c as usize + 80)..(c as usize + 144) {
        let k = w.idx(i, j);
        let e = w.ey[k] as f64; let h = 0.5 * (w.hz[k] + w.hz[k - 1]) as f64;
        see += e * e; shh += h * h; seh += e * h;
    }
    let korr = seh / (see * shh).sqrt();
    let verh = (see / shh).sqrt();
    println!("(m) Fernfeld: Korrelation E_t mit c B = {:.4} (gleichphasig = 1), |E| / (c |B|) = {:.4}", korr, verh);
    assert!(korr > 0.95 && (verh - 1.0).abs() < 0.1);
}

fn spalt_aufbau(weg: bool) -> Farbwellen {
    use std::f64::consts::FRAC_PI_2;
    let el = |typ: i32, id: i64, x: f64, y: f64, w: f64, a: f64, b: f64, c: f64, d: f64, e: f64| Element { typ, id, x, y, w, a, b, c, d, e };
    let mut f = Farbwellen::neu(420, 400, R, 1.0, MMNM);
    // Laser 640 nm (16 Zellen), breiter Strahl; Doppelspalt b = 0,4 um (10 Zellen), g = 2,4 um (60 Zellen); Schirm 300 Zellen dahinter
    let els = vec![el(1, 1, 20.0, 200.0, 0.0, NM, f64::NAN, 380.0, 1.0, 0.0), el(10, 2, 80.0, 200.0, FRAC_PI_2, 600.0, 2.0, 0.4, 2.4, if weg { 1.0 } else { 0.0 }),
        el(11, 3, 380.0, 200.0, FRAC_PI_2, 380.0, 0.0, 0.0, 0.0, 0.0)];
    f.aufbau(&els);
    f.schritte_n(1800);
    f
}
/// Streifenkontrast (Imax - Imin) / (Imax + Imin) um die Schirmmitte: Fenster +-45 Zellen, enthaelt das mittlere Maximum und die
/// beiden ersten Minima (bei +-lambda L / (2 g) = +-40 Zellen)
fn kontrast(g: &[f64]) -> f64 {
    let p: Vec<f64> = (0..BINS).map(|b| g.chunks(BINS).map(|c| c[b]).sum()).collect();
    let halb = (45.0 / (380.0 / BINS as f64)).ceil() as usize;
    let w = &p[BINS / 2 - halb..BINS / 2 + halb];
    let (mx, mn) = (w.iter().cloned().fold(0.0, f64::max), w.iter().cloned().fold(f64::MAX, f64::min));
    (mx - mn) / (mx + mn)
}

// (n) Einzelne Photonen am Doppelspalt (Born-Regel, Modell): 20 000 Treffer, nach der gerechneten Intensitaet |E|^2 am Schirm gezogen,
// geben das Streifenmuster wieder. Rms-Abweichung (40 Gruppen zu je 4 Stuetzstellen) < 5 % des Maximums, Chi^2 je Freiheitsgrad ~ 1.
#[test]
fn n_photonen_born() {
    let mut f = spalt_aufbau(false);
    assert_eq!(f.kanaele.len(), 1);
    let g = f.photonen_gewichte(3);
    let summe: f64 = g.iter().sum();
    assert!(summe > 0.0);
    let p: Vec<f64> = g.iter().map(|v| v / summe).collect();
    let n = 20000;
    assert_eq!(f.photonen(3, n), n);
    let mut h = vec![0.0; BINS];
    for t in f.treffer.chunks(2) { let b = ((t[0] as f64) * BINS as f64).floor() as usize; h[b.min(BINS - 1)] += 1.0; }
    let gruppen = 40; let gb = BINS / gruppen;
    let (hg, pg): (Vec<f64>, Vec<f64>) = (0..gruppen).map(|k| ((k * gb..(k + 1) * gb).map(|b| h[b]).sum::<f64>() / n as f64, (k * gb..(k + 1) * gb).map(|b| p[b]).sum::<f64>())).unzip();
    let pmax = pg.iter().cloned().fold(0.0, f64::max);
    let rms = (hg.iter().zip(pg.iter()).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / gruppen as f64).sqrt() / pmax;
    let (mut chi, mut ndf) = (0.0, 0);
    for b in 0..BINS { let e = p[b] * n as f64; if e > 5.0 { chi += (h[b] - e).powi(2) / e; ndf += 1; } }
    println!("(n) 20 000 Photonen: Rms-Abweichung {:.2} % des Maximums, Chi^2/ndf = {:.3} ({} Stuetzstellen), Kontrast der Rechnung {:.3}",
        100.0 * rms, chi / ndf as f64, ndf, kontrast(&g));
    assert!(rms < 0.05 && chi / (ndf as f64) < 1.5);
    // nach wenigen Treffern: Zufall (10 Photonen treffen nicht alle dieselbe Stelle)
    f.photonen(3, 10);
    let orte: Vec<f32> = f.treffer.chunks(2).map(|t| t[0]).collect();
    assert!(orte.iter().any(|&u| (u - orte[0]).abs() > 0.02));
}

// (o) Welcher Weg? Mit Detektor an den Spalten (Modell: Summe der Einzelspalt-Intensitaeten, je Spalt ein Gitter) verschwinden
// die Streifen: Kontrast < 0,1; ohne Detektor > 0,8. Blende laenger als das Gitter, sonst laeuft Licht durch die PML um sie herum.
#[test]
fn o_welcher_weg() {
    let mut a = spalt_aufbau(false);
    let ka = kontrast(&a.photonen_gewichte(3));
    let mut b = spalt_aufbau(true);
    assert!(b.weg && b.kanaele.len() == 2 && b.kanaele[0].nur_spalt == Some(0) && b.kanaele[1].nur_spalt == Some(1));
    let gb = b.photonen_gewichte(3);
    let kb = kontrast(&gb);
    // beide Einzelspalte gleich hell (Symmetrie)
    let (s0, s1): (f64, f64) = (gb[..BINS].iter().sum(), gb[BINS..].iter().sum());
    println!("(o) Kontrast ohne Detektor {:.3}, mit Welcher-Weg-Detektor {:.3}; Einzelspalte {:.4} / {:.4}", ka, kb, s0, s1);
    assert!(ka > 0.8 && kb < 0.1 && (s0 / s1 - 1.0).abs() < 0.05);
}

// (p) Energie der TE-Polarisation: geschlossener Metallkasten mit Glas und Metall, ein Dipol-Puls; danach bleibt die Feldenergie
// (1/2 Summe eps (Ex^2 + Ey^2) + Hz^2) erhalten. Ausserdem: ohne Dipol bleibt TE aus (alte Aufbauten rechnen unveraendert).
#[test]
fn p_dipol_energie() {
    let mut w = Wellen::neu(220, 200, 0, 1.0, MMNM);
    w.glas_polygon(&[[120.0, 40.0], [190.0, 40.0], [190.0, 160.0], [120.0, 160.0]], 1.5);
    w.metall_band([40.0, 30.0], [90.0, 80.0], 1.0);
    w.quelle_dipol(1, [80.0, 110.0], 0.4, NM);
    w.puls = Some(0);
    w.koeffizienten();
    w.schritte_n(500);
    let e0 = w.energie();
    let (mut emin, mut emax) = (e0, e0);
    for _ in 0..40 { w.schritte_n(250); let e = w.energie(); emin = emin.min(e); emax = emax.max(e); }
    println!("(p) TE-Energie nach dem Dipol-Puls: min {:.4} / max {:.4} des Startwerts ueber 10 000 Schritte", emin / e0, emax / e0);
    assert!(e0 > 0.0 && emin / e0 > 0.97 && emax / e0 < 1.03);
    assert!(w.ez.iter().all(|&v| v == 0.0), "Dipol in der Ebene regt kein Ez an");
    let mut f = Farbwellen::neu(100, 80, R, 1.0, MMNM);
    f.aufbau(&[Element { typ: 1, id: 1, x: 10.0, y: 40.0, w: 0.0, a: NM, b: f64::NAN, c: 0.0, d: 1.0, e: 0.0 }]);
    assert!(!f.kanaele[0].te && f.kanaele[0].hz.is_empty());
    f.aufbau(&[Element { typ: 22, id: 2, x: 50.0, y: 40.0, w: 0.0, a: NM, b: 0.0, c: 0.0, d: 0.0, e: 0.0 }]);
    assert!(f.kanaele[0].te && f.kanaele[0].dipole.len() == 1 && f.verworfen == 0);
    f.aufbau(&[]);
    assert!(!f.kanaele[0].te);
}
