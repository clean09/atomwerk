//! Teilchenbeschleuniger (Spielwiese "neue Teilchen aus Stossenergie"): Collider e⁺e⁻, pp und pp̄, wahlweise
//! fester Strahl gegen ruhendes Ziel. Jedes Ereignis wird vollstaendig erzeugt: Quelle nach Wirkungsquerschnitt,
//! Endzustand nach Verzweigungsverhaeltnissen, Impulse aus dem Phasenraum (Energie- und Impulserhaltung exakt),
//! Zerfaelle instabiler Teilchen mit echter Lebensdauer (Zerfallsstrecke βγcτ) und Spuren im Detektor (Magnetfeld).
//!
//! Einheiten in diesem Modul: GeV, GeV/c, m, s; Wirkungsquerschnitte in nb.
//! Herkunft (siehe Kommentare an den Zahlen):
//! - Gemessen: Massen, Breiten, Γee, Verzweigungen (PDG 2024), σ(WW), σ(ZZ) (LEP), σ·B(W, Z), σ(tt̄) (SppS, Tevatron, LHC).
//! - Gesetz: σ(e⁺e⁻ → f f̄) in Born-Naeherung mit γ- und Z-Austausch, σ(e⁺e⁻ → γγ) nach Dirac, σ(ZH), Phasenraum,
//!   Bahn im Magnetfeld r = p_T/(0,3 B), Zerfallsgesetz.
//! - Modell: Hadronisierung (vereinfachte Saite), pp-Stoesse (Fit an Messdaten, Interpolation), Strahlunschaerfe,
//!   Detektor (Groesse, Aufloesung, Kalorimeter), Winkelverteilungen von WW und γγ, Zerfaelle von D, B, H in Hauptkanaelen.
//! Nicht enthalten: Abstrahlung im Anfangszustand (ISR), Bhabha-Streuung im t-Kanal, Gluonabstrahlung (3-Jet), Pile-up.
use crate::teilchen::{self, Klasse};
use crate::typen::{jarr, jnum, jstr, Zufall, ALPHA, HBAR_S};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::OnceLock;

// ---------------------------------------------------------------- Konstanten (PDG 2024)
/// (ħc)² in GeV² nb
pub const HC2_NB: f64 = 0.389_379_372_1e6;
const C_MS: f64 = 299_792_458.0;
pub const ME: f64 = 0.000_510_998_95;
pub const MMU: f64 = 0.105_658_375_5;
pub const MTAU: f64 = 1.776_86;
pub const MP: f64 = 0.938_272_088_16;
const MPI: f64 = 0.139_570_39;
const MPI0: f64 = 0.134_976_8;
pub const MZ: f64 = 91.1876;
pub const GZ: f64 = 2.4955;
pub const GZ_EE: f64 = 0.083_91;
pub const GZ_MUMU: f64 = 0.083_99;
pub const GZ_TAUTAU: f64 = 0.084_08;
pub const GZ_HAD: f64 = 1.7444;
pub const GZ_INV: f64 = 0.4990;
const RB: f64 = 0.216_29;
const RC: f64 = 0.1721;
/// Masse des W wie im Teilchenkatalog (teilchen.rs)
pub const MW: f64 = 80.377;
pub const GW: f64 = 2.085;
pub const MH: f64 = 125.25;
/// Breite des Higgs (Standardmodell-Rechnung 4,1 MeV; gemessen nur eingegrenzt)
pub const GH: f64 = 0.0041;
pub const MT: f64 = 172.76;
const SW2: f64 = 0.231_53;
const GF: f64 = 1.166_378_8e-5;
const ALPHAS_MZ: f64 = 0.1180;
const M_D0: f64 = 1.864_84;
const M_B0: f64 = 5.279_66;
/// Energieunschaerfe der Strahlen: σ_W = 5·10⁻⁴ · W (Modell, typisch fuer Speicherringe)
pub const UNSCHAERFE: f64 = 5e-4;
/// Akzeptanz fuer e⁺e⁻ → γγ (stark vorwaerts gerichtet): nur |cos θ| < 0,95 wird gezaehlt
pub const GG_COS: f64 = 0.95;

// ---- Detektor (Modell, Groessen wie bei einem Allzweckdetektor) ----
pub const B_FELD: f64 = 2.0; // T, Solenoid
pub const R_ROHR: f64 = 0.03;
pub const R_SPUR: f64 = 1.10;
pub const R_SPULE: f64 = 1.20;
pub const Z_SPULE: f64 = 3.0;
pub const R_ECAL: (f64, f64) = (1.25, 1.55);
pub const R_HCAL: (f64, f64) = (1.60, 2.70);
pub const R_MYON: (f64, f64) = (3.0, 5.5);
pub const Z_ECAL: f64 = 3.2;
pub const Z_HCAL: f64 = 3.7;
pub const Z_MYON: f64 = 6.5;
pub const TUERME: usize = 72;
pub const HIST_N: usize = 300;
pub const HIST_LO: f64 = -1.0; // log10(m/GeV)
pub const HIST_HI: f64 = 3.5;

