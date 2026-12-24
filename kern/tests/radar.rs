//! Pruefungen des Radar-Kerns (kern/src/radar.rs) gegen Lehrbuch-Formeln (Knott/Shaeffer/Tuley "Radar Cross
//! Section", Ruck "Radar Cross Section Handbook", Balanis "Advanced Engineering Electromagnetics").
//! (1) Platte senkrecht, (2) erste Nullstelle der Platte, (3) Kugel (PO-Netz und Mie-Reihe, Rayleigh λ⁻⁴),
//! (4) Dieder, (5) Tripelspiegel, (6) Symmetrie, (7) Absorber, (8) Tarnkoerper gegen Rundkoerper,
//! (9) Radargleichung, dazu (10) Zylinder breitseitig, (11) Kante einer Halbebene, (12) Dielektrikum (Fresnel).
use kern::radar::*;
use std::f64::consts::PI;

fn db(x: f64) -> f64 { 10.0 * x.log10() }
fn radar(vorlage: u32, g: f64, ghz: f64, pol: u32) -> Radar {
    let mut r = Radar::neu();
    r.frequenz(ghz);
    r.polarisation(pol);
    r.koerper(vorlage, g);
    r
}

// (1) Platte senkrecht: σ = 4π A²/λ²
#[test]
fn platte_senkrecht() {
    for pol in 0..2 {
        for &(a, ghz) in &[(0.5, 10.0), (0.2, 3.0), (1.0, 35.0)] {
            let mut r = radar(0, a, ghz, pol);
            let l = r.lambda();
            let soll = 4.0 * PI * (a * a).powi(2) / (l * l);
            let ist = r.rcs(0.0, 0.0);
            println!("Platte a={a} f={ghz} GHz pol={pol}: {:.2} dBsm, soll {:.2} dBsm (PO {:.2}, PTD {:.2})", db(ist), db(soll), db(r.anteile[0]), db(r.anteile[1]));
            assert!((db(ist) - db(soll)).abs() < 0.5);
        }
    }
}

// (2) erste Nullstelle: σ(θ) ∝ [sin(ka sinθ)/(ka sinθ)]² -> ka sinθ = π, also sinθ = λ/(2a) (monostatisch:
// doppelter Weg). Hinweis: sinθ = λ/a ist bei Rueckstreuung die ZWEITE Nullstelle (bei einer Antenne die erste).
#[test]
fn platte_nullstelle() {
    let a = 0.5;
    for pol in 0..2 {
        let mut r = radar(0, a, 10.0, pol);
        let l = r.lambda();
        let soll = (l / (2.0 * a)).asin().to_degrees();
        // erstes Minimum suchen (fein abgetastet)
        let mut vor = r.rcs(0.0, 0.0);
        let mut min_bei = -1.0;
        let mut th = 0.005;
        while th < 3.0 * soll {
            let s = r.rcs(th, 0.0);
            let nach = r.rcs(th + 0.005, 0.0);
            if s < vor && s < nach { min_bei = th; break; }
            vor = s;
            th += 0.005;
        }
        let zweit = (l / a).asin().to_degrees();
        println!("Platte pol={pol}: erste Nullstelle {min_bei:.3}°, soll asin(λ/2a) = {soll:.3}° (asin(λ/a) = {zweit:.3}° waere die zweite)");
        assert!((min_bei - soll).abs() < 0.1, "Nullstelle {min_bei} statt {soll}");
        // Hauptkeulen-Form: bei halbem Nullwinkel sinc²(π/2) = 4/π² -> -3,92 dB
        let s0 = r.rcs(0.0, 0.0);
        let th2 = (l / (4.0 * a)).asin().to_degrees();
        let cos2 = th2.to_radians().cos().powi(2);
        let d = db(r.rcs(th2, 0.0) / s0) - db(4.0 / (PI * PI) * cos2);
        println!("  bei {th2:.3}°: Abweichung von sinc²·cos² {d:.3} dB");
        assert!(d.abs() < 0.3);
    }
}

