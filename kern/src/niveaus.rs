//! Atomniveaus fuer Licht: Absorption, spontane Emission, Stossanregung.
//!
//! Zustand eines Atoms: `atom_n` (Feld in `Koerper`/`Produkt`).
//! - Wasserstoffartig (genau 1 Huellenelektron, beliebiges Z): 0 = Grundzustand (entspricht n = 1),
//!   2..=6 = Hauptquantenzahl n. Der Wert 1 wird wie 0 behandelt. Darstellungsgrenze n <= 6.
//! - Neutrales Natrium (Z = 11): 0 = 3s, 1 = 3p. Neutrales Quecksilber (Z = 80, 8 Stufen, Reihenfolge nicht nach Energie sortiert,
//!   damit die frueheren Nummern 1 und 2 gelten): 0 = 6s2 1S0, 1 = 6 3P1, 2 = 6 1P1, 3 = 6 3P0 (metastabil), 4 = 6 3P2 (metastabil),
//!   5 = 7 3S1, 6 = 7 1S0, 7 = 6 1D2, 8 = 6 3D2.
//! - Neutrales Helium (Z = 2, 12 Stufen), Neon (Z = 10, 16 Stufen: 1s, 2p, dazu 2s2 und 3s2), Argon (Z = 18, 13 Stufen): Tabellen mit Kaskaden,
//!   siehe `bauen()`; Stufe i (1-basiert) = i-te Zeile; metastabile Niveaus haben keinen strahlenden Zerfall.
//! - Alle anderen Atome haben keine atomare Anregung (Stufe immer 0).
//!
//! Die Anregungsenergie ueber dem Grundzustand steckt in der Ruhemasse (`koerper::masse_von_a`), damit Energie
//! und Impuls bei Absorption und Emission automatisch stimmen.
use crate::atom;
use crate::nuklide;
use crate::typen::*;
use std::sync::OnceLock;