// ---------------------------------------------------------------- Vierervektor (E, px, py, pz) in GeV
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 { pub e: f64, pub x: f64, pub y: f64, pub z: f64 }
impl V4 {
    pub fn neu(e: f64, x: f64, y: f64, z: f64) -> V4 { V4 { e, x, y, z } }
    pub fn auf_schale(m: f64, x: f64, y: f64, z: f64) -> V4 { V4 { e: (m * m + x * x + y * y + z * z).sqrt(), x, y, z } }
    pub fn plus(&self, o: &V4) -> V4 { V4 { e: self.e + o.e, x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } }
    pub fn minus(&self, o: &V4) -> V4 { V4 { e: self.e - o.e, x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    pub fn p2(&self) -> f64 { self.x * self.x + self.y * self.y + self.z * self.z }
    pub fn p(&self) -> f64 { self.p2().sqrt() }
    pub fn pt(&self) -> f64 { self.x.hypot(self.y) }
    pub fn m2(&self) -> f64 { self.e * self.e - self.p2() }
    pub fn masse(&self) -> f64 { self.m2().max(0.0).sqrt() }
    pub fn skal(&self, f: f64) -> V4 { V4 { e: self.e * f, x: self.x * f, y: self.y * f, z: self.z * f } }
    /// Vektor aus dem Ruhesystem eines Koerpers (Masse m, Viererimpuls sys) ins Laborsystem. Rechnet mit γ = E/m und
    /// u = p/m statt mit β, damit auch bei γ ~ 10⁴ die Summe der Kinder exakt den Viererimpuls der Mutter ergibt.
    pub fn aus_ruhe(&self, sys: &V4, m: f64) -> V4 {
        let (g, ux, uy, uz) = (sys.e / m, sys.x / m, sys.y / m, sys.z / m);
        let up = ux * self.x + uy * self.y + uz * self.z;
        let f = self.e + up / (g + 1.0);
        V4 { e: g * self.e + up, x: self.x + ux * f, y: self.y + uy * f, z: self.z + uz * f }
    }
    /// Labor -> Ruhesystem von sys (Masse m)
    pub fn in_ruhe(&self, sys: &V4, m: f64) -> V4 { self.aus_ruhe(&V4 { e: sys.e, x: -sys.x, y: -sys.y, z: -sys.z }, m) }
}

/// Impuls im Ruhesystem beim Zweikoerperzerfall M -> m1 + m2
pub fn q_zwei(m: f64, m1: f64, m2: f64) -> f64 {
    let l = (m * m - (m1 + m2).powi(2)) * (m * m - (m1 - m2).powi(2));
    if l <= 0.0 { 0.0 } else { l.sqrt() / (2.0 * m) }
}
fn richtung(rng: &mut Zufall) -> [f64; 3] {
    let c = 2.0 * rng.gleich() - 1.0;
    let s = (1.0 - c * c).max(0.0).sqrt();
    let f = rng.winkel();
    [s * f.cos(), s * f.sin(), c]
}
fn richtung_cos(c: f64, rng: &mut Zufall) -> [f64; 3] {
    let s = (1.0 - c * c).max(0.0).sqrt();
    let f = rng.winkel();
    [s * f.cos(), s * f.sin(), c]
}
/// Orthonormalbasis (e1, e2) senkrecht zu n
fn basis(n: [f64; 3], rng: &mut Zufall) -> ([f64; 3], [f64; 3]) {
    let a = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let mut e1 = [n[1] * a[2] - n[2] * a[1], n[2] * a[0] - n[0] * a[2], n[0] * a[1] - n[1] * a[0]];
    let l = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
    for v in e1.iter_mut() { *v /= l; }
    let e2 = [n[1] * e1[2] - n[2] * e1[1], n[2] * e1[0] - n[0] * e1[2], n[0] * e1[1] - n[1] * e1[0]];
    let f = rng.winkel();
    let (c, s) = (f.cos(), f.sin());
    let r1 = [c * e1[0] + s * e2[0], c * e1[1] + s * e2[1], c * e1[2] + s * e2[2]];
    let r2 = [-s * e1[0] + c * e2[0], -s * e1[1] + c * e2[1], -s * e1[2] + c * e2[2]];
    (r1, r2)
}
fn glatt(x: f64) -> f64 { let t = x.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Gleichverteilter Phasenraum fuer M -> m[0] + ... + m[n-1] im Ruhesystem (GENBOD nach James, mit Annahme/Verwerfung
/// nach dem Phasenraumgewicht, also exakt flach). Summe der Viererimpulse = (M, 0, 0, 0) bis auf Rundung.
pub fn phasenraum(mm: f64, m: &[f64], rng: &mut Zufall) -> Option<Vec<V4>> {
    let n = m.len();
    let summe: f64 = m.iter().sum();
    if n == 0 || mm < summe { return None; }
    if n == 1 { return Some(vec![V4::neu(mm, 0.0, 0.0, 0.0)]); }
    let t = mm - summe;
    // Obergrenze des Gewichts
    let (mut emmax, mut emmin, mut wtmax) = (t + m[0], 0.0, 1.0);
    for i in 1..n { emmin += m[i - 1]; emmax += m[i]; wtmax *= q_zwei(emmax, emmin, m[i]); }
    let mut inv = vec![0.0; n];
    let mut pd = vec![0.0; n];
    for versuch in 0..4000 {
        let mut r: Vec<f64> = (0..n.saturating_sub(2)).map(|_| rng.gleich()).collect();
        r.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut acc = 0.0;
        for k in 0..n {
            acc += m[k];
            inv[k] = if k == 0 { m[0] } else if k == n - 1 { mm } else { acc + t * r[k - 1] };
        }
        let mut wt = 1.0;
        for k in 0..n - 1 { pd[k] = q_zwei(inv[k + 1], inv[k], m[k + 1]); wt *= pd[k]; }
        if n == 2 || versuch == 3999 || wt >= rng.gleich() * wtmax { break; }
    }
    let mut p = vec![V4::default(); n];
    let d = richtung(rng);
    p[0] = V4::auf_schale(m[0], pd[0] * d[0], pd[0] * d[1], pd[0] * d[2]);
    p[1] = V4::auf_schale(m[1], -pd[0] * d[0], -pd[0] * d[1], -pd[0] * d[2]);
    for i in 2..n {
        // Teilsystem 0..i-1 (Masse inv[i-1]) laeuft mit -pd[i-1] im Ruhesystem von inv[i]
        let d = richtung(rng);
        let q = pd[i - 1];
        let sys = V4::auf_schale(inv[i - 1], -q * d[0], -q * d[1], -q * d[2]);
        for j in 0..i { p[j] = p[j].aus_ruhe(&sys, inv[i - 1]); }
        p[i] = V4::auf_schale(m[i], q * d[0], q * d[1], q * d[2]);
    }
    Some(p)
}

// ---------------------------------------------------------------- Resonanzen (PDG 2024: M, Γ, Γee, Zerfaelle)
pub struct Reso {
    pub key: &'static str, pub symbol: &'static str,
    pub m: f64, pub g: f64, pub gee: f64,
    /// Schwelle des Zerfalls (unterhalb kein Beitrag), 0 = keine
    pub schwelle: f64,
    /// breite Resonanz: Ereignis bei der Stossenergie, sonst Masse nach Breit-Wigner gezogen
    pub breit: bool,
    /// Teilchen steht im Katalog (J/ψ)
    pub kat: bool,
    /// Zerfaelle "Prozent:a,b,c;..." ("*" = leichte Hadronen ueber eine Saite, Modell fuer ggg und γgg)
    pub zerf: &'static str,
}
pub const RESOS: [Reso; 9] = [
    Reso { key: "rho0", symbol: "ρ⁰", m: 0.775_26, g: 0.1491, gee: 7.04e-6, schwelle: 2.0 * MPI, breit: true, kat: false, zerf: "100:pi+,pi-" },
    Reso { key: "omega", symbol: "ω", m: 0.782_66, g: 0.008_68, gee: 6.4e-7, schwelle: 0.0, breit: true, kat: false, zerf: "89.2:pi+,pi-,pi0;8.34:pi0,gamma;1.53:pi+,pi-" },
    Reso { key: "phi", symbol: "φ", m: 1.019_461, g: 0.004_249, gee: 1.266e-6, schwelle: 0.0, breit: true, kat: false, zerf: "49.1:K+,K-;33.9:K_S,K_L;15.4:pi+,pi-,pi0;1.30:eta,gamma" },
    Reso { key: "Jpsi", symbol: "J/ψ", m: 3.096_9, g: 92.6e-6, gee: 5.53e-6, schwelle: 0.0, breit: false, kat: true,
           zerf: "5.971:e-,e+;5.961:mu-,mu+;2.10:pi+,pi-,pi0;3.37:pi+,pi-,pi+,pi-,pi0;0.212:p,p~;0.209:n,n~;0.288:K+,K-,pi0;82.0:*" },
    Reso { key: "psi2S", symbol: "ψ(2S)", m: 3.686_097, g: 293e-6, gee: 2.33e-6, schwelle: 0.0, breit: false, kat: false,
           zerf: "34.69:Jpsi,pi+,pi-;18.24:Jpsi,pi0,pi0;3.37:Jpsi,eta;5.3:Jpsi,gamma,gamma;0.793:e-,e+;0.80:mu-,mu+;0.31:tau-,tau+;36.5:*" },
    Reso { key: "Ups1S", symbol: "Υ(1S)", m: 9.460_40, g: 54.02e-6, gee: 1.340e-6, schwelle: 0.0, breit: false, kat: false,
           zerf: "2.38:e-,e+;2.48:mu-,mu+;2.60:tau-,tau+;92.54:*" },
    Reso { key: "Ups2S", symbol: "Υ(2S)", m: 10.023_26, g: 31.98e-6, gee: 0.612e-6, schwelle: 0.0, breit: false, kat: false,
           zerf: "1.91:e-,e+;1.93:mu-,mu+;2.00:tau-,tau+;17.85:Ups1S,pi+,pi-;8.6:Ups1S,pi0,pi0;67.71:*" },
    Reso { key: "Ups3S", symbol: "Υ(3S)", m: 10.355_2, g: 20.32e-6, gee: 0.443e-6, schwelle: 0.0, breit: false, kat: false,
           zerf: "2.18:e-,e+;2.18:mu-,mu+;2.29:tau-,tau+;4.37:Ups1S,pi+,pi-;2.2:Ups1S,pi0,pi0;2.82:Ups2S,pi+,pi-;1.85:Ups2S,pi0,pi0;82.11:*" },
    Reso { key: "Ups4S", symbol: "Υ(4S)", m: 10.579_4, g: 20.5e-3, gee: 0.272e-6, schwelle: 2.0 * M_B0, breit: true, kat: false,
           zerf: "51.4:B+,B-;48.6:B0,B0~" },
];
const R_JPSI: usize = 3;

// Eigene Zerfallstafeln (Hauptkanaele PDG, Rest auf 100 % hochgerechnet: Modell). "W-*"/"Z*" = virtuelles Boson.
const ZERF_H: &str = "58.2:b,b~;21.4:W+,W-*;8.19:g,g;6.27:tau-,tau+;2.89:c,c~;2.62:Z,Z*;0.227:gamma,gamma;0.153:Z,gamma;0.0218:mu-,mu+";
const ZERF_D0: &str = "3.947:K-,pi+;14.4:K-,pi+,pi0;8.22:K-,pi+,pi+,pi-;2.8:K0~,pi+,pi-;1.24:K0~,pi0;3.549:K-,e+,nu_e;3.41:K-,mu+,nu_mu;0.408:K+,K-;0.1454:pi+,pi-;10.0:K0~,pi+,pi-,pi0;8.0:K-,pi+,pi0,pi0";
const ZERF_DP: &str = "9.38:K-,pi+,pi+;2.94:K0~,pi+;8.72:K0~,e+,nu_e;8.76:K0~,mu+,nu_mu;6.25:K-,pi+,pi+,pi0;13.6:K0~,pi+,pi0;6.2:K0~,pi+,pi+,pi-;0.98:K+,K-,pi+";
const ZERF_BP: &str = "0.468:D0~,pi+;1.34:D0~,pi+,pi0;5.5:D0~,e+,nu_e;5.5:D0~,mu+,nu_mu;2.0:D0~,tau+,nu_tau;0.102:Jpsi,K+;6.0:D0~,pi+,pi+,pi-;4.0:D-,pi+,pi+;18.0:D0~,pi+,pi0,pi0;8.0:D0~,pi+,pi+,pi-,pi0";
const ZERF_B0: &str = "0.252:D-,pi+;0.76:D-,pi+,pi0;5.0:D-,e+,nu_e;5.0:D-,mu+,nu_mu;1.8:D-,tau+,nu_tau;0.087:Jpsi,K0;6.0:D-,pi+,pi+,pi-;3.0:D0~,pi+,pi-;18.0:D-,pi+,pi0,pi0;8.0:D-,pi+,pi+,pi-,pi0";

// ---------------------------------------------------------------- Teilchensorten
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sorte {
    /// Teilchen aus dem Katalog (teilchen.rs)
    Kat(u16),
    /// Resonanz aus RESOS ohne Katalogeintrag
    Res(u8),
    /// virtuell: 0 γ*, 1 Z (s-Kanal), 2 Saite
    Virt(u8),
}
impl Sorte {
    /// Code fuer die Oberflaeche: Katalog-ID, 1000 + Resonanz, 2000 + virtuell
    pub fn code(&self) -> u32 { match *self { Sorte::Kat(i) => i as u32, Sorte::Res(i) => 1000 + i as u32, Sorte::Virt(i) => 2000 + i as u32 } }
    pub fn symbol(&self) -> String {
        match *self {
            Sorte::Kat(i) => teilchen::get(i).symbol.clone(),
            Sorte::Res(i) => RESOS[i as usize].symbol.to_string(),
            Sorte::Virt(i) => ["γ*", "Z", "Saite"][i as usize].to_string(),
        }
    }
    pub fn key(&self) -> String {
        match *self {
            Sorte::Kat(i) => teilchen::get(i).key.clone(),
            Sorte::Res(i) => RESOS[i as usize].key.to_string(),
            Sorte::Virt(i) => ["gamma*", "Z*", "Saite"][i as usize].to_string(),
        }
    }
    pub fn masse(&self) -> f64 {
        match *self { Sorte::Kat(i) => teilchen::get(i).masse * 1e-3, Sorte::Res(i) => RESOS[i as usize].m, Sorte::Virt(_) => 0.0 }
    }
    pub fn q3(&self) -> i32 { match *self { Sorte::Kat(i) => teilchen::get(i).ladung3, _ => 0 } }
    pub fn b3(&self) -> i32 { match *self { Sorte::Kat(i) => teilchen::get(i).baryon3, _ => 0 } }
    pub fn lepton(&self) -> [i32; 3] { match *self { Sorte::Kat(i) => teilchen::get(i).lepton, _ => [0; 3] } }
    /// Lebensdauer in s (unendlich = stabil)
    pub fn tau(&self) -> f64 {
        match *self {
            Sorte::Kat(i) => teilchen::get(i).lebensdauer,
            Sorte::Res(i) => HBAR_S * 1e-3 / RESOS[i as usize].g,
            Sorte::Virt(_) => 0.0,
        }
    }
    pub fn parton(&self) -> bool {
        match *self { Sorte::Kat(i) => { let t = teilchen::get(i); (t.klasse == Klasse::Quark && !t.key.starts_with('t')) || t.key == "g" } _ => false }
    }
}
fn kat(key: &str) -> Sorte { Sorte::Kat(teilchen::id(key)) }
fn sorte_von(key: &str) -> Sorte {
    if let Some(i) = RESOS.iter().position(|r| r.key == key && !r.kat) { return Sorte::Res(i as u8); }
    kat(key)
}
fn anti(s: Sorte) -> Sorte { match s { Sorte::Kat(i) => Sorte::Kat(teilchen::get(i).anti), o => o } }

#[derive(Clone, Debug)]
enum Prod { T(Sorte), Virt(Sorte), Leicht }
#[derive(Clone, Debug)]
struct Modus { anteil: f64, prod: Vec<Prod> }

fn parse_tafel(spec: &str, spiegeln: bool) -> Vec<Modus> {
    let mut v = Vec::new();
    for ch in spec.split(';') {
        let (pct, rest) = ch.split_once(':').unwrap();
        let prod = rest.split(',').map(|k| {
            if k == "*" { return Prod::Leicht; }
            let (k, virt) = if let Some(b) = k.strip_suffix('*') { (b, true) } else { (k, false) };
            let mut s = sorte_von(k);
            if spiegeln { s = anti(s); }
            if virt { Prod::Virt(s) } else { Prod::T(s) }
        }).collect();
        v.push(Modus { anteil: pct.parse().unwrap(), prod });
    }
    let s: f64 = v.iter().map(|m| m.anteil).sum();
    for m in v.iter_mut() { m.anteil /= s; }
    v
}
/// Zerfallstafeln aller instabilen Sorten (eigene Tafeln haben Vorrang vor dem Katalog)
fn tafeln() -> &'static HashMap<Sorte, Vec<Modus>> {
    static T: OnceLock<HashMap<Sorte, Vec<Modus>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut m = HashMap::new();
        for t in teilchen::katalog() {
            if t.zerfaelle.is_empty() || (t.klasse == Klasse::Quark && !t.key.starts_with('t')) { continue; }
            let v: Vec<Modus> = t.zerfaelle.iter().map(|z| Modus {
                anteil: z.anteil,
                prod: z.produkte.iter().map(|&p| Prod::T(Sorte::Kat(p))).collect(),
            }).collect();
            m.insert(Sorte::Kat(t.id), v);
        }
        for (i, r) in RESOS.iter().enumerate() {
            let s = if r.kat { kat(r.key) } else { Sorte::Res(i as u8) };
            m.insert(s, parse_tafel(r.zerf, false));
        }
        for (key, spec) in [("H", ZERF_H), ("D0", ZERF_D0), ("D+", ZERF_DP), ("B+", ZERF_BP), ("B0", ZERF_B0)] {
            let s = kat(key);
            m.insert(s, parse_tafel(spec, false));
            if anti(s) != s { m.insert(anti(s), parse_tafel(spec, true)); }
        }
        m
    })
}

// ---------------------------------------------------------------- Wirkungsquerschnitte e⁺e⁻ (nb, W = √s in GeV)
/// Punktquerschnitt σ(e⁺e⁻ → μ⁺μ⁻) = 4πα²/(3s) (QED, masselos)
pub fn sigma_punkt(w: f64) -> f64 { 4.0 * PI * ALPHA * ALPHA / (3.0 * w * w) * HC2_NB }
/// Schwellenfaktor β(3-β²)/2 fuer ein Fermionpaar der Masse m (Vektorstrom)
pub fn schwelle(w: f64, m: f64) -> f64 {
    if w <= 2.0 * m { return 0.0; }
    let b = (1.0 - 4.0 * m * m / (w * w)).sqrt();
    b * (3.0 - b * b) / 2.0
}
/// starke Kopplung, eine Schleife (n_f = 5) ab α_s(M_Z) = 0,1180; unter 1 GeV eingefroren (Modell)
pub fn alpha_s(q: f64) -> f64 {
    let q = q.max(1.0);
    ALPHAS_MZ / (1.0 + ALPHAS_MZ * (23.0 / 3.0) / (2.0 * PI) * (q / MZ).ln())
}

pub struct Ferm {
    pub key: &'static str, pub anti: &'static str, pub symbol: &'static str,
    pub q: f64, pub t3: f64, pub nc: f64,
    /// halbe Schwellenmasse (Lepton; bei c, b: leichtestes D bzw. B; Top), 0 = leichte Quarks bzw. Neutrino
    pub m: f64,
    /// Partialbreite Z -> f f̄ (gemessen; Quarks nach R_b, R_c aufgeteilt)
    pub gz: f64,
    pub leicht: bool,
}
pub const FERMIONEN: [Ferm; 12] = [
    Ferm { key: "e-", anti: "e+", symbol: "e", q: -1.0, t3: -0.5, nc: 1.0, m: ME, gz: GZ_EE, leicht: false },
    Ferm { key: "mu-", anti: "mu+", symbol: "μ", q: -1.0, t3: -0.5, nc: 1.0, m: MMU, gz: GZ_MUMU, leicht: false },
    Ferm { key: "tau-", anti: "tau+", symbol: "τ", q: -1.0, t3: -0.5, nc: 1.0, m: MTAU, gz: GZ_TAUTAU, leicht: false },
    Ferm { key: "nu_e", anti: "nu_e~", symbol: "νₑ", q: 0.0, t3: 0.5, nc: 1.0, m: 0.0, gz: GZ_INV / 3.0, leicht: false },
    Ferm { key: "nu_mu", anti: "nu_mu~", symbol: "ν_μ", q: 0.0, t3: 0.5, nc: 1.0, m: 0.0, gz: GZ_INV / 3.0, leicht: false },
    Ferm { key: "nu_tau", anti: "nu_tau~", symbol: "ν_τ", q: 0.0, t3: 0.5, nc: 1.0, m: 0.0, gz: GZ_INV / 3.0, leicht: false },
    Ferm { key: "u", anti: "u~", symbol: "u", q: 2.0 / 3.0, t3: 0.5, nc: 3.0, m: 0.0, gz: RC * GZ_HAD, leicht: true },
    Ferm { key: "d", anti: "d~", symbol: "d", q: -1.0 / 3.0, t3: -0.5, nc: 3.0, m: 0.0, gz: (1.0 - 2.0 * RC - RB) / 2.0 * GZ_HAD, leicht: true },
    Ferm { key: "s", anti: "s~", symbol: "s", q: -1.0 / 3.0, t3: -0.5, nc: 3.0, m: 0.0, gz: (1.0 - 2.0 * RC - RB) / 2.0 * GZ_HAD, leicht: true },
    Ferm { key: "c", anti: "c~", symbol: "c", q: 2.0 / 3.0, t3: 0.5, nc: 3.0, m: M_D0, gz: RC * GZ_HAD, leicht: false },
    Ferm { key: "b", anti: "b~", symbol: "b", q: -1.0 / 3.0, t3: -0.5, nc: 3.0, m: M_B0, gz: RB * GZ_HAD, leicht: false },
    Ferm { key: "t", anti: "t~", symbol: "t", q: 2.0 / 3.0, t3: 0.5, nc: 3.0, m: MT, gz: 0.0, leicht: false },
];
const F_TOP: usize = 11;

/// σ(e⁺e⁻ → f f̄) ohne Resonanzen: Born-Naeherung mit γ, Z und Interferenz; Z-Teil mit gemessenen Breiten
/// (Breit-Wigner mit s-abhaengiger Breite). Rueckgabe (γ-Teil inkl. Interferenz, Z-Teil) in nb.
pub fn sigma_ferm_teile(f: &Ferm, w: f64) -> (f64, f64) {
    let s = w * w;
    let thr = if f.leicht { glatt((w - 0.6) / 0.8) } else if f.m > 0.0 { schwelle(w, f.m) } else { 1.0 };
    if thr <= 0.0 { return (0.0, 0.0); }
    let k = if f.nc > 1.0 { 1.0 + alpha_s(w) / PI } else { 1.0 };
    let pt = sigma_punkt(w);
    let ve = -0.5 + 2.0 * SW2;
    let vf = f.t3 - 2.0 * f.q * SW2;
    let nenner = (s - MZ * MZ).powi(2) + s * s * GZ * GZ / (MZ * MZ);
    // κ = √2 G_F M_Z²/(4πα) ≈ 1/(4 sin²θ cos²θ) bei v_f = T₃ − 2Q sin²θ (PDG, Abschnitt Querschnittsformeln)
    let re_chi = s * (s - MZ * MZ) / (4.0 * SW2 * (1.0 - SW2) * nenner);
    let gamma = pt * f.nc * (f.q * f.q * k - 2.0 * f.q * ve * vf * re_chi);
    let z = 12.0 * PI * GZ_EE * f.gz * s / (MZ * MZ) / nenner * HC2_NB;
    (thr * gamma.max(0.0), thr * z)
}
pub fn sigma_ferm(f: &Ferm, w: f64) -> f64 { let (a, b) = sigma_ferm_teile(f, w); a + b }

/// Pseudo-Voigt-Profil (Thompson, Cox, Hastings 1987), normiert: Breit-Wigner (Γ) gefaltet mit Gauss (σ)
fn voigt(x: f64, sg: f64, gl: f64) -> f64 {
    let fg = 2.0 * sg * (2.0 * 2f64.ln()).sqrt();
    let fl = gl;
    let f = (fg.powi(5) + 2.69269 * fg.powi(4) * fl + 2.42843 * fg.powi(3) * fl * fl + 4.47163 * fg * fg * fl.powi(3)
        + 0.07842 * fg * fl.powi(4) + fl.powi(5)).powf(0.2);
    let r = fl / f;
    let eta = 1.36603 * r - 0.47719 * r * r + 0.11116 * r * r * r;
    let l = (f / (2.0 * PI)) / (x * x + f * f / 4.0);
    let g = (-4.0 * 2f64.ln() * x * x / (f * f)).exp() * 2.0 / f * (2f64.ln() / PI).sqrt();
    eta * l + (1.0 - eta) * g
}
/// σ(e⁺e⁻ → Resonanz, alle Zerfaelle) in nb. Schmale Resonanzen: Flaeche 6π²Γee/M² gefaltet mit der Strahlunschaerfe;
/// ρ: Breit-Wigner mit P-Wellen-Breite Γ(s) = Γ₀ (M/√s)(q/q₀)³ (Modell), nur bis 1,6 GeV.
pub fn sigma_reso(r: &Reso, w: f64) -> f64 {
    if r.schwelle > 0.0 && w <= r.schwelle { return 0.0; }
    if r.key == "rho0" {
        if w > 1.6 { return 0.0; }
        let q = (w * w / 4.0 - MPI * MPI).max(0.0).sqrt();
        let q0 = (r.m * r.m / 4.0 - MPI * MPI).sqrt();
        let gs = r.g * (r.m / w) * (q / q0).powi(3);
        let s = w * w;
        return 12.0 * PI * r.gee * gs / ((s - r.m * r.m).powi(2) + r.m * r.m * gs * gs) * HC2_NB;
    }
    let sg = UNSCHAERFE * r.m;
    if (w - r.m).abs() > (20.0 * r.g).max(6.0 * sg) { return 0.0; }
    6.0 * PI * PI * r.gee / (r.m * r.m) * HC2_NB * voigt(w - r.m, sg, r.g)
}
/// Anteil eines Zerfalls (Produktschluessel) an der Resonanz
fn reso_anteil(r: &Reso, a: &str, b: &str) -> f64 {
    for ch in r.zerf.split(';') {
        let (p, rest) = ch.split_once(':').unwrap();
        if rest == format!("{a},{b}") { return p.parse::<f64>().unwrap() / 100.0; }
    }
    0.0
}
const LEPTON_PAARE: [(&str, &str); 3] = [("e-", "e+"), ("mu-", "mu+"), ("tau-", "tau+")];
/// leptonischer Anteil einer Resonanz (ee + μμ + ττ)
fn reso_leptonisch(r: &Reso) -> f64 { LEPTON_PAARE.iter().map(|(a, b)| reso_anteil(r, a, b)).sum() }

/// σ(e⁺e⁻ → μ⁺μ⁻) gesamt (γ, Z, Interferenz und Resonanzen) in nb
pub fn sigma_mumu(w: f64) -> f64 {
    sigma_ferm(&FERMIONEN[1], w) + RESOS.iter().map(|r| sigma_reso(r, w) * reso_anteil(r, "mu-", "mu+")).sum::<f64>()
}
/// σ(e⁺e⁻ → Hadronen) in nb: Quarkpaare (u, d, s, c, b, t) mit γ und Z, dazu der hadronische Teil der Resonanzen
pub fn sigma_had(w: f64) -> f64 {
    FERMIONEN[6..].iter().map(|f| sigma_ferm(f, w)).sum::<f64>()
        + RESOS.iter().map(|r| sigma_reso(r, w) * (1.0 - reso_leptonisch(r))).sum::<f64>()
}
/// R = σ(e⁺e⁻ → Hadronen) / σ_Punkt(μ⁺μ⁻)
pub fn r_verhaeltnis(w: f64) -> f64 { sigma_had(w) / sigma_punkt(w) }

/// σ(e⁺e⁻ → γγ) nach Dirac, nur |cos θ| < 0,95 im Schwerpunktsystem (Winkelverteilung (1+x²)/(1−β²x²): Modell)
pub fn sigma_gg(w: f64) -> f64 {
    if w <= 2.0 * ME { return 0.0; }
    let g = w * w / (2.0 * ME * ME) - 1.0; // Lorentzfaktor des Positrons im Ruhesystem des Elektrons
    let r_e2 = (ALPHA * 0.197_326_980_4e-15 / ME).powi(2) * 1e37; // klassischer Elektronenradius² in nb (1 nb = 1e-37 m²)
    let w2 = (g * g - 1.0).sqrt();
    let dirac = PI * r_e2 / (g + 1.0) * ((g * g + 4.0 * g + 1.0) / (g * g - 1.0) * (g + w2).ln() - (g + 3.0) / w2);
    let b = (1.0 - 4.0 * ME * ME / (w * w)).sqrt();
    let stamm = |x: f64| -x / (b * b) + (1.0 + 1.0 / (b * b)) / (2.0 * b) * ((1.0 + b * x) / (1.0 - b * x)).ln();
    let anteil = (stamm(GG_COS) - stamm(-GG_COS)) / (stamm(1.0 - 1e-15) - stamm(-1.0 + 1e-15));
    dirac * anteil.clamp(0.0, 1.0)
}
/// Messpunkte linear zwischen den Stuetzstellen; Schwelle (β-linear) bis zum ersten Punkt; darueber ∝ ln(s/M²)/s
fn tabelle_ee(tab: &[(f64, f64)], w: f64, m2: f64) -> f64 {
    if w <= m2 { return 0.0; }
    let beta = |w: f64| (1.0 - (m2 / w).powi(2)).max(0.0).sqrt();
    let (w0, s0) = tab[0];
    if w < w0 { return s0 * beta(w) / beta(w0); }
    for k in 1..tab.len() {
        let (a, sa) = tab[k - 1];
        let (b, sb) = tab[k];
        if w <= b { return sa + (sb - sa) * (w - a) / (b - a); }
    }
    let (wl, sl) = *tab.last().unwrap();
    let mm = (m2 / 2.0).powi(2);
    sl * (wl / w).powi(2) * (w * w / mm).ln() / (wl * wl / mm).ln()
}
/// σ(e⁺e⁻ → W⁺W⁻) in nb: LEP-Messwerte (ALEPH, DELPHI, L3, OPAL kombiniert, gerundet), W auf der Massenschale
pub fn sigma_ww(w: f64) -> f64 {
    const T: [(f64, f64); 10] = [(161.3, 3.69), (172.1, 12.0), (182.7, 15.9), (188.6, 16.1), (191.6, 16.4), (195.5, 16.9),
        (199.5, 16.8), (201.6, 16.9), (204.9, 17.2), (206.6, 17.1)];
    tabelle_ee(&T, w, 2.0 * MW) * 1e-3
}
/// σ(e⁺e⁻ → ZZ) in nb (LEP, kombiniert, gerundet)
pub fn sigma_zz(w: f64) -> f64 {
    const T: [(f64, f64); 8] = [(182.7, 0.25), (188.6, 0.66), (191.6, 0.77), (195.5, 0.90), (199.5, 0.99), (201.6, 1.01), (204.9, 0.98), (206.6, 1.00)];
    tabelle_ee(&T, w, 2.0 * MZ) * 1e-3
}
/// σ(e⁺e⁻ → ZH) in nb, Born-Formel: G_F² M_Z⁴ (v_e²+a_e²) √λ (λ + 12 M_Z²/s) / (96π s (1 − M_Z²/s)²)
pub fn sigma_zh(w: f64) -> f64 {
    if w <= MZ + MH { return 0.0; }
    let s = w * w;
    let l = (1.0 - (MH + MZ).powi(2) / s) * (1.0 - (MH - MZ).powi(2) / s);
    let ve = -1.0 + 4.0 * SW2;
    GF * GF * MZ.powi(4) / (96.0 * PI * s) * (ve * ve + 1.0) * l.sqrt() * (l + 12.0 * MZ * MZ / s) / (1.0 - MZ * MZ / s).powi(2) * HC2_NB
}

// ---------------------------------------------------------------- Wirkungsquerschnitte pp und pp̄ (nb)
/// totaler Wirkungsquerschnitt (PDG-Fit nach COMPETE/HPR1R2): Z + B ln²(s/s_M) + Y₁(s_M/s)^η₁ ∓ Y₂(s_M/s)^η₂.
/// Unter √s = 5 GeV eingefroren (Modell).
pub fn sigma_pp_tot(w: f64, anti: bool) -> f64 {
    let w = w.max(5.0);
    let s = w * w;
    let sm = (2.0 * MP + 2.1206f64).powi(2);
    let (z, b, y1, y2, e1, e2) = (34.41, 0.2720, 13.07, 7.394, 0.4473, 0.5486);
    let l = (s / sm).ln();
    let v = z + b * l * l + y1 * (sm / s).powf(e1) + if anti { y2 } else { -y2 } * (sm / s).powf(e2);
    v * 1e6
}
/// elastischer Anteil σ_el/σ_tot (Modell, an Messungen von ISR, SppS, Tevatron, TOTEM angepasst: 0,175 … 0,28)
pub fn elastisch_anteil(w: f64) -> f64 {
    let x = ((w.ln() - 50f64.ln()) / (13000f64.ln() - 50f64.ln())).max(0.0);
    0.175 + 0.105 * x.powf(1.5)
}
/// Interpolation log-log zwischen Messwerten; unterhalb des ersten Werts Schwellenabfall ((1 − M/√s)/(1 − M/√s₀))^p
fn tabelle_pp(tab: &[(f64, f64)], w: f64, m_thr: f64, p: f64) -> f64 {
    if w <= m_thr { return 0.0; }
    let (w0, s0) = tab[0];
    if w < w0 { return s0 * ((1.0 - m_thr / w) / (1.0 - m_thr / w0)).powf(p); }
    for k in 1..tab.len() {
        let (a, sa) = tab[k - 1];
        let (b, sb) = tab[k];
        if w <= b { return (sa.ln() + (sb.ln() - sa.ln()) * (w.ln() - a.ln()) / (b.ln() - a.ln())).exp(); }
    }
    tab.last().unwrap().1
}
/// Faktor fuer Prozesse aus Quark und Antiquark in pp (statt pp̄) unter 7 TeV: Antiquarks nur aus dem See (Modell)
fn qqbar_faktor(w: f64, anti: bool) -> f64 {
    if anti { 1.0 } else { (0.35 + 0.65 * ((w / 200.0).ln() / (7000f64 / 200.0).ln())).clamp(0.2, 1.0) }
}
// σ·B pro Leptonart, gemessen: UA2 (630 GeV, pp̄), CDF (1,8/1,96 TeV, pp̄), ATLAS/CMS (7/8/13/13,6 TeV, pp); 14 TeV extrapoliert
const PP_W: [(f64, f64); 8] = [(630.0, 0.63), (1800.0, 2.38), (1960.0, 2.75), (7000.0, 10.46), (8000.0, 12.2), (13000.0, 20.6), (13600.0, 21.4), (14000.0, 21.9)];
const PP_Z: [(f64, f64); 8] = [(630.0, 0.072), (1800.0, 0.248), (1960.0, 0.256), (7000.0, 0.937), (8000.0, 1.12), (13000.0, 1.981), (13600.0, 2.09), (14000.0, 2.15)];
// σ(tt̄) Tevatron/LHC (Messung bzw. NNLO-Rechnung, mit Messung vertraeglich), σ(H) LHC Higgs WG (Rechnung), in nb
const PP_TT: [(f64, f64); 6] = [(1960.0, 0.0076), (7000.0, 0.177), (8000.0, 0.253), (13000.0, 0.832), (13600.0, 0.924), (14000.0, 0.985)];
const PP_H: [(f64, f64); 6] = [(1960.0, 0.0011), (7000.0, 0.0175), (8000.0, 0.0223), (13000.0, 0.0551), (13600.0, 0.0598), (14000.0, 0.0617)];
const B_WLNU: f64 = 0.1086;
const B_ZLL: f64 = 0.033_632;
/// Potenzgesetz fuer Quarkonia und Drell-Yan (Groessenordnung aus LHC- und Festtarget-Messungen: Modell)
fn potenz(w: f64, sigma13: f64, m: f64, ex: f64) -> f64 {
    if w <= m + 2.2 { return 0.0; }
    sigma13 * (w / 13000.0).powf(ex) * ((1.0 - (m + 2.0) / w) / (1.0 - (m + 2.0) / 13000.0)).powi(4)
}

// ---------------------------------------------------------------- Quellen
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Quelle {
    GammaGamma, Ferm(u8), Reso(u8), WW, ZZ, ZH,
    Elastisch, Weich, Vernichtung, Wp, Wm, Zpp, DrellYan, ResoPP(u8), TT, Hpp,
}
impl Quelle {
    pub fn name(&self) -> String {
        match *self {
            Quelle::GammaGamma => "e⁺e⁻ → γγ".into(),
            Quelle::Ferm(i) => format!("e⁺e⁻ → {} (γ*/Z)", paar_sym(&FERMIONEN[i as usize])),
            Quelle::Reso(i) => format!("e⁺e⁻ → {}", RESOS[i as usize].symbol),
            Quelle::WW => "e⁺e⁻ → W⁺W⁻".into(),
            Quelle::ZZ => "e⁺e⁻ → ZZ".into(),
            Quelle::ZH => "e⁺e⁻ → ZH".into(),
            Quelle::Elastisch => "elastisch".into(),
            Quelle::Weich => "weicher Stoß".into(),
            Quelle::Vernichtung => "p p̄ zerstrahlen".into(),
            Quelle::Wp => "W⁺ + X".into(),
            Quelle::Wm => "W⁻ + X".into(),
            Quelle::Zpp => "Z + X".into(),
            Quelle::DrellYan => "γ* → ℓ⁺ℓ⁻ + X".into(),
            Quelle::ResoPP(i) => format!("{} + X", RESOS[i as usize].symbol),
            Quelle::TT => "t t̄ + X".into(),
            Quelle::Hpp => "H + X".into(),
        }
    }
    pub fn herkunft(&self) -> &'static str {
        match *self {
            Quelle::GammaGamma => "Gesetz (Dirac); Winkelverteilung Modell; nur |cos θ| < 0,95",
            Quelle::Ferm(_) => "Gesetz (Born, γ und Z); Z-Breiten gemessen (PDG)",
            Quelle::Reso(_) => "Gemessen (PDG: M, Γ, Γee); Strahlunschärfe Modell",
            Quelle::WW | Quelle::ZZ => "Gemessen (LEP)",
            Quelle::ZH => "Gesetz (Born)",
            Quelle::Elastisch | Quelle::Weich => "Fit an Messdaten (PDG); Teilchenerzeugung Modell",
            Quelle::Vernichtung => "Modell",
            Quelle::Wp | Quelle::Wm | Quelle::Zpp => "Gemessen (UA2, CDF, ATLAS, CMS); Interpolation Modell",
            Quelle::TT | Quelle::Hpp => "Gemessen bzw. Rechnung (Tevatron, LHC); Interpolation Modell",
            Quelle::DrellYan | Quelle::ResoPP(_) => "Modell (Größenordnung aus Messungen)",
        }
    }
    /// seltene (harte) Quelle, die die Anreicherung bevorzugt
    pub fn hart(&self) -> bool {
        !matches!(*self, Quelle::GammaGamma | Quelle::Elastisch | Quelle::Weich | Quelle::Vernichtung)
    }
}
fn paar_sym(f: &Ferm) -> String {
    match f.key { "e-" => "e⁺e⁻".into(), "mu-" => "μ⁺μ⁻".into(), "tau-" => "τ⁺τ⁻".into(), _ => format!("{} {}\u{304}", f.symbol, f.symbol) }
}