// (3) Kugel: optischer Bereich σ -> π a²; Mie-Reihe; Rayleigh σ = 9π a² (ka)⁴ ∝ λ⁻⁴
#[test]
fn kugel() {
    // Mie
    for &x in &[0.02, 0.05, 0.1] {
        let m = mie_pec(x);
        println!("Mie ka={x}: σ/πa² = {m:.4e}, Rayleigh 9(ka)⁴ = {:.4e}", 9.0 * x.powi(4));
        assert!((m / (9.0 * x.powi(4)) - 1.0).abs() < 0.02);
    }
    let r1 = mie_pec(0.05) / mie_pec(0.1);
    assert!((r1 / 0.0625 - 1.0).abs() < 0.01, "λ⁻⁴: {r1}");
    // Resonanz: erstes Maximum bei ka ≈ 1 mit σ/πa² ≈ 3,65
    let (mut best, mut bx) = (0.0, 0.0);
    for i in 50..200 { let x = i as f64 * 0.01; let m = mie_pec(x); if m > best { best = m; bx = x; } }
    println!("Mie Resonanzmaximum bei ka = {bx:.2}: {best:.3}");
    assert!((bx - 1.0).abs() < 0.1 && (best - 3.65).abs() < 0.1);
    for &x in &[20.0, 60.0, 200.0] { let m = mie_pec(x); println!("Mie ka={x}: {m:.4}"); assert!(db(m).abs() < 0.5); }
    // PO-Netz
    for &(d, ghz) in &[(0.6, 10.0), (0.3, 30.0)] {
        let mut r = radar(1, d, ghz, 0);
        let a = d / 2.0;
        let ka = r.k() * a;
        let soll = PI * a * a;
        for &(az, el) in &[(0.0, 0.0), (17.0, 33.0), (90.0, -60.0)] {
            let ist = r.rcs(az, el);
            println!("Kugel d={d} f={ghz} ka={ka:.1} ({} Facetten) az={az} el={el}: {:.2} dBsm, πa² = {:.2} dBsm, Mie {:.2} dBsm", r.facetten.len(), db(ist), db(soll), db(soll * mie_pec(ka)));
            assert!((db(ist) - db(soll)).abs() < 1.0);
        }
    }
}

// (4) Dieder (zwei quadratische Platten a×a, 90°), in Symmetrierichtung σ = 8π a² b²/λ²
#[test]
fn dieder() {
    for pol in 0..2 {
        for &(a, ghz) in &[(0.5, 10.0), (0.3, 10.0)] {
            let mut r = radar(3, a, ghz, pol);
            let l = r.lambda();
            let soll = 8.0 * PI * a.powi(4) / (l * l);
            let ist = r.rcs(0.0, 0.0);
            println!("Dieder a={a} pol={pol}: {:.2} dBsm, soll {:.2} dBsm (PO {:.1}, PTD {:.1}, SBR {:.2})", db(ist), db(soll), db(r.anteile[0]), db(r.anteile[1]), db(r.anteile[2]));
            assert!((db(ist) - db(soll)).abs() < 1.5);
            // um die Faltachse gedreht bleibt das Echo gross (Retroreflexion in der Ebene senkrecht zur Achse)
            let s20 = r.rcs(20.0, 0.0);
            println!("  az=20°: {:.2} dBsm", db(s20));
            assert!(db(s20) > db(soll) - 6.0);
        }
    }
}

