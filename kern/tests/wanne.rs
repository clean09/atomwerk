//! Pruefungen der Wellenwanne und der Seilwelle (kern/src/wasserwellen.rs).
//! (0) Dispersionsrelation gegen bekannte Werte, (1) Ausbreitungsgeschwindigkeit im Gitter, (2) Doppler,
//! (3) Mach-Winkel, (4) Seil: Resonanz und Phasensprung, (5) Energieerhaltung.
use kern::wasserwellen::*;
use std::f64::consts::PI;

const DX: f64 = 0.0012;
const H: f64 = 0.005;

/// Phase (rad) einer Zeitreihe bei Kreisfrequenz w (Lock-in ueber ganze Perioden)
fn phase(werte: &[(f64, f64)], w: f64) -> f64 {
    let (mut s, mut c) = (0.0, 0.0);
    for (t, v) in werte { s += v * (w * t).sin(); c += v * (w * t).cos(); }
    c.atan2(s)
}

// (0) Dispersionsrelation: tiefes Wasser, flaches Wasser, Kapillar-Minimum
#[test]
fn null_dispersion() {
    // tiefes Wasser, lambda = 1 m: c = sqrt(g·lambda/2π)·sqrt(1 + (2π)²σ/(ρ g lambda²))
    let f = omega_wasser(2.0 * PI, 10.0) / (2.0 * PI);
    let c = c_wasser(f, 10.0); let soll = (G / (2.0 * PI)).sqrt() * (1.0 + (2.0 * PI).powi(2) * SIGMA / (RHO * G)).sqrt();
    assert!((c / soll - 1.0).abs() < 1e-6, "tief: {c} gegen {soll}");
    // flaches Wasser, lange Welle: c -> sqrt(g h)
    let c = c_wasser(0.05, 0.01); assert!((c / (G * 0.01f64).sqrt() - 1.0).abs() < 2e-3, "flach: {c}");
    // Minimum der Phasengeschwindigkeit in tiefem Wasser: c_min = (4 g σ/ρ)^(1/4) = 23,1 cm/s bei lambda = 1,71 cm
    let mut best = (1e9, 0.0);
    for i in 0..4000 { let f = 5.0 + i as f64 * 0.01; let c = c_wasser(f, 1.0); if c < best.0 { best = (c, lambda_wasser(f, 1.0)); } }
    let cmin = (4.0 * G * SIGMA / RHO).powf(0.25);
    println!("c_min = {:.4} m/s bei lambda = {:.4} m (Theorie {:.4} m/s, {:.4} m)", best.0, best.1, cmin, 2.0 * PI * (SIGMA / (RHO * G)).sqrt());
    assert!((best.0 / cmin - 1.0).abs() < 1e-3);
    assert!((best.1 / (2.0 * PI * (SIGMA / (RHO * G)).sqrt()) - 1.0).abs() < 0.01);
    for f in [5.0, 10.0, 15.0, 20.0, 25.0] { println!("f = {f} Hz, h = 5 mm: lambda = {:.2} mm, c = {:.1} cm/s, c_gr = {:.1} cm/s", lambda_wasser(f, H) * 1e3, c_wasser(f, H) * 100.0, cgr_wasser(f, H) * 100.0); }
}