/// Liste aller Quellen mit σ (nb) fuer eine Maschine (0 e⁺e⁻, 1 pp, 2 pp̄) bei der Schwerpunktsenergie w
pub fn quellen(maschine: u32, w: f64) -> Vec<(Quelle, f64)> {
    let mut v = Vec::new();
    if maschine == 0 {
        v.push((Quelle::GammaGamma, sigma_gg(w)));
        for (i, f) in FERMIONEN.iter().enumerate() { v.push((Quelle::Ferm(i as u8), sigma_ferm(f, w))); }
        for (i, r) in RESOS.iter().enumerate() { v.push((Quelle::Reso(i as u8), sigma_reso(r, w))); }
        v.push((Quelle::WW, sigma_ww(w)));
        v.push((Quelle::ZZ, sigma_zz(w)));
        v.push((Quelle::ZH, sigma_zh(w)));
    } else {
        let anti = maschine == 2;
        if w <= 2.0 * MP { return v; }
        let tot = sigma_pp_tot(w, anti);
        let el_roh = tot * elastisch_anteil(w);
        let inel_roh = tot - el_roh;
        let schw = 2.0 * MP + MPI0;
        let f_inel = glatt((w - schw) / 1.0);
        let (mut inel, mut ann) = (inel_roh * f_inel, 0.0);
        if anti {
            let fa = (2.0 / w).min(1.0);
            ann = inel_roh * fa;
            inel = inel_roh * (1.0 - fa) * f_inel;
        }
        let el = tot - inel - ann;
        let qf = qqbar_faktor(w, anti);
        let fw = if anti { 0.5 } else { 0.58 }; // Anteil W⁺ (Modell)
        let sw = tabelle_pp(&PP_W, w, MW + 2.2, 6.0) / B_WLNU * qf;
        let mut hart = vec![
            (Quelle::Wp, sw * fw), (Quelle::Wm, sw * (1.0 - fw)),
            (Quelle::Zpp, tabelle_pp(&PP_Z, w, MZ + 2.2, 6.0) / B_ZLL * qf),
            (Quelle::DrellYan, 2.0 * potenz(w, 5.0, 4.0, 0.5) * qf),
            (Quelle::ResoPP(R_JPSI as u8), potenz(w, 4.0e4, RESOS[R_JPSI].m, 0.7)),
            (Quelle::ResoPP(4), potenz(w, 0.6e4, RESOS[4].m, 0.7)),
            (Quelle::ResoPP(5), potenz(w, 1.0e3, RESOS[5].m, 0.8)),
            (Quelle::ResoPP(6), potenz(w, 3.3e2, RESOS[6].m, 0.8)),
            (Quelle::ResoPP(7), potenz(w, 1.5e2, RESOS[7].m, 0.8)),
            (Quelle::TT, tabelle_pp(&PP_TT, w, 2.0 * MT + 2.2, 6.0) * if anti { 1.0 } else { qf.max(0.6) }),
            (Quelle::Hpp, tabelle_pp(&PP_H, w, MH + 2.2, 6.0)),
        ];
        let summe: f64 = hart.iter().map(|x| x.1).sum();
        v.push((Quelle::Elastisch, el));
        v.push((Quelle::Weich, (inel - summe).max(0.0)));
        if anti { v.push((Quelle::Vernichtung, ann)); }
        v.append(&mut hart);
    }
    v
}
/// fester Strahl (Energie e_strahl, gesamt) auf ruhendes Ziel gleicher Masse m: √s = √(2Em + 2m²)
pub fn sqrts_fest(e_strahl: f64, m: f64) -> f64 { (2.0 * e_strahl * m + 2.0 * m * m).sqrt() }
/// noetige Strahlenergie fuer ein gegebenes √s am festen Ziel: E = (s − 2m²)/(2m)
pub fn energie_fest(w: f64, m: f64) -> f64 { (w * w - 2.0 * m * m) / (2.0 * m) }
pub fn masse_strahl(maschine: u32) -> f64 { if maschine == 0 { ME } else { MP } }