// (5) Tripelspiegel mit dreieckigen Flaechen (Kante a): σ_max = 4π a⁴/(3λ²), breites Maximum
#[test]
fn tripelspiegel() {
    for pol in 0..2 {
        let a = 0.5;
        let mut r = radar(4, a, 10.0, pol);
        let l = r.lambda();
        let soll = 4.0 * PI * a.powi(4) / (3.0 * l * l);
        let ist = r.rcs(0.0, 0.0);
        println!("Tripel a={a} pol={pol}: {:.2} dBsm, soll {:.2} dBsm (PO {:.1}, PTD {:.1}, SBR {:.2})", db(ist), db(soll), db(r.anteile[0]), db(r.anteile[1]), db(r.anteile[2]));
        assert!((db(ist) - db(soll)).abs() < 1.5);
        for &(az, el) in &[(15.0, 0.0), (-15.0, 0.0), (0.0, 15.0), (0.0, -15.0)] {
            let s = r.rcs(az, el);
            println!("  az={az} el={el}: {:.2} dB unter Maximum", db(soll) - db(s));
            assert!(db(s) > db(soll) - 4.0, "Maximum nicht breit");
        }
    }
}

// (6) Symmetrie: Koerper spiegelsymmetrisch zur xz-Ebene -> σ(φ) = σ(−φ)
#[test]
fn symmetrie() {
    for &v in &[0u32, 3, 4, 5, 2] {
        for pol in 0..2 {
            let mut r = radar(v, 1.0, 5.0, pol);
            for &az in &[7.0, 23.0, 61.0, 112.0, 155.0] {
                let (a, b) = (r.rcs(az, 4.0), r.rcs(-az, 4.0));
                assert!((db(a) - db(b)).abs() < 0.05, "Vorlage {v} pol {pol} az {az}: {} vs {}", db(a), db(b));
            }
        }
    }
}

// (7) Absorber −20 dB senkt den Flaechenanteil um genau 20 dB
#[test]
fn absorber() {
    for &v in &[0u32, 5, 3] {
        let mut r = radar(v, 1.0, 10.0, 0);
        r.rcs(10.0, 5.0);
        let vorher = r.anteile;
        r.material_setzen(1, -20.0);
        r.rcs(10.0, 5.0);
        let d = db(vorher[0]) - db(r.anteile[0]);
        println!("Vorlage {v}: Flaechen {:.2} -> {:.2} dBsm (−{d:.3} dB), Mehrfach −{:.2} dB", db(vorher[0]), db(r.anteile[0]), db(vorher[2]) - db(r.anteile[2]));
        assert!((d - 20.0).abs() < 1e-6);
    }
}

// (8) Facetten-Tarnkoerper gegen Rundkoerper gleicher Abmessungen: vordere ±30° im Mittel mind. 15 dB weniger
#[test]
fn tarnkoerper() {
    for pol in 0..2 {
        let mut t = radar(5, 4.0, 10.0, pol);
        let mut e = radar(6, 4.0, 10.0, pol);
        let (mut st, mut se, mut n) = (0.0, 0.0, 0.0);
        let mut az = -30.0;
        while az <= 30.0 { st += t.rcs(az, 0.0); se += e.rcs(az, 0.0); n += 1.0; az += 1.0; }
        let (mt, me) = (db(st / n), db(se / n));
        println!("pol {pol}: Tarnkoerper ({} Facetten, konvex {}) {mt:.1} dBsm, Rundkoerper ({} Facetten) {me:.1} dBsm, Unterschied {:.1} dB", t.facetten.len(), t.konvex, e.facetten.len(), me - mt);
        // Rundkoerper nasenwaerts: Ellipsoid-Formel σ = π b²c²/a²
        let (a, b, c) = (2.0, 1.2, 0.26);
        let soll = PI * b * b * c * c / (a * a);
        let ist = e.rcs(0.0, 0.0);
        println!("  Ellipsoid von vorn {:.2} dBsm, Formel π b²c²/a² = {:.2} dBsm", db(ist), db(soll));
        assert!((db(ist) - db(soll)).abs() < 1.0);
        assert!(me - mt >= 15.0);
    }
}