/// Hoechste dargestellte Hauptquantenzahl bei wasserstoffartigen Atomen (Darstellungsgrenze)
pub const N_MAX_H: i32 = 6;
/// Halbe Breite des Absorptionsfensters in eV (Darstellungstrick: echte Linien sind ~1e-7 eV breit)
pub const LINIENBREITE_EV: f64 = 0.03;
/// Wirkradius fuer Absorption und Stossanregung in fm (Darstellungstrick: Atome sind in der Kammer viel kleiner gezeichnet als echt)
pub const WIRKRADIUS_FM: f64 = 30.0;
/// Anteil von pi*r^2, mit dem ein Elektron ueber der Schwelle anregt (Modell, konstant)
pub const STOSS_FAKTOR: f64 = 0.4;
/// Spitzenwert des Ionisationsquerschnitts in Einheiten von pi*r^2 (Modell, Lotz-Form auf diesen Spitzenwert normiert)
pub const IONISATION_FAKTOR: f64 = 0.5;
/// Querschnitt der superelastischen Abregung metastabiler Niveaus in Einheiten von pi*r^2 (Modell, konstant)
pub const ABREGUNG_FAKTOR: f64 = 0.2;
/// Verstaerkung der Stossanregung zwischen zwei angeregten Niveaus einer Tabelle, wenn der Uebergang dipolerlaubt (gelistete Linie)
/// ist (Modell, konstant). Grund: Stufenanregung 3s -> 3p (z. B. Ne 1s5 -> 2p) hat wegen kleiner Energielucke und erlaubtem Dipol einen
/// um Groessenordnungen groesseren Querschnitt (~1e-15 cm^2) als die Anregung aus dem Grundzustand (~1e-17 cm^2). Mit Faktor 1 waere
/// die Stossionisation der Metastabilen (Schwelle nur ~5 eV) im Modell staerker als jede Stufenanregung; der Faktor 15 ist gegen den Literaturwert (~100) bewusst vorsichtig; mehr bringt nichts, weil dann der geometrische Kontakt (Wirkradius) die Rate begrenzt.
pub const STUFEN_FAKTOR: f64 = 15.0;
/// Querschnitt der Penning-Ionisation in Einheiten von pi*r^2 (Modell, konstant; Kontaktradius = Wirkradius wie bei den anderen Atomprozessen)
pub const PENNING_FAKTOR: f64 = 1.0;
/// Querschnitt des resonanten Energieuebertrags zwischen Atomen (He* + Ne) in Einheiten von pi*r^2 (Modell, konstant)
pub const UEBERTRAG_FAKTOR: f64 = 1.0;
/// Resonanzfenster des Energieuebertrags in eV: nur Zielniveaus, deren Energie hoechstens so weit von der Anregungsenergie des
/// Spenders abweicht (Modell; echt faellt der Querschnitt mit wachsender Energieluecke stark ab, der Rest geht in Bewegungsenergie)
pub const UEBERTRAG_FENSTER_EV: f64 = 0.1;
/// Kontaktradius fuer den Energieuebertrag in fm (Darstellungstrick: in der echten Roehre leben die Metastabilen Mikrosekunden und
/// wandern dabei zu einem Neonatom; im Bild ruhen die Atome, deshalb reicht der Uebertrag weiter als die anderen Atomprozesse)
pub const UEBERTRAG_RADIUS_FM: f64 = 80.0;
/// Zielniveaus eines resonanten Energieuebertrags vom metastabilen Atom (dz, Stufe ds) auf ein neutrales Atom pz im Grundzustand:
/// (Stufe, Energieluecke in eV = Spender minus Ziel). Nur verschiedene Elemente, nur Tabellenatome, nur Niveaus im Fenster.
pub fn uebertrag_ziele(dz: i32, dne: i32, ds: i32, pz: i32, pne: i32) -> Vec<(i32, f64)> {
    if dz == pz || dne != dz || pne != pz || ist_h_artig(pz, pne) || !hat_niveaus(dz, dne) || !hat_niveaus(pz, pne) || !ist_metastabil(dz, dne, ds) { return vec![]; }
    let e_d = anregung_ev(dz, 0, dne, ds);
    obere_stufen(pz, pne, 0).into_iter().map(|z| (z, e_d - anregung_ev(pz, 0, pne, z))).filter(|x| x.1.abs() <= UEBERTRAG_FENSTER_EV).collect()
}
/// Angeregtes Niveau eines Mehrelektronenatoms (Tabelle)
pub struct Stufe {
    /// Anregungsenergie ueber dem Grundzustand in eV
    pub ev: f64,
    /// Bezeichnung des Niveaus (Paschen bzw. Term)
    pub name: &'static str,
    /// Gewicht der Stossanregung (Modell)
    pub stoss: f64,
    /// Strahlende Uebergaenge nach unten: (Zielstufe, Einstein-A in 1/s); leer = metastabil
    pub aeste: Vec<(i32, f64)>,
}
/// Wellenzahl in cm^-1 -> Energie in eV (NIST ASD gibt Niveaus in cm^-1 an)
fn cm(x: f64) -> f64 { x * atom::HC_EV_NM * 1e-7 }
fn st(name: &'static str, wz_cm: f64, stoss: f64, aeste: &[(i32, f64)]) -> Stufe { Stufe { ev: cm(wz_cm), name, stoss, aeste: aeste.to_vec() } }

static TAB: OnceLock<Vec<(i32, Vec<Stufe>)>> = OnceLock::new();
/// Niveau-Tabellen aller Mehrelektronenatome. Alle Energien und Einstein-A: NIST ASD (Ne I, He I, Ar I: Wellenzahlen der
/// Niveaus und A-Werte der Uebergaenge; Na, Hg: Niveaus und Lebensdauern). Nur eine Auswahl der Niveaus; Zweige zu
/// nicht aufgenommenen Niveaus fehlen (Modell). Feinstruktur von He (3 3D, 2 3P ...) ist gemittelt (Modell).
fn bauen() -> Vec<(i32, Vec<Stufe>)> {
    // Natrium: 3p, Schwerpunkt der D-Linien (589,0 / 589,6 nm), Lebensdauer 16,2 ns (NIST ASD)
    let na = vec![Stufe { ev: 2.1044, name: "3p", stoss: 1.0, aeste: vec![(0, 1.0 / 16.2e-9)] }];
    // Quecksilber: 6 3P1 (253,65 nm, 125 ns) und 6 1P1 (184,95 nm, 1,3 ns) (NIST ASD); die Nummern 1 und 2 bleiben unveraendert.
    // Dazu die metastabilen 6 3P0 (3) und 6 3P2 (4) sowie die oberen Niveaus der sichtbaren Linien (Niveaus: NIST ASD, Hg I, Wellenzahlen;
    // Einstein-A: NIST ASD, Hg I, Genauigkeit B bis D): 7 3S1 (Index 5) -> 6 3P0/3P1/3P2 = 404,66 / 435,83 / 546,07 nm (A = 2,07e7 / 5,6e7 / 4,9e7 1/s),
    // 7 1S0 (6) -> 6 3P1 = 407,78 nm (4,0e6 1/s), 6 1D2 (7) -> 6 1P1 = 579,07 nm (3,1e7 1/s), 6 3D2 (8) -> 6 1P1 = 576,96 nm (2,36e7 1/s).
    // Modell: Stossgewichte der Zielniveaus geschaetzt; 6 3P0/3P2 werden aus dem Grundzustand NICHT direkt angeregt (Gewicht 0, spinverboten,
    // so bleibt der Franck-Hertz-Verlust 4,89 eV), sondern nur ueber die Kaskaden aus 7 3S1 bevoelkert; weitere Zweige (z. B. 6 3D -> 6 3P) fehlen.
    let hg = vec![
        Stufe { ev: 4.8865, name: "6 3P1", stoss: 1.0, aeste: vec![(0, 1.0 / 125e-9)] },
        Stufe { ev: 6.7036, name: "6 1P1", stoss: 0.5, aeste: vec![(0, 1.0 / 1.3e-9)] },
        st("6 3P0", 37644.982, 0.0, &[]),
        st("6 3P2", 44042.909, 0.0, &[]),
        st("7 3S1", 62350.325, 0.20, &[(3, 2.07e7), (1, 5.6e7), (4, 4.9e7)]),
        st("7 1S0", 63928.120, 0.05, &[(1, 4.0e6)]),
        st("6 1D2", 71333.053, 0.05, &[(2, 3.1e7)]),
        st("6 3D2", 71396.073, 0.08, &[(2, 2.36e7)]),
    ];
    // Helium: 2 3S, 2 1S (metastabil), 2 3P, 2 1P, 3 3S, 3 1S, 3 3P, 3 3D, 3 1D, 3 1P, 4 3S, 4 3D (Wellenzahlen NIST, Ritz)
    let he = vec![
        st("2 3S", 159855.9718, 0.05, &[]),
        st("2 1S", 166277.4376, 0.05, &[]),
        st("2 3P", 169086.9632, 0.10, &[(1, 1.0216e7)]),
        st("2 1P", 171134.8944, 0.40, &[(0, 1.7989e9)]),
        st("3 3S", 183236.7891, 0.02, &[(3, 2.7853e7)]),
        st("3 1S", 184864.8267, 0.02, &[(4, 1.8299e7)]),
        st("3 3P", 185564.5700, 0.04, &[(1, 9.4746e6)]),
        st("3 3D", 186101.5500, 0.04, &[(3, 7.07e7)]),
        st("3 1D", 186104.9641, 0.05, &[(4, 6.3705e7)]),
        st("3 1P", 186209.3623, 0.15, &[(2, 1.3372e7), (0, 5.6634e8)]),
        st("4 3S", 190298.1107, 0.01, &[(3, 9.521e6)]),
        st("4 3D", 191444.4795, 0.03, &[(3, 2.458e7)]),
    ];
    // Neon: 3s (Paschen 1s5, 1s4, 1s3, 1s2) und 3p (2p10 ... 2p1); Gewichte 0,1 (2J+1) bzw. 0,03 (2J+1)
    let ne = vec![
        st("1s5", 134041.8400, 0.5, &[]),
        st("1s4", 134459.2871, 0.3, &[(0, 4.40e7)]),
        st("1s3", 134818.6405, 0.1, &[]),
        st("1s2", 135888.7173, 0.3, &[(0, 5.88e8)]),
        st("2p10", 148257.7898, 0.09, &[(1, 2.66e7), (2, 1.01e7), (3, 2.47e6), (4, 1.30e5)]),
        st("2p9", 149657.0392, 0.21, &[(1, 5.149e7)]),
        st("2p8", 149824.2215, 0.15, &[(1, 1.61e7), (2, 3.00e7), (4, 2.87e6)]),
        st("2p7", 150121.5922, 0.09, &[(1, 6.37e6), (2, 3.21e7), (3, 1.08e7), (4, 1.89e6)]),
        st("2p6", 150315.8612, 0.15, &[(1, 2.82e7), (2, 4.16e6), (4, 1.74e7)]),
        st("2p5", 150772.1118, 0.09, &[(1, 3.51e6), (2, 6.70e5), (3, 2.49e7)]),
        st("2p4", 150858.5079, 0.15, &[(1, 1.13e7), (2, 1.81e7), (4, 2.33e7)]),
        st("2p3", 150917.4307, 0.03, &[(2, 6.03e7), (4, 2.90e5)]),
        st("2p2", 151038.4524, 0.09, &[(1, 1.15e7), (2, 5.61e6), (3, 1.46e7), (4, 2.32e7)]),
        st("2p1", 152970.7328, 0.03, &[(2, 9.0e5), (4, 6.15e7)]),
        // Helium-Neon-Laser: Ziel des Energieuebertrags von He 2 3S (19,82 eV) bzw. He 2 1S (20,62 eV), siehe `prozesse::licht::Stossuebertrag`.
        // 2s2 = 2p5 4s'[1/2]1 (19,780 eV) mit den Linien 886,53 / 1029,54 / 1062,07 / 1084,45 / 1140,91 / 1152,27 / 1160,15 / 1176,68 nm
        // (Luft) nach 2p10/2p8/2p7/2p6/2p5/2p4/2p3/2p2; 3s2 = 2p5 5s'[1/2]1 (20,663 eV) mit den Linien 543,37 (gruen) / 593,93 / 604,61 /
        // 611,80 / 629,37 / 632,82 (rote Laserlinie) / 635,19 / 640,11 / 730,48 nm nach 2p10/2p8/2p7/2p6/2p5/2p4/2p3/2p2/2p1.
        // Niveaus und Einstein-A: Messwert NIST ASD (Ne I, Genauigkeit B+ bzw. C+). Modell: weitere Zweige fehlen (3s2 -> 3p bei 3,39 um,
        // 2s/3s -> Grundzustand im VUV, das in der echten Roehre ohnehin wieder eingefangen wird); Elektronenstoss regt beide kaum an (Gewicht 0,01).
        st("2s2", 159534.6196, 0.01, &[(5, 8.31e5), (7, 1.46e5), (8, 2.21e5), (9, 2.99e6), (10, 2.71e6), (11, 1.07e7), (12, 7.51e5), (13, 4.54e6)]),
        st("3s2", 166656.5114, 0.01, &[(5, 2.83e5), (7, 2.00e5), (8, 2.26e5), (9, 6.09e5), (10, 6.39e5), (11, 3.39e6), (12, 3.45e5), (13, 1.39e6), (14, 2.55e5)]),
    ];
    // Argon: 4s (1s5, 1s4, 1s3, 1s2), einige 4p- und 5p-Niveaus
    let ar = vec![
        st("1s5", 93143.7600, 0.25, &[]),
        st("1s4", 93750.5978, 0.15, &[(0, 1.32e8)]),
        st("1s3", 94553.6652, 0.05, &[]),
        st("1s2", 95399.8276, 0.15, &[(0, 5.32e8)]),
        st("4p J=3", 105462.7596, 0.07, &[(1, 3.3e7)]),
        st("4p J=2", 106237.5518, 0.05, &[(1, 2.45e7), (2, 4.9e6), (4, 5.0e6)]),
        st("4p J=0", 107054.2720, 0.01, &[(2, 4.0e7)]),
        st("4p J=1 a", 107131.7086, 0.03, &[(1, 6.3e5), (2, 2.2e4), (3, 1.86e7), (4, 1.39e7)]),
        st("4p J=2 b", 107289.7001, 0.05, &[(1, 3.8e6), (2, 8.5e6), (4, 2.23e7)]),
        st("4p J=1 b", 107496.4166, 0.03, &[(1, 6.4e6), (2, 1.83e6), (3, 1.17e7), (4, 1.53e7)]),
        st("4p' J=0", 108722.6194, 0.01, &[(2, 2.36e5), (4, 4.5e7)]),
        st("5p J=3", 116942.7542, 0.03, &[(1, 9.7e5)]),
        st("5p J=2", 117183.5901, 0.03, &[(1, 1.4e6)]),
    ];
    vec![(2, he), (10, ne), (11, na), (18, ar), (80, hg)]
}
pub fn tabelle(z: i32) -> Option<&'static [Stufe]> {
    TAB.get_or_init(bauen).iter().find(|t| t.0 == z).map(|t| &t.1[..])
}
pub fn ist_h_artig(z: i32, ne: i32) -> bool { z >= 1 && ne == 1 }
/// Hat dieses Atom/Ion Niveaus im Programm?
pub fn hat_niveaus(z: i32, ne: i32) -> bool { ist_h_artig(z, ne) || (ne == z && tabelle(z).is_some()) }
/// Hoechste gueltige Stufe
pub fn max_stufe(z: i32, ne: i32) -> i32 {
    if ist_h_artig(z, ne) { N_MAX_H } else if ne == z { tabelle(z).map(|t| t.len() as i32).unwrap_or(0) } else { 0 }
}
/// Stufe auf einen gueltigen Wert bringen (H-artig: 1 -> 0)
pub fn normiere(z: i32, ne: i32, stufe: i32) -> i32 {
    if !hat_niveaus(z, ne) { return 0; }
    if ist_h_artig(z, ne) { if stufe <= 1 { 0 } else { stufe.min(N_MAX_H) } } else { stufe.clamp(0, max_stufe(z, ne)) }
}
fn h_n(stufe: i32) -> i32 { stufe.max(1) }