// ---------------------------------------------------------------- Ereignis
#[derive(Clone, Debug)]
pub struct Teil {
    pub sorte: Sorte,
    pub m: f64,
    pub q3: i32,
    /// Viererimpuls im Laborsystem ohne Magnetfeld (fuer die Erhaltungssaetze)
    pub p: V4,
    pub mutter: i32,
    pub kinder: Vec<u32>,
    /// gezogene Zerfallsstrecke in m (unendlich = stabil); fuer die Pruefung gespeichert, auch wenn der Zerfall ausserhalb laege
    pub weg: f64,
    pub virt: bool,
    /// Vektorresonanz aus e⁺e⁻ (Winkelverteilung der Zweikoerperzerfaelle)
    pub vektor: bool,
    // ---- Anzeige ----
    pub start: [f64; 3],
    /// Drehung des Impulses um die Strahlachse durch das Magnetfeld (Summe ueber die Vorfahren)
    pub dreh: f64,
    /// 0 verlaesst den Detektor, 1 zerfaellt, 2 im Kalorimeter absorbiert, 3 kringelt (eine Runde), 4 unsichtbar, 5 virtuell/sofort
    pub ende: u8,
    /// 0 unsichtbar, 1 elektromagnetisch, 2 Myon, 3 Hadron, 4 virtuell/kurzlebig
    pub klasse: u8,
    pub pkt0: u32,
    pub pktn: u32,
    pub turm: i32,
    pub laenge: f64,
}
impl Teil {
    pub fn final_(&self) -> bool { !self.virt && self.kinder.is_empty() }
}
#[derive(Clone, Debug, Default)]
pub struct Ereignis {
    pub teile: Vec<Teil>,
    /// Viererimpuls des Anfangszustands (Labor)
    pub anfang: V4,
    pub q3_anfang: i32,
    pub b3_anfang: i32,
    pub w: f64,
    pub quelle: Option<Quelle>,
    pub endzustand: String,
    pub quelle_name: String,
    pub gleichung: String,
    pub punkte: Vec<f32>,
    pub ecal: Vec<f64>,
    pub hcal: Vec<f64>,
    pub met: (f64, f64),
    pub hadronen: usize,
    pub neu: u32,
}

/// Entdeckungen (Bitmaske): 0 J/ψ, 1 τ, 2 Υ, 3 Z, 4 W, 5 W-Paar, 6 Top, 7 Higgs
pub const ENTDECKUNGEN: [&str; 8] = ["jpsi", "tau", "ups", "z", "w", "ww", "top", "higgs"];

pub struct RPunkt { pub w: f64, pub n_had: u64, pub n_mumu: u64 }

pub struct Beschleuniger {
    rng: Zufall,
    pub maschine: u32,
    pub fest: bool,
    /// eingestellte Energie: √s (Collider) bzw. Strahlenergie (fester Strahl), GeV
    pub energie: f64,
    pub w: f64,
    pub anreichern: bool,
    pub erzwungen: Option<Quelle>,
    pub ev: Ereignis,
    pub n: u64,
    pub lumi: f64,
    pub endzustaende: Vec<(String, u64)>,
    pub quellen_zahl: Vec<(String, u64)>,
    pub hist: [Vec<u32>; 4],
    pub r_punkte: Vec<RPunkt>,
    pub entdeckt: u32,
    pub kurve_x: Vec<f64>,
    pub kurve_y: Vec<f64>,
    pub export: Vec<f64>,
    cache: (u32, f64, Vec<(Quelle, f64)>),
}

impl Beschleuniger {
    pub fn neu(start: u64) -> Self {
        let mut b = Beschleuniger {
            rng: Zufall::neu(start), maschine: 0, fest: false, energie: 10.0, w: 10.0, anreichern: false, erzwungen: None,
            ev: Ereignis::default(), n: 0, lumi: 0.0, endzustaende: vec![], quellen_zahl: vec![],
            hist: [vec![0; HIST_N], vec![0; HIST_N], vec![0; HIST_N], vec![0; HIST_N]], r_punkte: vec![], entdeckt: 0,
            kurve_x: vec![], kurve_y: vec![], export: vec![], cache: (99, -1.0, vec![]),
        };
        b.einstellen(0, 10.0, false);
        b
    }
    pub fn startwert(&mut self, s: u64) { self.rng = Zufall::neu(s); }
    /// Maschine (0 e⁺e⁻, 1 pp, 2 pp̄), Energie (√s bzw. Strahlenergie bei festem Strahl) in GeV; Rueckgabe √s
    pub fn einstellen(&mut self, maschine: u32, energie: f64, fest: bool) -> f64 {
        self.maschine = maschine.min(2);
        self.fest = fest;
        let m = masse_strahl(self.maschine);
        let wmin = 2.0 * m * (1.0 + 1e-9);
        let e = energie.clamp(1e-3, 1e5);
        self.energie = e;
        self.w = if fest { sqrts_fest(e.max(m), m).max(wmin) } else { e.max(wmin) };
        self.w
    }
    pub fn quellen_jetzt(&mut self) -> &Vec<(Quelle, f64)> {
        if self.cache.0 != self.maschine || self.cache.1 != self.w {
            self.cache = (self.maschine, self.w, quellen(self.maschine, self.w));
        }
        &self.cache.2
    }
    pub fn sigma_tot(&mut self) -> f64 { self.quellen_jetzt().iter().map(|q| q.1).sum() }
    pub fn leeren(&mut self) {
        self.n = 0; self.lumi = 0.0; self.endzustaende.clear(); self.quellen_zahl.clear();
        for h in self.hist.iter_mut() { h.iter_mut().for_each(|x| *x = 0); }
        self.r_punkte.clear();
    }

    /// Ein Ereignis erzeugen (liegt danach in self.ev); Rueckgabe false, wenn bei dieser Energie nichts geschehen kann
    pub fn stoss(&mut self) -> bool {
        let ql = self.quellen_jetzt().clone();
        let tot: f64 = ql.iter().map(|q| q.1).sum();
        if !(tot > 0.0) { self.ev = Ereignis::default(); return false; }
        let mut ev = None;
        for _ in 0..30 {
            let q = if let Some(q) = self.erzwungen { q } else {
                let gew: Vec<f64> = ql.iter().map(|(q, s)| if self.anreichern { if q.hart() && *s > 0.0 { 1.0 } else { 0.0 } } else { *s }).collect();
                let gew = if gew.iter().sum::<f64>() > 0.0 { gew } else { ql.iter().map(|q| q.1).collect() };
                ql[self.rng.wahl(&gew)].0
            };
            if let Some(e) = self.erzeuge(q) { ev = Some(e); break; }
        }
        let Some(mut ev) = ev else { self.ev = Ereignis::default(); return false; };
        self.n += 1;
        if !self.anreichern && self.erzwungen.is_none() { self.lumi += 1.0 / tot; }
        self.statistik(&mut ev);
        self.ev = ev;
        true
    }

    // ---- Aufbau eines Ereignisses ----
    fn teil(&mut self, ev: &mut Ereignis, sorte: Sorte, m: f64, p: V4, mutter: i32) -> usize {
        let mut sorte = sorte;
        if let Sorte::Kat(i) = sorte {
            let k = teilchen::get(i).key.as_str();
            if k == "K0" || k == "K0~" { sorte = kat(if self.rng.gleich() < 0.5 { "K_S" } else { "K_L" }); }
        }
        let virt = matches!(sorte, Sorte::Virt(_)) || sorte.parton();
        ev.teile.push(Teil {
            sorte, m, q3: sorte.q3(), p, mutter, kinder: vec![], weg: f64::INFINITY, virt, vektor: false,
            start: [0.0; 3], dreh: 0.0, ende: 5, klasse: 4, pkt0: 0, pktn: 0, turm: -1, laenge: 0.0,
        });
        let i = ev.teile.len() - 1;
        if mutter >= 0 { ev.teile[mutter as usize].kinder.push(i as u32); }
        i
    }
    /// Teilchen mit Ruhesystem-Impuls q (im System sys der Masse msys) anlegen
    fn teil_r(&mut self, ev: &mut Ereignis, s: Sorte, m: f64, q: V4, sys: &V4, msys: f64, mutter: i32) -> usize {
        let p = q.aus_ruhe(sys, msys);
        self.teil(ev, s, m, p, mutter)
    }

    fn erzeuge(&mut self, q: Quelle) -> Option<Ereignis> {
        let m_strahl = masse_strahl(self.maschine);
        let mut w = self.w;
        // schmale Resonanz: Masse nach Breit-Wigner (die Strahlunschaerfe ist breiter als Γ)
        if let Quelle::Reso(i) = q {
            let r = &RESOS[i as usize];
            if !r.breit {
                let mut x;
                loop { x = r.m + r.g / 2.0 * (PI * (self.rng.gleich() - 0.5)).tan(); if (x - r.m).abs() < 10.0 * r.g { break; } }
                w = x;
            }
        }
        let mut ev = Ereignis { w, quelle: Some(q), ..Default::default() };
        let cm = V4::neu(w, 0.0, 0.0, 0.0);
        ev.q3_anfang = match self.maschine { 1 => 6, _ => 0 };
        ev.b3_anfang = match self.maschine { 1 => 6, _ => 0 };
        let ok = match q {
            Quelle::GammaGamma => self.q_gg(&mut ev, w),
            Quelle::Ferm(i) => self.q_ferm(&mut ev, i as usize, w),
            Quelle::Reso(i) => {
                let r = &RESOS[i as usize];
                let s = if r.kat { kat(r.key) } else { Sorte::Res(i) };
                let k = self.teil(&mut ev, s, w, cm, -1);
                ev.teile[k].vektor = true;
                true
            }
            Quelle::WW => self.q_paar(&mut ev, w, kat("W+"), kat("W-"), MW, GW, MW, GW, 0),
            Quelle::ZZ => self.q_paar(&mut ev, w, kat("Z"), kat("Z"), MZ, GZ, MZ, GZ, 1),
            Quelle::ZH => self.q_paar(&mut ev, w, kat("Z"), kat("H"), MZ, GZ, MH, GH, 2),
            Quelle::Elastisch => self.q_elastisch(&mut ev, w),
            Quelle::Weich => self.q_weich(&mut ev, w, cm),
            Quelle::Vernichtung => self.q_vernichtung(&mut ev, w, cm),
            _ => self.q_hart(&mut ev, q, w),
        };
        if !ok { return None; }
        // Laborsystem: fester Strahl -> alles laeuft mit dem Schwerpunkt nach vorn (+z)
        if self.fest {
            let e_lab = self.energie.max(m_strahl);
            let p_lab = (e_lab * e_lab - m_strahl * m_strahl).max(0.0).sqrt();
            let sys = V4::neu((e_lab + m_strahl) / self.w * w, 0.0, 0.0, p_lab / self.w * w);
            for t in ev.teile.iter_mut() { t.p = t.p.aus_ruhe(&sys, w); }
            ev.anfang = cm.aus_ruhe(&sys, w);
        } else {
            ev.anfang = cm;
        }
        if !self.verfolgen(&mut ev) { return None; }
        Some(ev)
    }

