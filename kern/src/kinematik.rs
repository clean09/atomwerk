//! Relativistische Kinematik in der 2D-Kammer: Mehrkoerper-Zerfall, Beta-Spektrum.
use crate::typen::*;

/// Impuls im Ruhesystem beim Zweikoerperzerfall M -> m1 + m2
pub fn q_zwei(m: f64, m1: f64, m2: f64) -> f64 {
    let l = (m * m - (m1 + m2).powi(2)) * (m * m - (m1 - m2).powi(2));
    if l <= 0.0 { 0.0 } else { l.sqrt() / (2.0 * m) }
}

fn zweikoerper(sys: &V3, m1: f64, m2: f64, rng: &mut Zufall) -> (V3, V3) {
    let m = sys.masse();
    let q = if m > 0.0 { q_zwei(m, m1, m2) } else { 0.0 };
    let phi = rng.winkel();
    let (c, s) = (phi.cos(), phi.sin());
    let a = V3 { e: (q * q + m1 * m1).sqrt(), x: q * c, y: q * s };
    let b = V3 { e: (q * q + m2 * m2).sqrt(), x: -q * c, y: -q * s };
    let (bx, by) = (sys.x / sys.e, sys.y / sys.e);
    (a.boost(bx, by), b.boost(bx, by))
}

/// Zerlegt den Viererimpuls `p` in Koerper der Massen `m` (gleichverteilter Phasenraum,
/// Raubold-Lynch, Winkel in der Ebene gleichverteilt). None, wenn die Energie nicht reicht.
pub fn zerlege(m: &[f64], p: V3, rng: &mut Zufall) -> Option<Vec<V3>> {
    let n = m.len();
    let summe: f64 = m.iter().sum();
    let gm = p.masse();
    if n == 0 { return None; }
    if n == 1 { return if (gm - m[0]).abs() < 1e-6 { Some(vec![p]) } else { None }; }
    if gm < summe - 1e-9 || p.m2() < -1e-9 || !(p.e.is_finite()) { return None; }
    let t = (gm - summe).max(0.0);
    // Zwischenmassen
    let mut r: Vec<f64> = (0..n.saturating_sub(2)).map(|_| rng.gleich()).collect();
    r.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut mu = vec![0.0; n];
    let mut acc = 0.0;
    for k in 0..n {
        acc += m[k];
        mu[k] = if k == 0 { acc } else if k == n - 1 { gm } else { acc + t * r[k - 1] };
    }
    let mut aus = vec![V3::default(); n];
    let mut sys = p;
    for k in (1..n).rev() {
        let (teil, rest) = zweikoerper(&sys, m[k], mu[k - 1], rng);
        aus[k] = teil;
        sys = rest;
    }
    aus[0] = sys;
    // Energie-Rundung: auf den Gesamtimpuls zurueckrechnen (kleiner Fehler) - nicht noetig
    Some(aus)
}

/// Penning-Ionisation (3 Produkte: Atom, Ion, Elektron): das Elektron fliegt in zufaelliger Richtung davon, Atom und Ion bilden einen
/// gemeinsamen Rueckstoss (gleiche Geschwindigkeit, kein Relativimpuls; Modell). Viererimpuls exakt erhalten, der gesamte
/// Energieueberschuss steckt bis auf den winzigen Rueckstoss im Elektron.
pub fn penning(m: &[f64], p: V3, rng: &mut Zufall) -> Option<Vec<V3>> {
    if m.len() != 3 { return None; }
    let (m_h, m_e) = (m[0] + m[1], m[2]);
    if p.masse() < m_h + m_e - 1e-9 { return None; }
    let (haupt, el) = zweikoerper(&p, m_h, m_e, rng);
    let (px, py) = (haupt.x, haupt.y);
    let teil = |mi: f64| { let (qx, qy) = (px * mi / m_h, py * mi / m_h); V3 { e: (mi * mi + qx * qx + qy * qy).sqrt(), x: qx, y: qy } };
    Some(vec![teil(m[0]), teil(m[1]), el])
}

/// Fermi-Funktion (nichtrelativistische Naeherung) fuer Beta-Spektren
fn fermi(zd: i32, minus: bool, e_tot: f64, me: f64) -> f64 {
    let pe = (e_tot * e_tot - me * me).max(1e-12).sqrt();
    let eta = (if minus { 1.0 } else { -1.0 }) * zd as f64 * ALPHA * e_tot / pe;
    let x = 2.0 * std::f64::consts::PI * eta;
    if x.abs() < 1e-6 { 1.0 } else { x / (1.0 - (-x).exp()) }
}

/// Beta-Zerfall M -> Tochter (md) + e (me) + Neutrino im Ruhesystem des Elternkerns.
/// Elektronenenergie nach (genaehertem) erlaubtem Spektrum mit Fermi-Funktion, Modell.
/// Rueckgabe (Tochter, Elektron, Neutrino) im Ruhesystem.
pub fn beta_ruhesystem(m: f64, md: f64, me: f64, zd: i32, minus: bool, rng: &mut Zufall) -> Option<(V3, V3, V3)> {
    let e0 = (m * m + me * me - md * md) / (2.0 * m); // maximale Gesamtenergie des Elektrons
    if e0 <= me * (1.0 + 1e-12) { return None; }
    let dichte = |e: f64| -> f64 {
        let p = (e * e - me * me).max(0.0).sqrt();
        p * e * (e0 - e).powi(2) * fermi(zd, minus, e, me)
    };
    let mut maxd = 0.0f64;
    for i in 1..200 { maxd = maxd.max(dichte(me + (e0 - me) * i as f64 / 200.0)); }
    maxd *= 1.05;
    for _ in 0..2000 {
        let e = me + (e0 - me) * rng.gleich();
        if rng.gleich() * maxd > dichte(e) { continue; }
        let pe = (e * e - me * me).max(0.0).sqrt();
        let ph = rng.winkel();
        let (ex, ey) = (pe * ph.cos(), pe * ph.sin());
        let ph2 = rng.winkel();
        let (nx, ny) = (ph2.cos(), ph2.sin());
        let a = m - e;
        let zaehler = a * a - md * md - pe * pe;
        let nenner = 2.0 * (a + ex * nx + ey * ny);
        if nenner <= 0.0 { continue; }
        let enu = zaehler / nenner;
        if enu < 0.0 { continue; }
        let elektron = V3 { e, x: ex, y: ey };
        let nu = V3 { e: enu, x: enu * nx, y: enu * ny };
        let (rx, ry) = (-(ex + nu.x), -(ey + nu.y));
        let rueck = V3 { e: m - e - enu, x: rx, y: ry };
        return Some((rueck, elektron, nu));
    }
    None
}