// (9) Radargleichung P_r = P_t G² λ² σ / ((4π)³ R⁴)
#[test]
fn radargleichung() {
    // 1 MW, 40 dBi, 3 GHz (λ = 0,0999 m), 100 km, 1 m²
    let l = C0 / 3e9;
    let pr = 1e6 * 1e8 * l * l * 1.0 / ((4.0 * PI).powi(3) * 1e20);
    let soll = 10.0 * (pr * 1e3).log10();
    let ist = empfang_dbm(1e6, 40.0, 3.0, 1e5, 1.0);
    println!("Radargleichung: {ist:.3} dBm (soll {soll:.3} dBm)");
    assert!((ist - soll).abs() < 1e-9);
    assert!((ist - (-82.98)).abs() < 0.01);
    // R⁴-Gesetz: doppelte Entfernung -> −12,04 dB
    assert!((empfang_dbm(1e6, 40.0, 3.0, 2e5, 1.0) - ist + 12.0412).abs() < 1e-3);
}

// (10) Zylinder breitseitig: σ = 2π a L²/λ (= k a L²)
#[test]
fn zylinder() {
    for pol in 0..2 {
        let mut r = radar(2, 1.0, 10.0, pol);
        let (l, a) = (1.0, 1.0 / 8.0);
        let soll = 2.0 * PI * a * l * l / r.lambda();
        let ist = r.rcs(0.0, 0.0);
        println!("Zylinder pol={pol} ({} Facetten): {:.2} dBsm, soll {:.2} dBsm", r.facetten.len(), db(ist), db(soll));
        assert!((db(ist) - db(soll)).abs() < 0.5);
    }
}

// (11) Kante: Platte streifend (Kante senkrecht angestrahlt). Ufimzew: Gesamtbeitrag einer Halbebenen-Kante
// (jL/k)·f bzw. (jL/k)·(−g); fuer die streifend angestrahlte Vorderkante gilt f = −1, g = 0 (φ0 = π) und fuer die
// Hinterkante f = 0, −g = 1 (φ0 = 0): je Polarisation eine Kante mit σ = L²/π (Knott: "knife edge").
#[test]
fn kante_streifend() {
    let a = 0.5;
    for pol in 0..2 {
        let mut r = radar(0, a, 10.0, pol);
        let s = r.rcs(90.0, 0.0);
        let soll = a * a / PI;
        println!("Platte streifend pol={pol}: {:.2} dBsm, soll L²/π = {:.2} dBsm (PO {:.1})", db(s), db(soll), db(r.anteile[0].max(1e-30)));
        assert!((db(s) - db(soll)).abs() < 0.5);
    }
    // Randwellen-Funktion endlich in Spiegelrichtung (φ0 = π/2) und = ∓1/2 bei der Halbebene
    let (fs, fh) = ufimzew_randwelle(PI / 2.0, 2.0);
    println!("Randwelle Halbebene senkrecht: weich {fs:.5}, hart {fh:.5}");
    assert!((fs + 0.5).abs() < 1e-3 && (fh - 0.5).abs() < 1e-3);
}

// (12) Dielektrikum: Platte senkrecht, |Γ|² = ((√ε − 1)/(√ε + 1))², z. B. ε = 4 -> 1/9 -> −9,54 dB
#[test]
fn dielektrikum() {
    let mut r = radar(0, 0.5, 10.0, 0);
    let m = r.rcs(0.0, 0.0);
    r.material_setzen(2, 4.0);
    let d = r.rcs(0.0, 0.0);
    println!("Dielektrikum ε=4: {:.3} dB", db(d / m));
    assert!((db(d / m) - db(1.0 / 9.0)).abs() < 0.05);
    // Brewster: Drehung um die senkrechte Achse, Einfallsebene waagrecht -> HH ist p-polarisiert und verschwindet
    // bei tanθ = √ε (63,4°), VV (s-polarisiert) nicht
    let th = 4f64.sqrt().atan().to_degrees();
    r.polarisation(1);
    r.rcs(th, 0.0);
    let vv = r.anteile[0];
    r.polarisation(0);
    r.rcs(th, 0.0);
    let hh = r.anteile[0];
    println!("Brewster {th:.1}°: Flaechen VV {:.1} dBsm, HH {:.1} dBsm", db(vv.max(1e-30)), db(hh));
    assert!(hh < vv * 1e-6);
}