    fn q_gg(&mut self, ev: &mut Ereignis, w: f64) -> bool {
        let b = (1.0 - 4.0 * ME * ME / (w * w)).max(0.0).sqrt();
        let fmax = (1.0 + GG_COS * GG_COS) / (1.0 - b * b * GG_COS * GG_COS);
        let c = loop {
            let c = GG_COS * (2.0 * self.rng.gleich() - 1.0);
            if self.rng.gleich() * fmax < (1.0 + c * c) / (1.0 - b * b * c * c) { break c; }
        };
        let d = richtung_cos(c, &mut self.rng);
        let h = w / 2.0;
        let g = kat("gamma");
        self.teil(ev, g, 0.0, V4::neu(h, h * d[0], h * d[1], h * d[2]), -1);
        self.teil(ev, g, 0.0, V4::neu(h, -h * d[0], -h * d[1], -h * d[2]), -1);
        true
    }
    /// e⁺e⁻ → γ*/Z → f f̄, Winkelverteilung 1 + cos²θ + (1 − β²) sin²θ (Gesetz, ohne Vorwaerts-Rueckwaerts-Asymmetrie)
    fn q_ferm(&mut self, ev: &mut Ereignis, i: usize, w: f64) -> bool {
        let f = &FERMIONEN[i];
        let (sg, sz) = sigma_ferm_teile(f, w);
        let virt = if self.rng.gleich() * (sg + sz) < sz { Sorte::Virt(1) } else { Sorte::Virt(0) };
        let cm = V4::neu(w, 0.0, 0.0, 0.0);
        let v = self.teil(ev, virt, w, cm, -1);
        let (sa, sb) = (kat(f.key), kat(f.anti));
        let (ma, mb) = (sa.masse(), sb.masse());
        if w <= ma + mb { return false; }
        let q = q_zwei(w, ma, mb);
        let beta2 = (q / (q * q + ma * ma).sqrt()).powi(2);
        let c = loop {
            let c: f64 = 2.0 * self.rng.gleich() - 1.0;
            if self.rng.gleich() * 2.0 < 1.0 + c * c + (1.0 - beta2) * (1.0 - c * c) { break c; }
        };
        let d = richtung_cos(c, &mut self.rng);
        let pa = V4::auf_schale(ma, q * d[0], q * d[1], q * d[2]);
        let pb = V4::auf_schale(mb, -q * d[0], -q * d[1], -q * d[2]);
        let a = self.teil(ev, sa, ma, pa, v as i32);
        let b = self.teil(ev, sb, mb, pb, v as i32);
        if sa.parton() && i != F_TOP {
            if !self.saite_paar(ev, a, b) { return false; }
        }
        true
    }
    /// Bosonpaar (WW, ZZ, ZH) mit Breit-Wigner-Massen; Winkelverteilung: WW vorwaerts (Modell), ZH λ² sin²θ + 8M_Z²/s (Gesetz)
    fn q_paar(&mut self, ev: &mut Ereignis, w: f64, s1: Sorte, s2: Sorte, m1: f64, g1: f64, m2: f64, g2: f64, art: u8) -> bool {
        let mut a = 0.0;
        let mut b = 0.0;
        let mut ok = false;
        for _ in 0..200 {
            a = self.bw(m1, g1, 10.0 * g1);
            b = self.bw(m2, g2, 10.0 * g2);
            if a + b < w - 1e-3 { ok = true; break; }
        }
        if !ok { return false; }
        let q = q_zwei(w, a, b);
        let s = w * w;
        let l = (1.0 - (a + b).powi(2) / s) * (1.0 - (a - b).powi(2) / s);
        let c = loop {
            let c: f64 = 2.0 * self.rng.gleich() - 1.0;
            let (f, fmax) = match art {
                0 => ((1.0 + c).powi(2) + 0.3, 4.3),
                2 => (l * l * (1.0 - c * c) + 8.0 * MZ * MZ / s, l * l + 8.0 * MZ * MZ / s),
                _ => (1.0, 1.0),
            };
            if self.rng.gleich() * fmax < f { break c; }
        };
        let d = richtung_cos(c, &mut self.rng);
        self.teil(ev, s1, a, V4::auf_schale(a, q * d[0], q * d[1], q * d[2]), -1);
        self.teil(ev, s2, b, V4::auf_schale(b, -q * d[0], -q * d[1], -q * d[2]), -1);
        true
    }
    /// Masse nach Breit-Wigner (Cauchy), abgeschnitten bei ±fenster
    fn bw(&mut self, m: f64, g: f64, fenster: f64) -> f64 {
        loop {
            let x = m + g / 2.0 * (PI * (self.rng.gleich() - 0.5)).tan();
            if (x - m).abs() < fenster && x > 0.0 { return x; }
        }
    }
    fn q_elastisch(&mut self, ev: &mut Ereignis, w: f64) -> bool {
        let s = w * w;
        let b = 11.0 + 0.55 * s.ln(); // Steigung des Beugungskegels in GeV⁻² (Modell)
        let q = q_zwei(w, MP, MP);
        let t = self.rng.expo(1.0 / b);
        let c = (1.0 - t / (2.0 * q * q)).max(-1.0);
        let d = richtung_cos(c, &mut self.rng);
        let (a, bb) = if self.maschine == 2 { (kat("p"), kat("p~")) } else { (kat("p"), kat("p")) };
        self.teil(ev, a, MP, V4::auf_schale(MP, q * d[0], q * d[1], q * d[2]), -1);
        self.teil(ev, bb, MP, V4::auf_schale(MP, -q * d[0], -q * d[1], -q * d[2]), -1);
        true
    }
    /// weicher inelastischer Stoss: zwei fuehrende Baryonen, dazwischen eine Saite aus Mesonen (Modell)
    fn q_weich(&mut self, ev: &mut Ereignis, w: f64, sys: V4) -> bool {
        let q_ziel = if self.maschine == 2 { 0 } else { 2 };
        self.rest(ev, w, sys, q_ziel, -1, true)
    }
    fn q_vernichtung(&mut self, ev: &mut Ereignis, w: f64, sys: V4) -> bool {
        let n = self.zahl_ee(w);
        let (fa, fe) = if self.rng.gleich() < 0.5 { ('u', 'u') } else { ('d', 'd') };
        let d = richtung(&mut self.rng);
        self.saite(ev, fa, fe, sys, w, d, -1, n, None).is_some()
    }
    /// harte Prozesse in pp/pp̄: System X (Masse, Rapiditaet, p_T: Modell), Rest der Protonen als Saite mit fuehrenden Baryonen
    fn q_hart(&mut self, ev: &mut Ereignis, q: Quelle, w: f64) -> bool {
        let anti = self.maschine == 2;
        for versuch in 0..40 {
            let (m, ptb) = match q {
                Quelle::Wp | Quelle::Wm => (self.bw(MW, GW, 30.0), 6.0),
                Quelle::Zpp => { let mut m; loop { m = self.bw(MZ, GZ, 25.0); if (66.0..116.0).contains(&m) { break; } } (m, 6.0) }
                Quelle::DrellYan => { let u = self.rng.gleich(); let (a, b) = (4.0f64, 60.0f64); (1.0 / (1.0 / (a * a) - u * (1.0 / (a * a) - 1.0 / (b * b))).sqrt(), 4.0) }
                Quelle::ResoPP(i) => { let r = &RESOS[i as usize]; (r.m, if i <= 4 { 3.0 } else { 5.0 }) }
                Quelle::TT => (2.0 * MT + self.rng.expo(90.0) + 1e-3, 30.0),
                Quelle::Hpp => (self.bw(MH, GH, 0.05), 15.0),
                _ => return false,
            };
            let red = if versuch > 20 { 0.0 } else { 1.0 };
            let ymax = (w / m).ln() - 0.3;
            if ymax <= 0.0 { return false; }
            let sy = 0.5 * (w / m).ln().max(0.1) * red;
            let y = (sy * self.rng.normal()).clamp(-ymax, ymax);
            let pt = ptb * red * (-2.0 * self.rng.gleich_pos().ln()).sqrt();
            let phi = self.rng.winkel();
            let mt = (m * m + pt * pt).sqrt();
            let ph = V4::neu(mt * y.cosh(), pt * phi.cos(), pt * phi.sin(), mt * y.sinh());
            let rest = V4::neu(w, 0.0, 0.0, 0.0).minus(&ph);
            let mr2 = rest.m2();
            if rest.e <= 0.0 || mr2 <= (2.0 * MP + 0.3).powi(2) { continue; }
            let mr = mr2.sqrt();
            let start = ev.teile.len();
            let q_hart = match q { Quelle::Wp => 1, Quelle::Wm => -1, _ => 0 };
            match q {
                Quelle::Wp => { self.teil(ev, kat("W+"), m, ph, -1); }
                Quelle::Wm => { self.teil(ev, kat("W-"), m, ph, -1); }
                Quelle::Zpp => { self.teil(ev, kat("Z"), m, ph, -1); }
                Quelle::Hpp => { self.teil(ev, kat("H"), m, ph, -1); }
                Quelle::ResoPP(i) => { let r = &RESOS[i as usize]; let s = if r.kat { kat(r.key) } else { Sorte::Res(i) }; self.teil(ev, s, m, ph, -1); }
                Quelle::DrellYan => {
                    let v = self.teil(ev, Sorte::Virt(0), m, ph, -1);
                    let (a, b) = if self.rng.gleich() < 0.5 { ("e-", "e+") } else { ("mu-", "mu+") };
                    let (sa, sb) = (kat(a), kat(b));
                    let ml = sa.masse();
                    let qq = q_zwei(m, ml, ml);
                    let c = loop { let c: f64 = 2.0 * self.rng.gleich() - 1.0; if self.rng.gleich() * 2.0 < 1.0 + c * c { break c; } };
                    let d = richtung_cos(c, &mut self.rng);
                    self.teil_r(ev, sa, ml, V4::auf_schale(ml, qq * d[0], qq * d[1], qq * d[2]), &ph, m, v as i32);
                    self.teil_r(ev, sb, ml, V4::auf_schale(ml, -qq * d[0], -qq * d[1], -qq * d[2]), &ph, m, v as i32);
                }
                Quelle::TT => {
                    let qq = q_zwei(m, MT, MT);
                    let d = richtung(&mut self.rng);
                    self.teil_r(ev, kat("t"), MT, V4::auf_schale(MT, qq * d[0], qq * d[1], qq * d[2]), &ph, m, -1);
                    self.teil_r(ev, kat("t~"), MT, V4::auf_schale(MT, -qq * d[0], -qq * d[1], -qq * d[2]), &ph, m, -1);
                }
                _ => {}
            }
            let q_ziel = if anti { 0 } else { 2 } - q_hart;
            if self.rest(ev, mr, rest, q_ziel, -1, true) { return true; }
            ev.teile.truncate(start);
        }
        false
    }
    /// Rest der Protonen: zwei fuehrende Baryonen (Ladung so gewaehlt, dass die Gesamtladung q_ziel in e stimmt) und eine Saite
    fn rest(&mut self, ev: &mut Ereignis, w: f64, sys: V4, q_ziel: i32, mutter: i32, fuehrend: bool) -> bool {
        let anti = self.maschine == 2;
        let _ = fuehrend;
        for _ in 0..50 {
            let a = if self.rng.gleich() < 0.6 { "p" } else { "n" };
            let b = if anti { if self.rng.gleich() < 0.6 { "p~" } else { "n~" } } else if self.rng.gleich() < 0.6 { "p" } else { "n" };
            let qa = (kat(a).q3() + kat(b).q3()) / 3;
            let c = q_ziel - qa;
            if !(-1..=1).contains(&c) { continue; }
            let (fa, fe) = match c { 1 => ('u', 'd'), -1 => ('d', 'u'), _ => if self.rng.gleich() < 0.5 { ('u', 'u') } else { ('d', 'd') } };
            let n = self.zahl_pp(w);
            if self.saite(ev, fa, fe, sys, w, [0.0, 0.0, 1.0], mutter, n, Some((kat(a), kat(b)))).is_some() { return true; }
        }
        false
    }
    /// mittlere Zahl der Mesonen einer e⁺e⁻-Saite (Fit an gemessene geladene Multiplizitaeten: Modell)
    fn zahl_ee(&mut self, w: f64) -> usize {
        let l = (w * w).max(1.0).ln();
        let nch = 2.19 + 0.435 * l + 0.18 * l * l;
        self.poisson(nch * 1.25).max(2)
    }
    /// Mesonen im weichen pp-Stoss: dN_ch/dη(0) = 0,75 s^0,105 (Fit an ALICE/CMS), Plateau bis Y_Strahl − 1 (Modell)
    fn zahl_pp(&mut self, w: f64) -> usize {
        if w < 2.0 * MP + 0.3 { return 0; }
        let dn = 0.75 * (w * w).powf(0.105);
        let yb = (w / (2.0 * MP)).acosh();
        let nch = dn * 2.0 * (yb - 1.0).max(0.3) * 0.7;
        self.poisson(nch * 1.3)
    }
    fn poisson(&mut self, m: f64) -> usize {
        if m > 30.0 { return (m + m.sqrt() * self.rng.normal()).round().max(0.0) as usize; }
        let l = (-m).exp();
        let (mut k, mut p) = (0, 1.0);
        loop { p *= self.rng.gleich(); if p <= l { return k; } k += 1; }
    }

    /// Partonpaar (Indizes a, b) zu Hadronen: Saite im Ruhesystem des Paares
    fn saite_paar(&mut self, ev: &mut Ereignis, a: usize, b: usize) -> bool {
        let (pa, pb) = (ev.teile[a].p, ev.teile[b].p);
        let sys = pa.plus(&pb);
        let w = sys.masse();
        let (ka, kb) = (ev.teile[a].sorte.key(), ev.teile[b].sorte.key());
        let fl = |k: &str| -> (char, bool) { let c = k.chars().next().unwrap(); (c, k.ends_with('~')) };
        let (mut fa, aa) = fl(&ka);
        let (mut fe, _ab) = fl(&kb);
        let mut achse = pa.in_ruhe(&sys, w);
        if aa { std::mem::swap(&mut fa, &mut fe); achse = achse.skal(-1.0); }
        if fa == 'g' { fa = 'u'; fe = 'u'; } // Gluonpaar als leichte Saite (Modell)
        let l = achse.p().max(1e-300);
        let d = [achse.x / l, achse.y / l, achse.z / l];
        let n = self.zahl_ee(w);
        self.saite(ev, fa, fe, sys, w, d, a as i32, n, None).is_some()
    }

