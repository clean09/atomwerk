//! Zentrale Pruefung der Erhaltungssaetze. Jeder Prozess laeuft hier durch.
use crate::koerper::Posten;
use crate::typen::*;

#[derive(Clone, Debug)]
pub struct Bilanz {
    pub ladung3: i64,
    pub baryon3: i64,
    pub lepton: [i64; 3],
    pub e: f64,
    pub px: f64,
    pub py: f64,
}
impl Bilanz {
    pub fn leer() -> Bilanz { Bilanz { ladung3: 0, baryon3: 0, lepton: [0; 3], e: 0.0, px: 0.0, py: 0.0 } }
    pub fn addiere(&mut self, p: &Posten) {
        self.ladung3 += p.ladung3 as i64;
        self.baryon3 += p.baryon3 as i64;
        for i in 0..3 { self.lepton[i] += p.lepton[i] as i64; }
        self.e += p.v.e;
        self.px += p.v.x;
        self.py += p.v.y;
    }
    pub fn von(liste: &[Posten]) -> Bilanz {
        let mut b = Bilanz::leer();
        for p in liste { b.addiere(p); }
        b
    }
}

/// Prueft Ladung, Baryonenzahl, Leptonenzahlen (je Familie), Energie und Impuls.
/// `extra_e` ist Energie, die ausserhalb der Koerper (Feldenergie) umgebucht wird:
/// E_ein + extra_e = E_aus.
pub fn pruefe(ein: &[Posten], aus: &[Posten], extra_e: f64) -> Result<(), String> {
    let (a, b) = (Bilanz::von(ein), Bilanz::von(aus));
    if a.ladung3 != b.ladung3 { return Err(format!("Ladung verletzt: {} -> {} (Drittel e)", a.ladung3, b.ladung3)); }
    if a.baryon3 != b.baryon3 { return Err(format!("Baryonenzahl verletzt: {} -> {} (Drittel)", a.baryon3, b.baryon3)); }
    for i in 0..3 {
        if a.lepton[i] != b.lepton[i] { return Err(format!("Leptonenzahl {} verletzt: {} -> {}", ["e", "mu", "tau"][i], a.lepton[i], b.lepton[i])); }
    }
    let skala = a.e.abs().max(b.e.abs()).max(1.0);
    let tol = 1e-7 + 1e-10 * skala;
    if (a.e + extra_e - b.e).abs() > tol { return Err(format!("Energie verletzt: {} + {} -> {}", a.e, extra_e, b.e)); }
    if (a.px - b.px).abs() > tol || (a.py - b.py).abs() > tol {
        return Err(format!("Impuls verletzt: ({},{}) -> ({},{})", a.px, a.py, b.px, b.py));
    }
    Ok(())
}

/// Nur Ladung/Baryon/Lepton (zeitlose Zahlen), z. B. fuer Zerfallstabellen ohne Impuls
pub fn pruefe_zahlen(ein: &[Posten], aus: &[Posten]) -> Result<(), String> {
    let (a, b) = (Bilanz::von(ein), Bilanz::von(aus));
    if a.ladung3 != b.ladung3 { return Err("Ladung".into()); }
    if a.baryon3 != b.baryon3 { return Err("Baryonenzahl".into()); }
    for i in 0..3 { if a.lepton[i] != b.lepton[i] { return Err(format!("Leptonenzahl {}", i)); } }
    Ok(())
}