/// Anregungsenergie ueber dem Grundzustand in eV (H-artig mit reduzierter Masse)
pub fn anregung_ev(z: i32, n: i32, ne: i32, stufe: i32) -> f64 {
    if stufe <= 0 || !hat_niveaus(z, ne) { return 0.0; }
    if ist_h_artig(z, ne) {
        let nn = h_n(stufe).min(N_MAX_H);
        if nn <= 1 { return 0.0; }
        let km = nuklide::masse_k(z, n);
        atom::niveau_h_artig(z, km, nn) - atom::niveau_h_artig(z, km, 1)
    } else {
        tabelle(z).and_then(|t| t.get((stufe - 1) as usize)).map(|s| s.ev).unwrap_or(0.0)
    }
}
/// Stufen, die ein Photon oder Elektron von `von` aus anregen kann (nur nach oben)
pub fn obere_stufen(z: i32, ne: i32, von: i32) -> Vec<i32> {
    if !hat_niveaus(z, ne) { return vec![]; }
    if ist_h_artig(z, ne) { ((h_n(von) + 1)..=N_MAX_H).collect() }
    else {
        // Tabellenatome: nur Niveaus mit hoeherer Energie (die Tabelle von Hg ist nicht nach Energie sortiert)
        let e0 = anregung_ev(z, 0, ne, von.max(0));
        ((von.max(0) + 1)..=max_stufe(z, ne)).chain(1..von.max(0)).filter(|&i| anregung_ev(z, 0, ne, i) > e0).collect()
    }
}
/// Ist der Uebergang von `von` (unten) nach `nach` (oben) ein gelisteter strahlender Uebergang? (H-artig: immer;
/// Tabellenatome: nur Linien, die in `aeste` des oberen Niveaus stehen. Nur dafuer absorbiert ein Photon.)
pub fn linie_erlaubt(z: i32, ne: i32, von: i32, nach: i32) -> bool {
    if ist_h_artig(z, ne) { return true; }
    tabelle(z).and_then(|t| t.get((nach - 1) as usize)).map(|s| s.aeste.iter().any(|a| a.0 == von)).unwrap_or(false)
}
/// Metastabil: Niveau einer Tabelle ohne strahlenden Zerfall (wird nur durch Stoesse abgeregt)
pub fn ist_metastabil(z: i32, ne: i32, stufe: i32) -> bool {
    if stufe <= 0 || ist_h_artig(z, ne) || ne != z { return false; }
    tabelle(z).and_then(|t| t.get((stufe - 1) as usize)).map(|s| s.aeste.is_empty()).unwrap_or(false)
}
/// Uebergangsenergie in eV von `von` nach `nach`
pub fn uebergang_ev(z: i32, n: i32, ne: i32, von: i32, nach: i32) -> f64 { anregung_ev(z, n, ne, nach) - anregung_ev(z, n, ne, von) }