    /// Saite: Quark fa am vorderen Ende (+d), Antiquark von fe am hinteren Ende; dazwischen n Mesonen (Lund-artige Kette,
    /// Bruchsorten u:d:s = 1:1:0,3, Baryonpaare eingestreut). Kinematik: Rapiditaet geordnet, p_T aus Bruchimpulsen,
    /// danach exakt auf die Masse w skaliert (Modell). Mit fuehrenden Baryonen (pp) an den Enden.
    fn saite(&mut self, ev: &mut Ereignis, fa: char, fe: char, sys: V4, w: f64, d: [f64; 3], mutter: i32, n_wunsch: usize,
             fuehr: Option<(Sorte, Sorte)>) -> Option<()> {
        let mut n = n_wunsch;
        let lead_m = fuehr.map(|(a, b)| a.masse() + b.masse()).unwrap_or(0.0);
        for _ in 0..60 {
            let Some(mut had) = self.kette(fa, fe, n, fuehr.is_none()) else { n = n.saturating_sub(1); continue; };
            // Baryonpaare (Modell: p p̄ 1,2 %, n n̄ 1,0 %, Λ Λ̄ 0,5 % je Hadron)
            let nb = had.len();
            for _ in 0..nb {
                let u = self.rng.gleich();
                let paar = if u < 0.012 { Some(("p", "p~")) } else if u < 0.022 { Some(("n", "n~")) } else if u < 0.027 { Some(("Lambda", "Lambda~")) } else { None };
                if let Some((x, y)) = paar {
                    let j = (self.rng.gleich() * (had.len() + 1) as f64) as usize;
                    let (x, y) = if self.rng.gleich() < 0.5 { (x, y) } else { (y, x) };
                    had.insert(j.min(had.len()), kat(x));
                    had.insert((j + 1).min(had.len()), kat(y));
                }
            }
            if let Some((a, b)) = fuehr { had.insert(0, a); had.push(b); }
            let massen: Vec<f64> = had.iter().map(|s| s.masse()).collect();
            let summe: f64 = massen.iter().sum();
            if summe >= w * 0.97 || had.len() < 2 {
                if n == 0 { return None; }
                n -= 1;
                continue;
            }
            let _ = lead_m;
            let impulse = self.saite_kinematik(&had, &massen, w, fuehr.is_some())?;
            // drehen (z' = d) und ins Labor
            let (e1, e2) = basis(d, &mut self.rng);
            let sm = if mutter >= 0 && fuehr.is_none() { mutter } else { mutter };
            let start = ev.teile.len();
            for (k, q) in impulse.iter().enumerate() {
                let v = V4::neu(q.e, q.x * e1[0] + q.y * e2[0] + q.z * d[0], q.x * e1[1] + q.y * e2[1] + q.z * d[1], q.x * e1[2] + q.y * e2[2] + q.z * d[2]);
                let p = v.aus_ruhe(&sys, w);
                self.teil(ev, had[k], massen[k], p, sm);
            }
            ev.hadronen += ev.teile.len() - start;
            return Some(());
        }
        None
    }
    /// Mesonkette mit n Mesonen (n >= 1); None, wenn keine gueltige Kette gefunden wurde
    fn kette(&mut self, fa: char, fe: char, n: usize, mindestens_zwei: bool) -> Option<Vec<Sorte>> {
        let schwer = |c: char| c == 'c' || c == 'b';
        let n = if mindestens_zwei { n.max(2) } else { n };
        if n == 0 { return if fa == fe { Some(vec![]) } else { None }; }
        for _ in 0..50 {
            let mut v = Vec::with_capacity(n);
            let mut f = fa;
            let mut ok = true;
            for i in 1..n {
                let mut g;
                let mut tries = 0;
                loop {
                    let u = self.rng.gleich() * 2.3;
                    g = if u < 1.0 { 'u' } else if u < 2.0 { 'd' } else { 's' };
                    tries += 1;
                    let nachbar_schwer = schwer(f) || (i == n - 1 && schwer(fe));
                    if nachbar_schwer && g == 's' { continue; }
                    if self.meson(f, g).is_some() || tries > 20 { break; }
                }
                match self.meson(f, g) { Some(s) => v.push(s), None => { ok = false; break; } }
                f = g;
            }
            if !ok { continue; }
            match self.meson(f, fe) { Some(s) => { v.push(s); return Some(v); } None => continue }
        }
        None
    }
    /// Meson aus Quark q und Antiquark von a (pseudoskalar; ρ, ω usw. fehlen: Modell)
    fn meson(&mut self, q: char, a: char) -> Option<Sorte> {
        let k = match (q, a) {
            ('u', 'd') => "pi+", ('d', 'u') => "pi-",
            ('u', 'u') | ('d', 'd') => if self.rng.gleich() < 0.9 { "pi0" } else { "eta" },
            ('s', 's') => "eta",
            ('u', 's') => "K+", ('s', 'u') => "K-", ('d', 's') => "K0", ('s', 'd') => "K0~",
            ('c', 'u') => "D0", ('c', 'd') => "D+", ('u', 'c') => "D0~", ('d', 'c') => "D-",
            ('b', 'u') => "B-", ('b', 'd') => "B0~", ('u', 'b') => "B+", ('d', 'b') => "B0",
            _ => return None,
        };
        Some(kat(k))
    }
    /// Impulse der Kette im Ruhesystem (Achse +z), Summe exakt (w, 0, 0, 0)
    fn saite_kinematik(&mut self, had: &[Sorte], m: &[f64], w: f64, fuehrend: bool) -> Option<Vec<V4>> {
        let n = had.len();
        let mut y = vec![0.0; n];
        if fuehrend {
            let yb = (w / (2.0 * MP)).max(1.0).acosh();
            let ym = (yb - 1.0).max(0.3);
            let mut mes: Vec<f64> = (1..n - 1).map(|_| ym * (2.0 * self.rng.gleich() - 1.0)).collect();
            mes.sort_by(|a, b| b.partial_cmp(a).unwrap());
            y[0] = (yb - 0.6 - self.rng.expo(0.4)).max(0.0);
            y[n - 1] = -(yb - 0.6 - self.rng.expo(0.4)).max(0.0);
            for (k, v) in mes.into_iter().enumerate() { y[k + 1] = v; }
        } else {
            let ymax = (w / 0.6).ln().max(0.2);
            for i in 0..n { y[i] = ymax * (1.0 - 2.0 * (i as f64 + 0.5) / n as f64) + 0.25 * self.rng.normal(); }
            // schwere Hadronen an den Enden tragen ~70 % der Strahlenergie (harte Fragmentation, Modell)
            for &i in &[0, n - 1] {
                if m[i] > 1.5 {
                    let mt = m[i];
                    let yy = (0.7 * (w / 2.0) / mt).max(1e-9).asinh();
                    y[i] = if i == 0 { yy } else { -yy };
                }
            }
        }
        // Bruchimpulse k_i (σ = 0,2 GeV je Komponente): Hadron i bekommt k_i − k_{i+1}
        let mut k = vec![[0.0f64; 2]; n + 1];
        for kk in k.iter_mut().take(n).skip(1) { *kk = [0.2 * self.rng.normal(), 0.2 * self.rng.normal()]; }
        let mut q: Vec<V4> = (0..n).map(|i| {
            let (px, py) = (k[i][0] - k[i + 1][0], k[i][1] - k[i + 1][1]);
            let mt = (m[i] * m[i] + px * px + py * py).sqrt();
            V4::neu(mt * y[i].cosh(), px, py, mt * y[i].sinh())
        }).collect();
        // ins gemeinsame Ruhesystem
        let mut ges = V4::default();
        for v in &q { ges = ges.plus(v); }
        let mg = ges.masse();
        if !(mg > 0.0) { return None; }
        for v in q.iter_mut() { *v = v.in_ruhe(&ges, mg); }
        // Impulse skalieren, bis die Energie stimmt (Newton; Summe der Energien ist konvex in x)
        let p2: Vec<f64> = q.iter().map(|v| v.p2()).collect();
        let mut x = 1.0f64;
        for _ in 0..100 {
            let mut f = -w;
            let mut df = 0.0;
            for i in 0..n { let e = (m[i] * m[i] + x * x * p2[i]).sqrt(); f += e; if e > 0.0 { df += x * p2[i] / e; } }
            if f.abs() < 1e-15 * w { break; }
            if df <= 0.0 { return None; }
            let neu = x - f / df;
            x = if neu <= 0.0 { x * 0.5 } else { neu };
        }
        Some((0..n).map(|i| V4::auf_schale(m[i], x * q[i].x, x * q[i].y, x * q[i].z)).collect())
    }

    /// Zerfall des Teilchens i (Ruhesystem, dann ins Labor); Kinder bekommen Startort und Drehung
    fn zerfalle(&mut self, ev: &mut Ereignis, i: usize, ort: [f64; 3], dreh: f64, offen: &mut Vec<usize>) -> bool {
        let t = ev.teile[i].clone();
        let Some(tafel) = tafeln().get(&t.sorte) else { return false; };
        let n_vor = ev.teile.len();
        for _ in 0..30 {
            let gew: Vec<f64> = tafel.iter().map(|m| m.anteil).collect();
            let modus = &tafel[self.rng.wahl(&gew)];
            if modus.prod.len() == 1 && matches!(modus.prod[0], Prod::Leicht) {
                let u = self.rng.gleich() * 2.3;
                let f = if u < 1.0 { 'u' } else if u < 2.0 { 'd' } else { 's' };
                let d = richtung(&mut self.rng);
                let n = self.zahl_ee(t.m);
                if self.saite(ev, f, f, t.p, t.m, d, i as i32, n, None).is_some() { break; }
                continue;
            }
            // Massen (virtuelle Bosonen W*, Z* aus dem Phasenraum mal Breit-Wigner)
            let mut sorten = Vec::new();
            let mut massen = Vec::new();
            let mut virt_idx = None;
            for (k, p) in modus.prod.iter().enumerate() {
                match p {
                    Prod::T(s) => { sorten.push(*s); massen.push(s.masse()); }
                    Prod::Virt(s) => { sorten.push(*s); massen.push(0.0); virt_idx = Some(k); }
                    Prod::Leicht => {}
                }
            }
            // reelle Bosonen (W, Z) im Zerfall des Higgs: Masse nach Breit-Wigner
            for k in 0..sorten.len() {
                if Some(k) == virt_idx { continue; }
                let key = sorten[k].key();
                if key == "Z" || key == "W+" || key == "W-" {
                    let (m0, g0) = if key == "Z" { (MZ, GZ) } else { (MW, GW) };
                    let obergrenze = t.m - massen.iter().enumerate().filter(|(j, _)| *j != k).map(|x| x.1).sum::<f64>() - 1.0;
                    if obergrenze <= 1.0 { massen[k] = 0.0; continue; }
                    let mut x; let mut z = 0;
                    loop { x = self.bw(m0, g0, 15.0 * g0); z += 1; if x < obergrenze || z > 200 { break; } }
                    massen[k] = x.min(obergrenze);
                }
            }
            if let Some(k) = virt_idx {
                let key = sorten[k].key();
                let (m0, g0) = if key == "Z" { (MZ, GZ) } else { (MW, GW) };
                let mmax = t.m - massen.iter().enumerate().filter(|(j, _)| *j != k).map(|x| x.1).sum::<f64>();
                let mfest: f64 = massen.iter().enumerate().filter(|(j, _)| *j != k).map(|x| x.1).sum();
                if mmax < 0.3 { continue; }
                // Gewicht q(M; m_fest, m*) · BW(m*), aus einer Tabelle gezogen
                let nn = 200;
                let mut cum = vec![0.0; nn];
                let mut acc = 0.0;
                for j in 0..nn {
                    let x = 0.2 + (mmax - 0.2) * (j as f64 + 0.5) / nn as f64;
                    let bw = 1.0 / ((x * x - m0 * m0).powi(2) + m0 * m0 * g0 * g0);
                    acc += q_zwei(t.m, mfest, x) * bw * x;
                    cum[j] = acc;
                }
                let u = self.rng.gleich() * acc;
                let j = cum.iter().position(|&c| c >= u).unwrap_or(nn - 1);
                massen[k] = 0.2 + (mmax - 0.2) * (j as f64 + self.rng.gleich()) / nn as f64;
            }
            if massen.iter().sum::<f64>() >= t.m { continue; }
            // Impulse im Ruhesystem
            let ruhe: Vec<V4> = if massen.len() == 2 && t.vektor {
                // Vektorresonanz aus e⁺e⁻: Fermionpaar 1 + cos²θ, zwei Spin-0-Teilchen sin²θ
                let q = q_zwei(t.m, massen[0], massen[1]);
                let spin0 = sorten.iter().all(|s| match s { Sorte::Kat(id) => teilchen::get(*id).spin2 == 0, _ => false });
                let c = loop {
                    let c: f64 = 2.0 * self.rng.gleich() - 1.0;
                    let (f, fm) = if spin0 { (1.0 - c * c, 1.0) } else { (1.0 + c * c, 2.0) };
                    if self.rng.gleich() * fm < f { break c; }
                };
                let d = richtung_cos(c, &mut self.rng);
                vec![V4::auf_schale(massen[0], q * d[0], q * d[1], q * d[2]), V4::auf_schale(massen[1], -q * d[0], -q * d[1], -q * d[2])]
            } else {
                match phasenraum(t.m, &massen, &mut self.rng) { Some(v) => v, None => continue }
            };
            let mut kinder = Vec::new();
            for (k, q) in ruhe.iter().enumerate() {
                let j = self.teil_r(ev, sorten[k], massen[k], *q, &t.p, t.m, i as i32);
                kinder.push(j);
            }
            // Partonen: Paar aus demselben Zerfall sofort zur Saite, einzelne (b aus t) offen lassen
            let partonen: Vec<usize> = kinder.iter().copied().filter(|&j| ev.teile[j].sorte.parton()).collect();
            if partonen.len() == 2 {
                if !self.saite_paar(ev, partonen[0], partonen[1]) {
                    // Zerfall verwerfen und neu ziehen
                    ev.teile.truncate(n_vor);
                    ev.teile[i].kinder.clear();
                    continue;
                }
            } else {
                offen.extend(partonen);
            }
            break;
        }
        if ev.teile.len() == n_vor { return false; }
        for j in n_vor..ev.teile.len() { ev.teile[j].start = ort; ev.teile[j].dreh = dreh; }
        true
    }

