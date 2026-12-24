//! Rohdaten der Nuklidtabelle (erzeugt) und Struktur dazu.
pub mod nuklide_tabelle;

/// Ein Tabelleneintrag (Grundzustand). NaN = Wert fehlt. Energien in keV, Zeiten in s.
#[derive(Clone, Copy, Debug)]
pub struct RohNuklid {
    pub z: u32,
    pub n: u32,
    pub symbol: &'static str,
    pub radius: f64,
    pub haeufigkeit: f64,
    pub jp: &'static str,
    pub hl: f64,
    pub stabil: bool,
    pub z1: &'static str,
    pub p1: f64,
    pub z2: &'static str,
    pub p2: f64,
    pub z3: &'static str,
    pub p3: f64,
    pub qbm: f64,
    pub qa: f64,
    pub qec: f64,
    pub sn: f64,
    pub sp: f64,
    pub bindung: f64,
    pub me: f64,
}