// (1) Ausbreitungsgeschwindigkeit: Phasendifferenz zweier Sonden im Abstand 3 lambda, innerhalb 3 %
#[test]
fn eins_geschwindigkeit() {
    for f in [8.0, 12.0, 18.0] {
        let mut w = Wanne::neu(0.40, 0.24, DX, 30); w.parameter(f, H);
        assert!(w.courant() <= 0.75f64.sqrt(), "Courant {}", w.courant());
        let lam = w.lambda(); let (x0, y0) = (0.06, 0.12);
        w.quelle(x0, y0, 0.0, 0.0, 0.0);
        let (r1, r2) = (2.0 * lam, 5.0 * lam);
        let t_ein = (r2 + 2.0 * lam) / w.c + 4.0 / f; while w.t < t_ein { w.schritt(); }
        let n_per = 6.0; let t_end = w.t + n_per / f; let (mut a, mut b) = (Vec::new(), Vec::new());
        while w.t < t_end { w.schritt(); a.push((w.t, w.hoehe_bei(x0 + r1, y0))); b.push((w.t, w.hoehe_bei(x0 + r2, y0))); }
        let wv = 2.0 * PI * f; let dphi = phase(&a, wv) - phase(&b, wv); // spaetere Sonde hinkt nach
        let k_soll = 2.0 * PI / lam; let d = r2 - r1;
        let n = ((k_soll * d - dphi) / (2.0 * PI)).round(); let k = (dphi + 2.0 * PI * n) / d;
        let c = wv / k;
        println!("f = {f} Hz: c_soll = {:.4} m/s, c_Gitter = {:.4} m/s, Abweichung {:+.2} %, lambda = {:.1} Zellen", w.c, c, (c / w.c - 1.0) * 100.0, lam / DX);
        assert!((c / w.c - 1.0).abs() < 0.03);
    }
}

// (2) Doppler: Wellenlaenge vor und hinter der bewegten Quelle = lambda·(1 ∓ v/c), innerhalb 5 %
#[test]
fn zwei_doppler() {
    for beta in [0.3, 0.5] {
        let mut w = Wanne::neu(0.60, 0.26, DX, 30); w.parameter(6.0, H);
        let (c, lam) = (w.c, w.lambda()); let v = beta * c;
        let q = w.quelle(0.12, 0.13, v, 0.0, 0.0);
        // laufen, bis die Quelle bei x = 0,36 m ist
        while w.quellen[q].pos(w.t).0 < 0.36 { w.schritt(); }
        let (sx, sy) = w.quellen[q].pos(w.t);
        let vorn = w.wellenlaenge_entlang(sx, sy, 1.0, 0.0, 0.6); let hinten = w.wellenlaenge_entlang(sx, sy, -1.0, 0.0, 0.6);
        let (sv, sh) = (lam * (1.0 - beta), lam * (1.0 + beta));
        println!("v/c = {beta}: vorn {:.2} mm (soll {:.2}, {:+.2} %), hinten {:.2} mm (soll {:.2}, {:+.2} %)", vorn * 1e3, sv * 1e3, (vorn / sv - 1.0) * 100.0, hinten * 1e3, sh * 1e3, (hinten / sh - 1.0) * 100.0);
        assert!((vorn / sv - 1.0).abs() < 0.05 && (hinten / sh - 1.0).abs() < 0.05);
        // beobachtete Frequenz: f' = c/lambda' = f·c/(c ∓ v)
        let fv = c / vorn; assert!((fv / (w.f / (1.0 - beta)) - 1.0).abs() < 0.05);
    }
}

// (3) Mach-Kegel: sin(alpha) = c/v, innerhalb 2 Grad.
// Gemessen fuer eine drueckende Quelle (Bugwelle, wie Boot oder Ueberschallflugzeug) und fuer den schwingenden Erreger.
// Beim schwingenden Erreger traegt der Kegelrand beliebig kurze Wellen (der Doppler-Faktor 1/(1 - v/c·cos θ) waechst dort
// ueber alle Grenzen); das Gitter (1,2 mm) glaettet sie, darum ist der Kegel dort bei v = 1,5 c rund 2,5 Grad zu schmal.
#[test]
fn drei_mach() {
    for (bug, m) in [(true, 1.5), (true, 2.0), (true, 3.0), (false, 2.0), (false, 3.0), (false, 1.5)] {
        let mut w = Wanne::neu(0.60, 0.50, DX, 30); w.parameter(10.0, H); w.bugwelle = bug;
        let v = m * w.c; let q = w.quelle(0.04, 0.25, v, 0.0, 0.0);
        while w.quellen[q].pos(w.t).0 < 0.50 { w.schritt(); }
        let a = w.mach_winkel(q); let soll = (1.0f64 / m).asin().to_degrees();
        println!("{} v/c = {m}: alpha gemessen {:.2} Grad, soll {:.2} Grad ({:+.2})", if bug { "Bugwelle" } else { "Erreger " }, a, soll, a - soll);
        if bug || m >= 2.0 { assert!((a - soll).abs() < 2.0); } else { assert!((a - soll).abs() < 3.5); }
    }
}