    /// alle Teilchen in Index-Reihenfolge verfolgen: Zerfall, Bahn im Detektor, Kalorimeter
    fn verfolgen(&mut self, ev: &mut Ereignis) -> bool {
        ev.ecal = vec![0.0; TUERME];
        ev.hcal = vec![0.0; TUERME];
        let mut offen: Vec<usize> = Vec::new();
        let mut i = 0;
        while i < ev.teile.len() || offen.len() >= 2 {
            if i >= ev.teile.len() {
                // offene Partonen (b, b̄ aus t t̄) paarweise zur Saite
                let a = offen.remove(0);
                let qa = ev.teile[a].q3;
                let pos = offen.iter().position(|&b| ev.teile[b].q3 == -qa).unwrap_or(0);
                let b = offen.remove(pos);
                let n0 = ev.teile.len();
                if !self.saite_paar(ev, a, b) { return false; }
                let ort = ev.teile[a].start;
                for j in n0..ev.teile.len() { ev.teile[j].start = ort; }
                continue;
            }
            let t = ev.teile[i].clone();
            if t.virt {
                if t.kinder.is_empty() && t.sorte.parton() && !offen.contains(&i) {
                    // Parton ohne Kinder: wird spaeter gepaart
                }
                for &k in &t.kinder { ev.teile[k as usize].start = t.start; ev.teile[k as usize].dreh = t.dreh; }
                i += 1;
                continue;
            }
            if !t.kinder.is_empty() {
                // schon zerlegt (z. B. Saite der Quelle): nur weiterreichen
                i += 1;
                continue;
            }
            let instabil = tafeln().contains_key(&t.sorte) && t.sorte.tau().is_finite();
            let weg = if instabil {
                let ctau = C_MS * t.sorte.tau();
                let bg = t.p.p() / t.m.max(1e-12);
                bg * ctau * self.rng.expo(1.0)
            } else { f64::INFINITY };
            ev.teile[i].weg = weg;
            let klasse = klasse_von(t.sorte);
            ev.teile[i].klasse = klasse;
            let r_stop = match klasse { 1 => (R_ECAL.0 + 0.08, Z_ECAL), 2 => (R_MYON.1, Z_MYON), 3 => (R_HCAL.0 + 0.1 + 0.6 * self.rng.gleich(), Z_HCAL + 0.4 * self.rng.gleich()), _ => (8.0, 10.0) };
            let c = t.dreh.cos();
            let s = t.dreh.sin();
            let pd = [c * t.p.x - s * t.p.y, s * t.p.x + c * t.p.y, t.p.z];
            let spur = bahn(t.start, pd, t.q3, weg, r_stop, klasse);
            if klasse != 0 && klasse != 4 {
                ev.teile[i].pkt0 = (ev.punkte.len() / 3) as u32;
                for p in &spur.punkte { ev.punkte.extend_from_slice(&[p[0] as f32, p[1] as f32, p[2] as f32]); }
                ev.teile[i].pktn = spur.punkte.len() as u32;
            }
            ev.teile[i].laenge = spur.s;
            if spur.zerfallen {
                if !self.zerfalle(ev, i, spur.ende_ort, t.dreh + spur.dreh, &mut offen) { return false; }
                ev.teile[i].ende = 1;
            } else {
                ev.teile[i].ende = spur.art;
                // Kalorimeter
                let e = t.p.e;
                let turm = |phi: f64| -> usize { (((phi.rem_euclid(2.0 * PI)) / (2.0 * PI) * TUERME as f64) as usize).min(TUERME - 1) };
                match klasse {
                    1 => if let Some(f) = spur.phi_ecal { ev.ecal[turm(f)] += e; ev.teile[i].turm = turm(f) as i32; },
                    2 => {
                        if let Some(f) = spur.phi_ecal { ev.ecal[turm(f)] += (e - t.m).min(0.3); }
                        if let Some(f) = spur.phi_hcal { ev.hcal[turm(f)] += (e - t.m).min(1.6); ev.teile[i].turm = turm(f) as i32; }
                    }
                    3 => if spur.art == 2 {
                        let ab = if t.sorte.b3() < 0 { t.m } else { 0.0 };
                        let (fe, fh) = (spur.phi_ecal.unwrap_or(0.0), spur.phi_hcal.unwrap_or(spur.phi_ecal.unwrap_or(0.0)));
                        ev.ecal[turm(fe)] += 0.3 * (e + ab);
                        ev.hcal[turm(fh)] += 0.7 * (e + ab);
                        ev.teile[i].turm = turm(fh) as i32;
                    },
                    0 => { ev.met.0 += pd[0]; ev.met.1 += pd[1]; }
                    _ => {}
                }
            }
            i += 1;
        }
        true
    }

    /// Zaehler, Histogramme, R-Messung, Entdeckungen, Gleichung
    fn statistik(&mut self, ev: &mut Ereignis) {
        let q = ev.quelle.unwrap();
        // Endzustand und Quelle
        let end: String;
        let mut qn = q.name();
        let kinder_sym = |ev: &Ereignis, i: usize| -> Vec<String> { ev.teile[i].kinder.iter().map(|&k| ev.teile[k as usize].sorte.symbol()).collect() };
        let ist_lepton_paar = |ev: &Ereignis, i: usize| -> Option<String> {
            let k = &ev.teile[i].kinder;
            if k.len() != 2 { return None; }
            let a = ev.teile[k[0] as usize].sorte.key();
            for (x, y) in LEPTON_PAARE { if a == x || a == y { return Some(match x { "e-" => "e⁺e⁻", "mu-" => "μ⁺μ⁻", _ => "τ⁺τ⁻" }.to_string()); } }
            None
        };
        match q {
            Quelle::GammaGamma => end = "γγ".into(),
            Quelle::Ferm(f) => {
                let ff = &FERMIONEN[f as usize];
                end = match f { 0 => "e⁺e⁻".into(), 1 => "μ⁺μ⁻".into(), 2 => "τ⁺τ⁻".into(), 3..=5 => "νν̄ (unsichtbar)".into(), 11 => "tt̄".into(), _ => "Hadronen".into() };
                let v = ev.teile.iter().find(|t| matches!(t.sorte, Sorte::Virt(_))).map(|t| t.sorte);
                qn = format!("{} → {}", if v == Some(Sorte::Virt(1)) { "Z" } else { "γ*" }, paar_sym(ff));
            }
            Quelle::Reso(i) => {
                end = ist_lepton_paar(ev, 0).unwrap_or_else(|| "Hadronen".into());
                qn = RESOS[i as usize].symbol.into();
            }
            Quelle::WW => end = "W⁺W⁻".into(),
            Quelle::ZZ => end = "ZZ".into(),
            Quelle::ZH => end = "ZH".into(),
            Quelle::Elastisch => end = "elastisch".into(),
            Quelle::Weich => end = "weicher Stoß".into(),
            Quelle::Vernichtung => end = "Zerstrahlung".into(),
            _ => {
                // Boson im harten Stoss: Art des Zerfalls
                let b = &ev.teile[0];
                let sym = b.sorte.symbol();
                let ks = kinder_sym(ev, 0);
                let lep = ist_lepton_paar(ev, 0);
                end = match q {
                    Quelle::Wp | Quelle::Wm => {
                        let k0 = ev.teile[0].kinder.first().map(|&k| ev.teile[k as usize].sorte.parton()).unwrap_or(false);
                        if k0 { "W → 2 Jets".into() } else { "W → ℓν".into() }
                    }
                    Quelle::Zpp => lep.map(|l| format!("Z → {l}")).unwrap_or_else(|| "Z → Jets oder νν̄".into()),
                    Quelle::DrellYan => format!("γ* → {}", lep.unwrap_or_default()),
                    Quelle::TT => "tt̄".into(),
                    Quelle::Hpp => format!("H → {}", ks.join("")),
                    _ => lep.map(|l| format!("{sym} → {l}")).unwrap_or_else(|| format!("{sym} → Hadronen")),
                };
            }
        }
        ev.endzustand = end.clone();
        ev.quelle_name = qn.clone();
        zaehle(&mut self.endzustaende, &end);
        zaehle(&mut self.quellen_zahl, &qn);
        // Gleichung
        let anfang = match self.maschine { 0 => "e⁺e⁻", 1 => "pp", _ => "pp̄" };
        let wurzeln: Vec<usize> = (0..ev.teile.len()).filter(|&i| ev.teile[i].mutter < 0).collect();
        let mut teile = Vec::new();
        let mut nh = 0;
        for &i in &wurzeln {
            if leicht_had(&ev.teile[i]) { nh += 1; } else { teile.push(beschreibe(ev, i, 0)); }
        }
        if nh > 0 { teile.push(format!("{nh} Hadronen")); }
        ev.gleichung = format!("{anfang} → {}", teile.join(" + "));
        // Entdeckungen
        let mut maske = 0u32;
        for t in &ev.teile {
            let k = t.sorte.key();
            match k.as_str() {
                "Jpsi" => maske |= 1,
                "tau-" | "tau+" => maske |= 2,
                "Ups1S" | "Ups2S" | "Ups3S" | "Ups4S" => maske |= 4,
                "Z" | "Z*" => maske |= 8,
                "W+" | "W-" => maske |= 16,
                "t" | "t~" => maske |= 64,
                "H" => maske |= 128,
                _ => {}
            }
        }
        if q == Quelle::WW { maske |= 32; }
        ev.neu = maske & !self.entdeckt;
        self.entdeckt |= maske;
        // Histogramme (gemessene Impulse: Aufloesung Modell)
        self.fuelle(ev);
        // R-Messung (nur natuerliche Mischung)
        if self.maschine == 0 && !self.anreichern && self.erzwungen.is_none() && !self.fest {
            let w = self.w;
            let pos = self.r_punkte.iter().position(|r| (r.w - w).abs() < 1e-9 * w);
            let idx = match pos { Some(p) => p, None => { self.r_punkte.push(RPunkt { w, n_had: 0, n_mumu: 0 }); if self.r_punkte.len() > 80 { self.r_punkte.remove(0); } self.r_punkte.len() - 1 } };
            if end == "Hadronen" { self.r_punkte[idx].n_had += 1; }
            if end == "μ⁺μ⁻" { self.r_punkte[idx].n_mumu += 1; }
        }
    }
    fn fuelle(&mut self, ev: &Ereignis) {
        let mut mu = Vec::new();
        let mut el = Vec::new();
        let mut ga = Vec::new();
        // Auswahl wie ein Trigger (Modell): Leptonen vom Stossort (Start < 1 cm, keine Zerfaelle im Flug);
        // am Hadron-Collider zusaetzlich p_T > 2 GeV und isoliert (Summe p_T geladener Nachbarn im Kegel ΔR < 0,3 unter 15 %)
        let pp_col = self.maschine != 0;
        let geladen: Vec<V4> = ev.teile.iter().filter(|t| t.final_() && t.q3 != 0).map(|t| t.p).collect();
        let eta_phi = |p: &V4| -> (f64, f64) { let pt = p.pt().max(1e-12); ((p.z / pt).asinh(), p.y.atan2(p.x)) };
        let isoliert = |p: &V4| -> bool {
            let (e0, f0) = eta_phi(p);
            let summe: f64 = geladen.iter().filter(|q| (q.x - p.x).abs() + (q.y - p.y).abs() + (q.z - p.z).abs() > 1e-12).filter(|q| {
                let (e1, f1) = eta_phi(q); let mut df = (f1 - f0).abs(); if df > std::f64::consts::PI { df = 2.0 * std::f64::consts::PI - df; }
                (e1 - e0).hypot(df) < 0.3 }).map(|q| q.pt()).sum();
            summe < 0.15 * p.pt()
        };
        for t in ev.teile.iter().filter(|t| t.final_()) {
            let p = t.p;
            let pp = p.p();
            if pp < 0.5 || (p.z / pp).abs() > 0.985 { continue; }
            let k = t.sorte.key();
            let lepton = matches!(k.as_str(), "mu-" | "mu+" | "e-" | "e+");
            if lepton && t.start[0].hypot(t.start[1]).hypot(t.start[2]) > 0.01 { continue; }
            if lepton && pp_col && (p.pt() < 2.0 || !isoliert(&p)) { continue; }
            match k.as_str() {
                "mu-" | "mu+" => { let r = (0.01f64.powi(2) + (2e-4 * p.pt()).powi(2)).sqrt(); mu.push((self.verschmiere(p, t.m, r), t.q3)); }
                "e-" | "e+" => { let r = ((0.1 / p.e.sqrt()).powi(2) + 0.007f64.powi(2)).sqrt(); el.push((self.verschmiere(p, t.m, r), t.q3)); }
                "gamma" => { let r = ((0.1 / p.e.sqrt()).powi(2) + 0.007f64.powi(2)).sqrt(); ga.push(self.verschmiere(p, 0.0, r)); }
                _ => {}
            }
        }
        let bin = |m: f64| -> Option<usize> { if m <= 0.0 { return None; } let x = (m.log10() - HIST_LO) / (HIST_HI - HIST_LO); if (0.0..1.0).contains(&x) { Some((x * HIST_N as f64) as usize) } else { None } };
        for (h, l) in [(0usize, &mu), (1, &el)] {
            for a in 0..l.len() { for b in a + 1..l.len() {
                if l[a].1 + l[b].1 != 0 { continue; }
                if let Some(k) = bin(l[a].0.plus(&l[b].0).masse()) { self.hist[h][k] += 1; }
            } }
        }
        ga.sort_by(|a, b| b.e.partial_cmp(&a.e).unwrap());
        let cut = if self.maschine == 0 { 0.3 * ev.w / 2.0 } else { 20.0 };
        if ga.len() >= 2 && ga[1].pt().max(if self.maschine == 0 { ga[1].e } else { 0.0 }) > cut {
            if let Some(k) = bin(ga[0].plus(&ga[1]).masse()) { self.hist[2][k] += 1; }
        }
        // vier Leptonen (zwei Paare gleicher Art, Ladung 0), die mit dem groessten Impuls
        let mut alle: Vec<(V4, i32, u8)> = mu.iter().map(|x| (x.0, x.1, 0u8)).chain(el.iter().map(|x| (x.0, x.1, 1u8))).collect();
        if alle.len() >= 4 {
            alle.sort_by(|a, b| b.0.p().partial_cmp(&a.0.p()).unwrap());
            alle.truncate(8);
            let n = alle.len();
            let mut best: Option<(f64, f64)> = None;
            for a in 0..n { for b in a + 1..n { for c in b + 1..n { for d in c + 1..n {
                let s = [a, b, c, d];
                if s.iter().map(|&i| alle[i].1).sum::<i32>() != 0 { continue; }
                if s.iter().filter(|&&i| alle[i].2 == 1).count() % 2 != 0 { continue; }
                let ges = s.iter().fold(V4::default(), |acc, &i| acc.plus(&alle[i].0));
                let pg: f64 = s.iter().map(|&i| alle[i].0.p()).sum();
                if best.map(|bb| pg > bb.0).unwrap_or(true) { best = Some((pg, ges.masse())); }
            } } } }
            if let Some((_, m)) = best { if let Some(k) = bin(m) { self.hist[3][k] += 1; } }
        }
    }
    fn verschmiere(&mut self, p: V4, m: f64, rel: f64) -> V4 {
        let f = (1.0 + rel * self.rng.normal()).max(0.05);
        V4::auf_schale(m, p.x * f, p.y * f, p.z * f)
    }

