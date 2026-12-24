//! Radiokarbon-Datierung: Entstehung von ¹⁴C in der Atmosphaere, Zerfall, Messung mit dem Zaehlrohr, Altersrechnung.
//!
//! Gemessen: T½(¹⁴C) = 5700 ± 30 a (NUBASE2020), Massen aus AME2020 (Q-Werte), ¹⁴C/¹²C heute (vor 1950)
//! 1,176·10⁻¹² (Karlen et al. 1968, Standard fuer "modernen Kohlenstoff"), ¹²C-Anteil 98,93 % (IUPAC).
//! Modell: konstante ¹⁴C-Erzeugung (keine Kalibrierkurve), Zaehlrohr mit fester Ausbeute und festem Nulleffekt.
use crate::nuklide;
use crate::typen::Zufall;

pub const T_HALB_A: f64 = 5700.0;
pub const T_HALB_UNSICHER_A: f64 = 30.0;
/// Libby-Halbwertszeit, mit der konventionelle Radiokarbonalter ("BP") gerechnet werden
pub const T_LIBBY_A: f64 = 5568.0;
pub const JAHR_S: f64 = 365.25 * 86400.0;
pub const VERHAELTNIS_HEUTE: f64 = 1.176e-12;
const ANTEIL_C12: f64 = 0.9893;
const N_A: f64 = 6.02214076e23;
const M_C: f64 = 12.011;
/// Zaehlrohr (Modell): Nachweiswahrscheinlichkeit und Nulleffekt (Impulse je Sekunde, abgeschirmtes Proportionalzaehlrohr ~1/min)
pub const AUSBEUTE: f64 = 0.90;
pub const NULLEFFEKT_HZ: f64 = 1.0 / 60.0;

pub fn lambda_s() -> f64 { std::f64::consts::LN_2 / (T_HALB_A * JAHR_S) }
/// Q-Wert von ¹⁴N + n → ¹⁴C + p aus den Massenueberschuessen (MeV)
pub fn q_entstehung() -> f64 { d(7, 7) + d(0, 1) - d(6, 8) - d(1, 0) }
/// Q-Wert des β⁻-Zerfalls ¹⁴C → ¹⁴N + e⁻ + ν̄ (atomare Massen, MeV)
pub fn q_zerfall() -> f64 { d(6, 8) - d(7, 7) }
fn d(z: i32, n: i32) -> f64 { nuklide::roh(z, n).map(|r| r.me / 1000.0).unwrap_or(f64::NAN) }
/// ¹⁴C-Atome je Gramm Kohlenstoff heute
pub fn c14_je_gramm() -> f64 { N_A / M_C * ANTEIL_C12 * VERHAELTNIS_HEUTE }
/// spezifische Aktivitaet heute (Bq je g C)
pub fn aktivitaet_heute() -> f64 { c14_je_gramm() * lambda_s() }
/// Aktivitaet je g nach t Jahren
pub fn aktivitaet(alter_a: f64) -> f64 { aktivitaet_heute() * (-std::f64::consts::LN_2 * alter_a / T_HALB_A).exp() }
/// Altersformel t = T½/ln2 · ln(A0/A)
pub fn alter_aus(a0: f64, a: f64) -> f64 { T_HALB_A / std::f64::consts::LN_2 * (a0 / a).ln() }

/// Ergebnis einer Zaehlrohrmessung
#[derive(Clone, Debug)]
pub struct Messung {
    pub impulse: u64,
    pub dauer_s: f64,
    pub netto_hz: f64,
    pub netto_fehler_hz: f64,
    /// gemessene spezifische Aktivitaet (Bq/g) und ihr Fehler
    pub a_g: f64,
    pub a_g_fehler: f64,
    /// Alter in Jahren, Fehler (1σ), true = nur Untergrenze (Signal kleiner als 2σ)
    pub alter_a: f64,
    pub alter_fehler_a: f64,
    pub untergrenze: bool,
    /// Zeitpunkte der Impulse (s ab Messbeginn), hoechstens die ersten 4000
    pub klicks: Vec<f64>,
}

/// Messung einer Probe: wahres Alter, Kohlenstoffmasse, Messdauer. Impulse = Poisson-Prozess (Abstaende exponentiell verteilt).
pub fn messen(alter_a: f64, masse_g: f64, dauer_s: f64, rng: &mut Zufall) -> Messung {
    let rate = AUSBEUTE * aktivitaet(alter_a) * masse_g + NULLEFFEKT_HZ;
    let mut t = 0.0; let mut k = 0u64; let mut klicks = Vec::new();
    loop {
        t += -(1.0 - rng.gleich()).ln() / rate;
        if t > dauer_s { break; }
        k += 1; if klicks.len() < 4000 { klicks.push(t); }
    }
    auswerten(k, dauer_s, masse_g, klicks)
}
/// Auswertung: Nulleffekt abziehen, Poisson-Fehler √N, Fehlerfortpflanzung ins Alter
pub fn auswerten(impulse: u64, dauer_s: f64, masse_g: f64, klicks: Vec<f64>) -> Messung {
    let netto = impulse as f64 / dauer_s - NULLEFFEKT_HZ;
    let fehler = (impulse.max(1) as f64).sqrt() / dauer_s;
    let a_g = netto / (AUSBEUTE * masse_g);
    let a_f = fehler / (AUSBEUTE * masse_g);
    let a0 = aktivitaet_heute();
    let untergrenze = netto < 2.0 * fehler;
    let (alter, af) = if untergrenze { (alter_aus(a0, 2.0 * a_f), f64::NAN) } else { (alter_aus(a0, a_g), T_HALB_A / std::f64::consts::LN_2 * a_f / a_g) };
    Messung { impulse, dauer_s, netto_hz: netto, netto_fehler_hz: fehler, a_g, a_g_fehler: a_f, alter_a: alter, alter_fehler_a: af, untergrenze, klicks }
}

/// Monte-Carlo-Zerfall: n0 ¹⁴C-Kerne, Lebensdauern exponentiell; Rueckgabe Zerfallszeitpunkte in Jahren (sortiert)
pub fn zerfallszeiten(n0: usize, rng: &mut Zufall) -> Vec<f64> {
    let tau = T_HALB_A / std::f64::consts::LN_2;
    let mut v: Vec<f64> = (0..n0).map(|_| -(1.0 - rng.gleich()).ln() * tau).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

/// Proben fuer das Spiel: Name, Kohlenstoffmasse (g), Altersbereich (a)
pub const PROBEN: [(&str, f64, f64, f64); 5] = [
    ("Holzkohle aus einer Feuerstelle", 4.0, 8000.0, 16000.0),
    ("Knochen eines Rentiers", 1.5, 10000.0, 25000.0),
    ("Leinenfaden eines Grabtuchs", 0.3, 300.0, 3000.0),
    ("Eichenbalken eines Pfahlbaus", 8.0, 3000.0, 6500.0),
    ("Mammut-Stosszahn", 2.0, 25000.0, 45000.0),
];