// (4a) Seil, festes Ende: Resonanz bei f_n mit Amplitudenmaximum, Hoehe wie die Rechnung
#[test]
fn vier_seil_resonanz() {
    for lose in [false, true] {
        let mut s = Seil::neu(2.0, 8.0, 0.5, 200); s.lose = lose; // c = 4 m/s
        let fnn = s.eigenfrequenz(2);
        let mut amps = Vec::new();
        for fak in [0.92, 0.96, 1.0, 1.04, 1.08] {
            let mut s = Seil::neu(2.0, 8.0, 0.5, 200); s.lose = lose; s.f = fnn * fak; s.amax_tau = 0.0;
            s.erreger_an(true);
            let t_ein = 9.0 / s.gamma; while s.t < t_ein { s.schritt(); }
            s.amax.iter_mut().for_each(|a| *a = 0.0);
            let t_end = s.t + 3.0 / s.f; while s.t < t_end { s.schritt(); }
            let g = s.verstaerkung(); let th = s.verstaerkung_theorie(s.f);
            println!("{} f = {:.3} Hz ({}·f_2): Verstaerkung {:.2}, Rechnung {:.2}", if lose { "lose" } else { "fest" }, s.f, fak, g, th);
            assert!((g / th - 1.0).abs() < 0.05);
            amps.push(g);
        }
        let imax = amps.iter().enumerate().fold(0, |m, (i, a)| if *a > amps[m] { i } else { m });
        assert_eq!(imax, 2, "Maximum nicht bei f_n: {amps:?}");
        assert!(amps[2] > 2.0 * amps[0] && amps[2] > 2.0 * amps[4]);
    }
    let s = Seil::neu(2.0, 8.0, 0.5, 200);
    assert!((s.eigenfrequenz(1) - 1.0).abs() < 1e-12 && (s.eigenfrequenz(3) - 3.0).abs() < 1e-12);
}

// (4b) Phasensprung: Am festen Ende kommt der Puls umgedreht zurueck, am losen Ende aufrecht
#[test]
fn vier_seil_phasensprung() {
    for lose in [false, true] {
        let mut s = Seil::neu(2.0, 8.0, 0.5, 400); s.lose = lose; s.gamma = 0.0; s.puls();
        let t_hin = s.laenge / s.c; while s.t < 1.5 * t_hin + s.puls_dauer / 2.0 { s.schritt(); }
        let (mi, ma) = s.u.iter().fold((0.0f64, 0.0f64), |(a, b), v| (a.min(*v), b.max(*v)));
        let ap = s.amp * 2.5;
        println!("{}: Puls zurueck, min {:.4}, max {:.4} (Pulshoehe {:.4})", if lose { "loses Ende" } else { "festes Ende" }, mi, ma, ap);
        if lose { assert!(ma > 0.95 * ap && mi > -0.02 * ap); } else { assert!(mi < -0.95 * ap && ma < 0.02 * ap); }
    }
}