    // ---- Ausgabe ----
    /// Teilchentabelle des letzten Ereignisses, 16 Zahlen je Teilchen:
    /// code, Ladung (e), Masse, E, px, py, pz (Labor), Mutter, Klasse, Ende, Zerfallsstrecke (m), Punkt-Anfang, Punkt-Zahl, final, Turm, Spurlaenge (m)
    pub fn teile_export(&mut self) -> usize {
        self.export.clear();
        for t in &self.ev.teile {
            self.export.extend_from_slice(&[t.sorte.code() as f64, t.q3 as f64 / 3.0, t.m, t.p.e, t.p.x, t.p.y, t.p.z, t.mutter as f64,
                t.klasse as f64, t.ende as f64, if t.weg.is_finite() { t.weg } else { -1.0 }, t.pkt0 as f64, t.pktn as f64,
                if t.final_() { 1.0 } else { 0.0 }, t.turm as f64, t.laenge]);
        }
        self.ev.teile.len()
    }
    pub fn ereignis_json(&self) -> String {
        let e = &self.ev;
        let neu: Vec<String> = (0..8).filter(|b| e.neu & (1 << b) != 0).map(|b| jstr(ENTDECKUNGEN[b])).collect();
        let fin = e.teile.iter().filter(|t| t.final_()).count();
        let gel = e.teile.iter().filter(|t| t.final_() && t.q3 != 0 && t.klasse != 0).count();
        let mut summe = V4::default();
        for t in e.teile.iter().filter(|t| t.final_()) { summe = summe.plus(&t.p); }
        let d = summe.minus(&e.anfang);
        let abw = (d.e.abs().max(d.x.abs()).max(d.y.abs()).max(d.z.abs())) / e.anfang.e.max(1e-300);
        format!("{{\"w\":{},\"quelle\":{},\"endzustand\":{},\"gleichung\":{},\"teilchen\":{},\"final\":{},\"geladen\":{},\"hadronen\":{},\"met\":[{},{}],\"neu\":{},\"entdeckt\":{},\"abweichung\":{},\"herkunft\":{},\"anfang\":[{},{},{},{}]}}",
            jnum(e.w), jstr(&e.quelle_name), jstr(&e.endzustand), jstr(&e.gleichung), e.teile.len(), fin, gel, e.hadronen,
            jnum(e.met.0), jnum(e.met.1), jarr(&neu), self.entdeckt, jnum(abw), jstr(e.quelle.map(|q| q.herkunft()).unwrap_or("")),
            jnum(e.anfang.e), jnum(e.anfang.x), jnum(e.anfang.y), jnum(e.anfang.z))
    }
    pub fn statistik_json(&self) -> String {
        let m = |v: &Vec<(String, u64)>| -> String { let mut v = v.clone(); v.sort_by(|a, b| b.1.cmp(&a.1)); jarr(&v.iter().map(|(k, n)| format!("[{},{}]", jstr(k), n)).collect::<Vec<_>>()) };
        let r: Vec<String> = self.r_punkte.iter().filter(|p| p.n_mumu > 0 && p.n_had > 0).map(|p| {
            let rr = p.n_had as f64 / p.n_mumu as f64 * sigma_mumu(p.w) / sigma_punkt(p.w);
            let f = rr * (1.0 / p.n_had as f64 + 1.0 / p.n_mumu as f64).sqrt();
            format!("{{\"w\":{},\"r\":{},\"fehler\":{},\"n_had\":{},\"n_mumu\":{}}}", jnum(p.w), jnum(rr), jnum(f), p.n_had, p.n_mumu)
        }).collect();
        let roh: Vec<String> = self.r_punkte.iter().map(|p| format!("[{},{},{}]", jnum(p.w), p.n_had, p.n_mumu)).collect();
        format!("{{\"ereignisse\":{},\"lumi_nb\":{},\"endzustaende\":{},\"quellen\":{},\"r\":{},\"r_roh\":{},\"entdeckt\":{},\"hist_summe\":[{},{},{},{}]}}",
            self.n, jnum(self.lumi), m(&self.endzustaende), m(&self.quellen_zahl), jarr(&r), jarr(&roh), self.entdeckt,
            self.hist[0].iter().sum::<u32>(), self.hist[1].iter().sum::<u32>(), self.hist[2].iter().sum::<u32>(), self.hist[3].iter().sum::<u32>())
    }
    pub fn kanaele_json(&mut self) -> String {
        let mut ql = self.quellen_jetzt().clone();
        let tot: f64 = ql.iter().map(|q| q.1).sum();
        ql.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let v: Vec<String> = ql.iter().filter(|q| q.1 > 0.0).map(|(q, s)| format!("{{\"name\":{},\"sigma_nb\":{},\"anteil\":{},\"hart\":{},\"herkunft\":{}}}",
            jstr(&q.name()), jnum(*s), jnum(if tot > 0.0 { s / tot } else { 0.0 }), q.hart(), jstr(q.herkunft()))).collect();
        format!("{{\"w\":{},\"sigma_tot_nb\":{},\"kanaele\":{}}}", jnum(self.w), jnum(tot), jarr(&v))
    }
    /// Kurve ueber √s (log. Gitter von lo bis hi, n Punkte; bei e⁺e⁻ dichte Punkte um schmale Resonanzen).
    /// art: 0 R(√s), 1 σ_had, 2 σ_μμ, 3 σ gesamt der Maschine, 4 σ(W), 5 σ(Z), 6 σ(tt̄), 7 σ(H), 8 σ_WW (e⁺e⁻), 9 σ_ZH
    pub fn kurve(&mut self, art: u32, n: usize, lo: f64, hi: f64) -> usize {
        let mut xs: Vec<f64> = (0..n.max(2)).map(|i| (lo.ln() + (hi.ln() - lo.ln()) * i as f64 / (n.max(2) - 1) as f64).exp()).collect();
        if self.maschine == 0 && art <= 3 {
            for r in RESOS.iter().filter(|r| !r.breit || r.key == "omega" || r.key == "phi") {
                let b = (2.5 * UNSCHAERFE * r.m).max(1.5 * r.g);
                for k in -12..=12 { let x = r.m + b * k as f64 / 4.0; if x > lo && x < hi { xs.push(x); } }
            }
            xs.push(MZ);
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        }
        let m = self.maschine;
        self.kurve_y = xs.iter().map(|&x| match art {
            0 => r_verhaeltnis(x),
            1 => sigma_had(x),
            2 => sigma_mumu(x),
            3 => quellen(m, x).iter().map(|q| q.1).sum(),
            4 => quellen(m, x).iter().filter(|q| matches!(q.0, Quelle::Wp | Quelle::Wm)).map(|q| q.1).sum(),
            5 => quellen(m, x).iter().filter(|q| q.0 == Quelle::Zpp).map(|q| q.1).sum(),
            6 => quellen(m, x).iter().filter(|q| q.0 == Quelle::TT).map(|q| q.1).sum(),
            7 => quellen(m, x).iter().filter(|q| q.0 == Quelle::Hpp).map(|q| q.1).sum(),
            8 => sigma_ww(x),
            9 => sigma_zh(x),
            _ => 0.0,
        }).collect();
        self.kurve_x = xs;
        self.kurve_x.len()
    }
}

fn leicht_had(t: &Teil) -> bool { !t.virt && !t.vektor && klasse_von(t.sorte) == 3 && t.m < 1.5 }
/// Kurzbeschreibung eines Teilbaums: "Z → b b̄ → 31 Hadronen", verschachtelt "W⁺(μ⁺ ν_μ)"
fn beschreibe(ev: &Ereignis, i: usize, tiefe: u32) -> String {
    let t = &ev.teile[i];
    let s = t.sorte.symbol();
    if tiefe >= 2 || t.kinder.is_empty() || !(t.virt || t.sorte.tau() < 1e-20) { return s; }
    let mut parts = Vec::new();
    let mut nh = 0;
    let mut nur_partonen = true;
    for &k in &t.kinder {
        let x = &ev.teile[k as usize];
        if x.sorte.parton() { parts.push(x.sorte.symbol()); nh += x.kinder.len(); }
        else if leicht_had(x) { nh += 1; nur_partonen = false; }
        else { parts.push(beschreibe(ev, k as usize, tiefe + 1)); nur_partonen = false; }
    }
    let mut innen = parts.join(" ");
    if nh > 0 {
        innen = if innen.is_empty() { format!("{nh} Hadronen") } else if nur_partonen { format!("{innen} → {nh} Hadronen") } else { format!("{innen} + {nh} Hadronen") };
    }
    if tiefe == 0 { format!("{s} → {innen}") } else { format!("{s}({innen})") }
}
fn zaehle(v: &mut Vec<(String, u64)>, k: &str) {
    if let Some(e) = v.iter_mut().find(|e| e.0 == k) { e.1 += 1; } else { v.push((k.to_string(), 1)); }
}
/// Klasse fuer den Detektor: 0 unsichtbar (ν), 1 elektromagnetisch (e, γ), 2 Myon, 3 Hadron, 4 kurzlebig/virtuell
pub fn klasse_von(s: Sorte) -> u8 {
    match s {
        Sorte::Kat(i) => {
            let t = teilchen::get(i);
            match t.key.as_str() {
                "e-" | "e+" | "gamma" => 1,
                "mu-" | "mu+" => 2,
                k if k.starts_with("nu_") => 0,
                "W+" | "W-" | "Z" | "H" | "t" | "t~" => 4,
                _ => if t.klasse == Klasse::Hadron || t.klasse == Klasse::Lepton { 3 } else { 4 },
            }
        }
        Sorte::Res(_) => 3,
        Sorte::Virt(_) => 4,
    }
}

/// Bahn eines Teilchens
pub struct Spur {
    pub punkte: Vec<[f64; 3]>,
    pub s: f64,
    pub zerfallen: bool,
    pub ende_ort: [f64; 3],
    pub dreh: f64,
    pub art: u8,
    pub phi_ecal: Option<f64>,
    pub phi_hcal: Option<f64>,
}
/// Bahn ab `start` mit Impuls p (Anzeige), Ladung q3/3: im Solenoid (r < 1,2 m, |z| < 3 m) eine Schraube mit
/// Kruemmungsradius r = p_T / (0,3 B q), draussen gerade. Endet beim Zerfall (Weg `weg`), im Kalorimeter (stop),
/// am Rand oder nach einer vollen Runde (Kringel).
pub fn bahn(start: [f64; 3], p: [f64; 3], q3: i32, weg: f64, stop: (f64, f64), klasse: u8) -> Spur {
    let pt = p[0].hypot(p[1]);
    let pp = (pt * pt + p[2] * p[2]).sqrt();
    let mut sp = Spur { punkte: vec![start], s: 0.0, zerfallen: false, ende_ort: start, dreh: 0.0, art: 0, phi_ecal: None, phi_hcal: None };
    if klasse == 0 { sp.art = 4; if !weg.is_finite() { return sp; } }
    if pp <= 0.0 {
        if weg.is_finite() { sp.zerfallen = true; }
        return sp;
    }
    let q = q3 as f64 / 3.0;
    let kappa = if q != 0.0 && pt > 1e-12 { -q * 0.299_792_458 * B_FELD / pt } else { 0.0 }; // 1/m je Querweg
    let (ux, uy, uz) = (p[0] / pp, p[1] / pp, p[2] / pp);
    let phi0 = p[1].atan2(p[0]);
    let st = pt / pp; // Querweg je Weg
    let mut pos = start;
    let mut phi = phi0;
    let mut s = 0.0;
    let mut im_feld = pos[0].hypot(pos[1]) < R_SPULE && pos[2].abs() < Z_SPULE;
    let schritt_max: f64 = 0.02;
    let s_runde = if kappa != 0.0 { 2.0 * PI / kappa.abs() / st.max(1e-12) } else { f64::INFINITY };
    let s_max = 40.0;
    let mut zaehler = 0;
    loop {
        let r = pos[0].hypot(pos[1]);
        if sp.phi_ecal.is_none() && r >= R_ECAL.0 { sp.phi_ecal = Some(pos[1].atan2(pos[0])); }
        if sp.phi_hcal.is_none() && r >= R_HCAL.0 { sp.phi_hcal = Some(pos[1].atan2(pos[0])); }
        if r >= stop.0 || pos[2].abs() >= stop.1 {
            sp.art = match klasse { 1 | 3 => 2, 0 => 4, _ => 0 };
            if sp.phi_ecal.is_none() && klasse == 1 { sp.phi_ecal = Some(pos[1].atan2(pos[0])); }
            if sp.phi_hcal.is_none() && klasse == 3 { sp.phi_hcal = Some(pos[1].atan2(pos[0])); if sp.phi_ecal.is_none() { sp.phi_ecal = sp.phi_hcal; } }
            break;
        }
        if s >= s_max { sp.art = if klasse == 0 { 4 } else { 0 }; break; }
        if im_feld && kappa != 0.0 && s >= s_runde { sp.art = 3; break; }
        let mut ds = if im_feld && kappa != 0.0 { schritt_max.min(0.08 / kappa.abs() / st.max(1e-9)) } else { 0.05 };
        if !im_feld || kappa == 0.0 {
            // gerade: bis zum naechsten Ereignis (Zerfall oder Rand) groessere Schritte
            ds = 0.05;
        }
        if s + ds >= weg { ds = weg - s; }
        // Schritt
        if im_feld && kappa != 0.0 {
            let dt = ds * st;
            let phn = phi + kappa * dt;
            pos = [pos[0] + (phn.sin() - phi.sin()) / kappa, pos[1] - (phn.cos() - phi.cos()) / kappa, pos[2] + ds * uz];
            sp.dreh += kappa * dt;
            phi = phn;
        } else {
            let (dx, dy) = if kappa != 0.0 || q != 0.0 { (phi.cos() * st, phi.sin() * st) } else { (ux, uy) };
            pos = [pos[0] + ds * dx, pos[1] + ds * dy, pos[2] + ds * uz];
        }
        s += ds;
        zaehler += 1;
        if zaehler % 2 == 0 || ds < 0.01 { sp.punkte.push(pos); }
        if im_feld && (pos[0].hypot(pos[1]) >= R_SPULE || pos[2].abs() >= Z_SPULE) { im_feld = false; }
        if s >= weg { sp.zerfallen = true; break; }
        if zaehler > 4000 { break; }
    }
    if sp.punkte.last() != Some(&pos) { sp.punkte.push(pos); }
    // Punkte ausduennen (hoechstens ~90)
    if sp.punkte.len() > 90 {
        let k = sp.punkte.len().div_ceil(90);
        let letzt = *sp.punkte.last().unwrap();
        sp.punkte = sp.punkte.iter().step_by(k).copied().collect();
        if sp.punkte.last() != Some(&letzt) { sp.punkte.push(letzt); }
    }
    sp.s = s;
    sp.ende_ort = pos;
    sp
}

/// Namen fuer die Oberflaeche: [[code, symbol, key], ...]
pub fn namen_json() -> String {
    let mut v: Vec<String> = teilchen::katalog().iter().map(|t| format!("[{},{},{}]", t.id, jstr(&t.symbol), jstr(&t.key))).collect();
    for (i, r) in RESOS.iter().enumerate() { if !r.kat { v.push(format!("[{},{},{}]", 1000 + i, jstr(r.symbol), jstr(r.key))); } }
    for (i, (s, k)) in [("γ*", "gamma*"), ("Z", "Z*"), ("Saite", "Saite")].iter().enumerate() { v.push(format!("[{},{},{}]", 2000 + i, jstr(s), jstr(k))); }
    jarr(&v)
}
