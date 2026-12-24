//! Spaltung: Spaltbarriere (Modell: Fluessigkeitstropfen nach Nix/Myers-Swiatecki) und
//! Fragmentverteilung (asymmetrische Doppel-Gauss, Modell).
use crate::koerper::Produkt;
use crate::nuklide::*;
use crate::typen::*;

/// Spaltbarriere in MeV (Fluessigkeitstropfen, ohne Schalenkorrekturen)
pub fn barriere(z: i32, n: i32) -> f64 {
    let a = (z + n) as f64;
    let i = (n - z) as f64 / a;
    let k = 1.0 - 1.7826 * i * i;
    let es = 17.9439 * k * a.powf(2.0 / 3.0);
    let x = (z * z) as f64 / a / (50.883 * k);
    if x >= 1.0 { return 0.0; }
    if x < 0.75 { (0.38 * (0.75 - x) / (1.0 - x) * es).max(0.0) } else { 0.83 * (1.0 - x).powi(3) * es }
}
/// Durchlaessigkeit der Barriere (Hill-Wheeler), hbar*omega = 0,6 MeV
pub fn durchlass(z: i32, n: i32, estar: f64) -> f64 {
    let x = 2.0 * std::f64::consts::PI * (barriere(z, n) - estar) / 0.6;
    1.0 / (1.0 + x.min(700.0).exp())
}

/// Wuerfelt zwei Fragmente (Z1,N1),(Z2,N2) fuer einen Kern (z,n) mit Anregung estar.
/// Gibt zusaetzlich die gesamte kinetische Energie (TKE, Viola) zurueck. Z und A bleiben exakt.
pub fn fragmente(z: i32, n: i32, estar: f64, rng: &mut Zufall) -> ((i32, i32), (i32, i32), f64) {
    let a = z + n;
    let af = a as f64;
    let w = masse_k(z, n) + estar;
    let asym = ((af - 210.0) / 20.0).clamp(0.0, 1.0);
    let mut best: Option<((i32, i32), (i32, i32), f64)> = None;
    for _ in 0..80 {
        let symm = rng.gleich() < 0.03 + 0.5 * (1.0 - asym) || asym == 0.0 && rng.gleich() < 0.9;
        let a_h = if symm { af / 2.0 + 6.0 * rng.normal() } else { af / 2.0 + asym * (140.0 - af / 2.0) + 5.5 * rng.normal() };
        let a1 = (a_h.round() as i32).clamp(10, a - 10);
        let a2 = a - a1;
        // Ladungsverteilung: energetisch guenstigste Kernladung (minimale potentielle Energie, Modell) plus Streuung
        let z0 = (z as f64 * a1 as f64 / af).round() as i32;
        let q_von = |z1: i32| -> f64 {
            let (n1, n2) = (a1 - z1, a2 - (z - z1));
            if n1 < 1 || n2 < 1 || z1 < 3 || z - z1 < 3 { f64::NEG_INFINITY } else { w - masse_k(z1, n1) - masse_k(z - z1, n2) }
        };
        let mut z_best = z0;
        for dz in -3..=3 { if q_von(z0 + dz) > q_von(z_best) { z_best = z0 + dz; } }
        let z1 = (z_best + (0.7 * rng.normal()).round() as i32).clamp(3, z - 3);
        let z2 = z - z1;
        let (n1, n2) = (a1 - z1, a2 - z2);
        if n1 < 1 || n2 < 1 { continue; }
        let frei = w - masse_k(z1, n1) - masse_k(z2, n2);
        if frei < 20.0 { continue; }
        let tke_mittel = 0.1189 * (z * z) as f64 / af.cbrt() + 7.3;
        let tke = (tke_mittel + 8.0 * rng.normal()).clamp(0.5 * frei.min(tke_mittel * 1.4), frei.min(tke_mittel * 1.5));
        best = Some(((z1, n1), (z2, n2), tke.min(frei)));
        break;
    }
    best.unwrap_or_else(|| {
        // Notfall: symmetrisch
        let (z1, n1) = (z / 2, n / 2);
        ((z1, n1), (z - z1, n - n1), 0.0)
    })
}

/// Fragmente als Produkte samt Anregungsenergien: TKE wie gewuerfelt, Rest (TXE) nach Massenanteil
pub fn produkte(z: i32, n: i32, estar: f64, ne: i32, rng: &mut Zufall) -> Option<(Produkt, Produkt, f64)> {
    let (f1, f2, tke) = fragmente(z, n, estar, rng);
    let w = masse_k(z, n) + estar;
    let (m1, m2) = (masse_k(f1.0, f1.1), masse_k(f2.0, f2.1));
    let txe = w - m1 - m2 - tke;
    if txe < 0.0 { return None; }
    let a1 = (f1.0 + f1.1) as f64;
    let a2 = (f2.0 + f2.1) as f64;
    let anteil = (a1 / (a1 + a2) + 0.08 * rng.normal()).clamp(0.2, 0.8);
    let ne1 = ((ne as f64) * f1.0 as f64 / z as f64).round() as i32;
    let p1 = Produkt::kern_e(f1.0, f1.1, ne1).mit_anregung(txe * anteil);
    let p2 = Produkt::kern_e(f2.0, f2.1, ne - ne1).mit_anregung(txe * (1.0 - anteil));
    Some((p1, p2, tke))
}