// (5) Energie ohne Daempfung und ohne Rand (spiegelnde Waende) bleibt erhalten (±2 %)
#[test]
fn fuenf_energie() {
    let mut w = Wanne::neu(0.24, 0.18, DX, 4); w.parameter(10.0, H); w.raender(false);
    w.wand_rechteck(0.10, 0.0, 0.11, 0.07, 1); // ein Hindernis darf nichts aendern
    w.tropfen(0.06, 0.09, 1e-3, 0.004);
    w.tropfen(0.17, 0.05, -5e-4, 0.003);
    w.schritt();
    let e0 = w.energie(); let (mut lo, mut hi) = (e0, e0);
    for _ in 0..40 { w.schritte_n(250); let e = w.energie(); lo = lo.min(e); hi = hi.max(e); }
    println!("Energie: Start {:.6e}, min {:+.4} %, max {:+.4} % nach {} Schritten ({:.1} s)", e0, (lo / e0 - 1.0) * 100.0, (hi / e0 - 1.0) * 100.0, w.schritte, w.t);
    assert!(lo / e0 > 0.98 && hi / e0 < 1.02);
    // Seil ohne Daempfung, festes Ende, nach einem Puls
    let mut s = Seil::neu(2.0, 8.0, 0.5, 200); s.gamma = 0.0; s.puls();
    while s.t < 0.2 { s.schritt(); }
    let e0 = s.energie(); let (mut lo, mut hi) = (e0, e0);
    for _ in 0..4000 { s.schritt(); let e = s.energie(); lo = lo.min(e); hi = hi.max(e); }
    println!("Seil-Energie: {:.4e} J, Schwankung {:+.4} % / {:+.4} %", e0, (lo / e0 - 1.0) * 100.0, (hi / e0 - 1.0) * 100.0);
    assert!(lo / e0 > 0.98 && hi / e0 < 1.02);
}

// (6) Brechung an einer flachen Stelle: ebene Welle (Balken) trifft schraeg auf eine Kante, hinter der das Wasser
// flacher ist. Gemessen wird die Laufrichtung (Phasengradient der Lock-in-Amplitude) vor und hinter der Kante;
// Snellius sin α₁ / sin α₂ = c₁ / c₂ mit c aus der Dispersionsrelation, innerhalb 2 Grad.
#[test]
fn sechs_brechung() {
    for (a1, h2) in [(30.0f64, 0.001f64), (45.0, 0.001), (40.0, 0.002), (60.0, 0.0015)] {
        let (f, h1) = (8.0, 0.010);
        let mut w = Wanne::neu(0.60, 0.40, DX, 30); w.parameter(f, h1);
        // Kante durch (0,26 m | 0,20 m), Normale um a1 gegen +x gedreht: dahinter flach
        let (nx, ny) = (a1.to_radians().cos(), a1.to_radians().sin());
        w.flach_halbebene(0.26, 0.20, nx, ny, h2);
        assert!(w.courant() <= 0.75f64.sqrt());
        w.balken(0.03, 0.20, 0.6);
        let (c1, c2) = (c_wasser(f, h1), c_wasser(f, h2));
        let t_ein = 0.30 / c1 + 0.30 / c2; while w.t < t_ein { w.schritt(); }
        w.lockin(true); let t_end = w.t + 10.0 / f; while w.t < t_end { w.schritt(); }
        // Messpunkte: vor der Kante (gegen die Normale) und dahinter (laengs der Normalen), je 1,5 λ₂ von der Kante
        let l2 = c2 / f; let (l1, _) = (c1 / f, 0);
        let (xa, ya) = (0.26 - 2.5 * l1 * nx, 0.20 - 2.5 * l1 * ny);
        let (xb, yb) = (0.26 + 2.0 * l2 * nx, 0.20 + 2.0 * l2 * ny);
        let (wa, la) = w.richtung_bei(xa, ya, 1.5 * l1);
        let (wb, lb) = w.richtung_bei(xb, yb, 0.8 * l2);
        let alpha1 = (a1 - wa).abs(); let alpha2 = a1 - wb; // Winkel gegen die Normale
        let soll2 = ((c2 / c1) * a1.to_radians().sin()).asin().to_degrees();
        println!("Brechung a1 = {a1} Grad, h2 = {} mm: c1 = {:.2} cm/s, c2 = {:.2} cm/s; vor der Kante Richtung {:.2} Grad (α₁ = {:.2}), λ₁ {:.2} mm (soll {:.2}); dahinter α₂ = {:.2} Grad (Snellius {:.2}, {:+.2}), λ₂ {:.2} mm (soll {:.2}); sin α₁/sin α₂ = {:.3}, c₁/c₂ = {:.3}",
            h2 * 1e3, c1 * 100.0, c2 * 100.0, wa, alpha1, la * 1e3, l1 * 1e3, alpha2, soll2, alpha2 - soll2, lb * 1e3, l2 * 1e3,
            a1.to_radians().sin() / alpha2.to_radians().sin(), c1 / c2);
        assert!(wa.abs() < 3.0, "einfallende Welle laeuft nicht nach +x: {wa}");
        assert!((alpha2 - soll2).abs() < 2.0, "Brechungswinkel {alpha2} statt {soll2}");
        assert!((lb / l2 - 1.0).abs() < 0.04, "λ₂ {lb} statt {l2}");
    }
}