/// Einstein-A-Koeffizient Wasserstoff nh -> nl in 1e8 s^-1 (NIST ASD, ueber l gemittelt)
fn a_h(nh: i32, nl: i32) -> f64 {
    match (nh, nl) {
        (2, 1) => 4.6986,
        (3, 1) => 0.5575, (3, 2) => 0.4410,
        (4, 1) => 0.1278, (4, 2) => 0.08419, (4, 3) => 0.08986,
        (5, 1) => 0.04125, (5, 2) => 0.02530, (5, 3) => 0.02201, (5, 4) => 0.02699,
        (6, 1) => 0.01644, (6, 2) => 0.009732, (6, 3) => 0.007783, (6, 4) => 0.007711, (6, 5) => 0.01025,
        _ => 0.0,
    }
}
/// Spontane Uebergaenge von `von`: (Zielstufe, Rate in 1/s). H-artig skaliert die Rate mit Z^4.
pub fn aeste(z: i32, ne: i32, von: i32) -> Vec<(i32, f64)> {
    if !hat_niveaus(z, ne) || von <= 0 { return vec![]; }
    if ist_h_artig(z, ne) {
        let n = h_n(von);
        let z4 = (z as f64).powi(4);
        (1..n).map(|m| (if m == 1 { 0 } else { m }, a_h(n, m) * 1e8 * z4)).filter(|x| x.1 > 0.0).collect()
    } else {
        tabelle(z).and_then(|t| t.get((von - 1) as usize)).map(|s| s.aeste.clone()).unwrap_or_default()
    }
}
/// Mittlere Lebensdauer in s (unendlich, wenn es keinen Zerfallsweg gibt)
pub fn lebensdauer_s(z: i32, ne: i32, von: i32) -> f64 {
    let s: f64 = aeste(z, ne, von).iter().map(|a| a.1).sum();
    if s > 0.0 { 1.0 / s } else { f64::INFINITY }
}
/// Relatives Gewicht der Stossanregung von `von` nach `nach` (Modell)
pub fn stoss_gewicht(z: i32, ne: i32, von: i32, nach: i32) -> f64 {
    if ist_h_artig(z, ne) {
        let (n0, n) = (h_n(von) as f64, nach as f64);
        ((n0 + 1.0) / n).powi(3)
    } else {
        tabelle(z).and_then(|t| t.get((nach - 1) as usize)).map(|s| s.stoss).unwrap_or(0.0)
    }
}
/// Zusatz zum Namen eines angeregten Atoms, z. B. " (Atom, n=3)" oder " (Atom, angeregt 4,89 eV)"
pub fn namenszusatz(z: i32, n: i32, ne: i32, stufe: i32) -> String {
    if stufe <= 0 || !hat_niveaus(z, ne) { return String::new(); }
    if ist_h_artig(z, ne) { format!(" (Atom, n={})", h_n(stufe)) } else { format!(" (Atom, angeregt {} eV)", dez(anregung_ev(z, n, ne, stufe), 2)) }
}
pub fn herkunft_h() -> Herkunft { Herkunft::Modell("Bohr-Niveaus mit reduzierter Masse, ohne Feinstruktur; n <= 6 (Darstellungsgrenze)") }
pub fn herkunft_tab() -> Herkunft { Herkunft::Modell("Niveaus und Einstein-A: Messwert (NIST ASD), Auswahl der Niveaus; Zweige zu nicht aufgenommenen Niveaus fehlen") }
pub fn herkunft(z: i32, ne: i32) -> Herkunft { if ist_h_artig(z, ne) { herkunft_h() } else { herkunft_tab() } }