// (7) Gitter (Mehrfachspalt): Hauptmaxima bei g·sin θ = k·λ innerhalb 1,5 Grad; mit mehr Spalten werden sie schaerfer
// (Halbwertsbreite ~ λ/(N·g·cos θ)). Fernfeld aus dem Winkelspektrum der Lock-in-Amplitude hinter dem Gitter.
#[test]
fn sieben_gitter() {
    let (f, h) = (12.0, H);
    let mut breiten = Vec::new();
    for n in [2usize, 4, 8] {
        let mut w = Wanne::neu(0.50, 0.56, DX, 30); w.parameter(f, h);
        let lam = w.lambda(); let g = 3.0 * lam; let b = 0.35 * lam; let (xw, t, cy) = (0.12, 0.006, 0.28);
        // Wand mit N Spalten
        let mut kanten = vec![-0.05];
        for s in 0..n { let m = cy + (s as f64 - (n as f64 - 1.0) / 2.0) * g; kanten.push(m - b / 2.0); kanten.push(m + b / 2.0); }
        kanten.push(0.61);
        for p in kanten.chunks(2) { w.wand_rechteck(xw, p[0], xw + t, p[1], 1); }
        w.balken(0.03, cy, 0.7);
        let t_ein = (0.5 - 0.03) / w.c + 3.0 / f; while w.t < t_ein { w.schritt(); }
        w.lockin(true); let t_end = w.t + 10.0 / f; while w.t < t_end { w.schritt(); }
        w.fernfeld(xw + t + 1.5 * lam, 3601);
        w.fern_maxima(0.08);
        let maxima = w.mess.clone();
        let mut zeile = String::new();
        for k in [-2i32, -1, 0, 1, 2] {
            let soll = (k as f64 / 3.0).asin().to_degrees();
            let best = maxima.iter().cloned().fold(f64::NAN, |a, m| if a.is_nan() || (m - soll).abs() < (a - soll).abs() { m } else { a });
            zeile += &format!(" k={k}: {:.2} (soll {:.2})", best, soll);
            assert!((best - soll).abs() < 1.5, "N = {n}, Ordnung {k}: {best} statt {soll}; Maxima {maxima:?}");
        }
        let fw = w.fern_breite((1.0f64 / 3.0).asin().to_degrees());
        let fw_soll = (0.886 * lam / (n as f64 * g * (1.0f64 / 3.0).asin().cos())).to_degrees();
        println!("Gitter N = {n}, g = 3 λ = {:.1} mm, b = {:.1} mm:{zeile}; Halbwertsbreite 1. Ordnung {:.2} Grad (Rechnung ~{:.2})", g * 1e3, b * 1e3, fw, fw_soll);
        breiten.push(fw);
    }
    assert!(breiten[1] < 0.7 * breiten[0] && breiten[2] < 0.7 * breiten[1], "Hauptmaxima werden nicht schaerfer: {breiten:?}");
}
