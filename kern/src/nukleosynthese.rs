//! Nukleosynthese durch Neutroneneinfang: r-Prozess (Supernova, Neutronensternverschmelzung) und s-Prozess.
//!
//! Ein Reaktionsnetz ueber alle Kerne von Eisen (Z = 26) bis Plutonium (Z = 94): Neutroneneinfang (n,γ),
//! Photodesintegration (γ,n) aus dem detaillierten Gleichgewicht und Beta-minus-Zerfall. Geloest mit dem impliziten
//! Euler-Verfahren: je Element ein tridiagonales System ueber N (Thomas-Algorithmus), die Elemente nacheinander in
//! steigendem Z (der Betazerfall koppelt nur Z → Z+1). Das ist fuer jede Schrittweite stabil und erhaelt die Teilchenzahl.
//!
//! Was gemessen ist und was Modell:
//! - Massen: AME2020 (ueber die IAEA-Nuklidtabelle des Projekts), wo vorhanden. Sonst **Modell**: Tropfenmodell mit
//!   Schalenkorrektur nach Myers und Swiatecki (1966) und Deformationsterm nach Castens Valenzfaktor,
//!   12 Parameter an 3262 Massen der Tabelle angepasst (rms 1,41 MeV),
//!   an den letzten gemessenen Kern jedes Elements angeschlossen. Die Schalenkorrektur macht die Wartepunkte bei N = 50, 82, 126.
//! - Halbwertszeiten: NUBASE2020 (Tabelle), wo vorhanden. Sonst **Modell**: Sargent-artige Systematik
//!   log10(T½/s) = 4,98 − 5,74·log10(Qβ/MeV) − 0,64 (gg) + 0,51 (uu), an 562 gemessene β⁻-Strahler (Qβ > 3 MeV, Z ≥ 26)
//!   angepasst, Streuung Faktor 2,7. Eintraege unter 10 µs bei β⁻ gelten als Nachweisgrenze und werden durch das Modell ersetzt.
//! - Einfangquerschnitte: **Modell** (Systematik aus Niveaudichte und Schalenkorrektur, an 41 Richtwerte der
//!   Maxwell-gemittelten Querschnitte bei kT = 30 keV angepasst, Streuung Faktor ~2); 1/v-Gesetz, also <σv> unabhaengig von T.
//! - (γ,n): detailliertes Gleichgewicht mit Zustandssummen G = 1 (**Modell**).
//! - Neutronendichte waehrend der Bestrahlung fest (Reservoir, **Modell**); kein β-verzoegerte Neutronenemission,
//!   α-Zerfall nur fuer gemessene α-Strahler ab Z = 82 (NUBASE2020); Kerne, die ueber Z = 94 hinaus zerfallen, spalten sofort
//!   asymmetrisch im Ladungsverhaeltnis 2:3 (**Modell**).
use crate::nuklide;

pub const Z_MIN: i32 = 26;
pub const Z_MAX: i32 = 94;
pub const A_MAX: usize = 300;
const DELTA_N: f64 = 8.0713181; // Massenueberschuss Neutron (MeV, AME2020)
const DELTA_H: f64 = 7.2889711; // Massenueberschuss ¹H-Atom (MeV)
const DELTA_HE4: f64 = 2.42491565; // Massenueberschuss ⁴He-Atom (MeV, AME2020)
const KT_PRO_T9: f64 = 0.0861733; // MeV je GK
const M_N: f64 = 939.56542; // MeV
const HBARC: f64 = 197.326980; // MeV fm
const V_T_30KEV: f64 = 2.396e8; // cm/s, thermische Geschwindigkeit sqrt(2kT/m_n) bei 30 keV
const LN2: f64 = std::f64::consts::LN_2;
const MAGISCH: [i32; 10] = [0, 2, 8, 20, 28, 50, 82, 126, 184, 258];

/// Massenmodell: Koeffizienten (MeV) fuer A, A^(2/3), Z(Z−1)/A^(1/3), I²/A, I²/A^(4/3), δ/√A, |I|/A, Schale, A^(1/3), Z^(4/3)/A^(1/3),
/// P, P²/A^(1/3) mit Castens Valenzfaktor P = νp·νn/(νp+νn) (Deformation in der Schalenmitte). An 3262 Massen angepasst, rms 1,41 MeV.
const MM: [f64; 12] = [16.22781161628711, -23.34555250546248, -0.7426469158341367, -31.304004333247264, 52.14335723339396,
    10.821045993280338, -47.14616233239071, -3.764417861479383, 9.58843602787354, 1.193967367829925, -0.6253018515143092, 0.6467247337219626];

/// Zahl der Valenznukleonen bzw. -loecher bis zur naechsten magischen Zahl
pub fn valenz(x: i32) -> f64 {
    for i in 1..MAGISCH.len() { let (a, b) = (MAGISCH[i - 1], MAGISCH[i]); if x <= b { return (x - a).min(b - x) as f64; } }
    0.0
}

/// Myers-Swiatecki-Schalenfunktion F(x): 0 bei magischen Zahlen, positiv dazwischen
pub fn schale_f(x: i32) -> f64 {
    let xf = x as f64;
    for i in 1..MAGISCH.len() {
        let (a, b) = (MAGISCH[i - 1], MAGISCH[i]);
        if x <= b {
            let (af, bf) = (a as f64, b as f64);
            let q = (bf.powf(5.0 / 3.0) - af.powf(5.0 / 3.0)) / (bf - af);
            return 0.6 * (q * (xf - af) - (xf.powf(5.0 / 3.0) - af.powf(5.0 / 3.0)));
        }
    }
    0.0
}

/// Bindungsenergie nach dem Massenmodell (MeV), Modell
pub fn bindung_modell(z: i32, n: i32) -> f64 {
    let a = (z + n) as f64;
    let (zf, i) = (z as f64, (n - z) as f64);
    let d = if z % 2 == 0 && n % 2 == 0 { 1.0 } else if z % 2 == 1 && n % 2 == 1 { -1.0 } else { 0.0 };
    let (vp, vn) = (valenz(z), valenz(n));
    let p = if vp + vn > 0.0 { vp * vn / (vp + vn) } else { 0.0 };
    let t = [a, a.powf(2.0 / 3.0), zf * (zf - 1.0) / a.cbrt(), i * i / a, i * i / a.powf(4.0 / 3.0), d / a.sqrt(), i.abs() / a,
        (schale_f(n) + schale_f(z)) / (a / 2.0).powf(2.0 / 3.0), a.cbrt(), zf.powf(4.0 / 3.0) / a.cbrt(), p, p * p / a.cbrt()];
    t.iter().zip(MM.iter()).map(|(x, c)| x * c).sum()
}
fn delta_modell(z: i32, n: i32) -> f64 { z as f64 * DELTA_H + n as f64 * DELTA_N - bindung_modell(z, n) }
fn delta_gemessen(z: i32, n: i32) -> Option<f64> {
    nuklide::roh(z, n).and_then(|r| if r.me.is_finite() { Some(r.me / 1000.0) } else { None })
}

/// (γ,n)/(n,γ)-Saha-Konstante: (μc² kT / (2π (ħc)²))^(3/2) in cm⁻³ fuer μ = m_n
fn saha_dichte(t9: f64) -> f64 {
    let kt = KT_PRO_T9 * t9;
    (M_N * kt / (2.0 * std::f64::consts::PI * HBARC * HBARC)).powf(1.5) * 1e39
}

/// Richtwerte Maxwell-gemittelter Einfangquerschnitte bei kT = 30 keV (mb), gerundet nach der KADoNiS-Sammlung
/// (Bao et al. 2000, ADNDT 76, 70). Dienen der Systematik als Stuetzstellen und werden fuer diese Kerne direkt benutzt.
const MACS: [(i32, i32, f64); 41] = [(26, 56, 11.7), (26, 58, 13.5), (27, 59, 39.6), (29, 63, 55.7), (30, 64, 59.0), (30, 68, 19.2), (34, 76, 164.0),
    (36, 84, 38.0), (38, 88, 6.13), (39, 89, 19.0), (40, 90, 19.3), (40, 94, 26.0), (42, 98, 99.0), (44, 104, 161.0), (48, 114, 129.0),
    (50, 118, 62.1), (50, 120, 36.2), (50, 124, 12.0), (56, 138, 4.0), (57, 139, 31.6), (58, 140, 11.0), (59, 141, 111.0), (60, 142, 35.0),
    (60, 146, 91.0), (62, 148, 241.0), (62, 150, 422.0), (64, 158, 324.0), (66, 164, 212.0), (70, 176, 116.0), (72, 180, 157.0),
    (74, 184, 224.0), (74, 186, 235.0), (78, 198, 92.0), (79, 197, 582.0), (80, 204, 42.0), (81, 205, 54.0), (82, 204, 81.0),
    (82, 206, 14.7), (82, 207, 9.9), (82, 208, 0.36), (83, 209, 2.6)];

/// Sonnensystem, r-Anteil (Residuen N_r = N_Sonne − N_s je Isotop, Si = 10⁶) als log10, Standardwerte von Goriely 1999
/// (A&A 342, 881), tabelliert in Arnould, Goriely & Takahashi 2007 (Phys. Rep. 450, 97, Tab. 1), auf 2 Stellen gerundet.
/// Weggelassen sind Isobare, deren Untergrenze 0 ist (s-dominiert, r-Anteil unsicher); dazwischen wird linear interpoliert.
/// Nur zum Mustervergleich: die Residuen haengen vom s-Prozess-Modell ab (typisch ±20 %, bei s-reichen Kernen mehr).
pub const SONNE_R: [(i32, f64); 111] = [
    (70, 0.89), (74, 1.29), (75, 0.58), (76, 0.94), (77, 0.58), (79, 0.68), (80, 1.45), (81, 0.61), (82, 0.79), (83, 0.64), (84, 1.37), (85, 0.46),
    (90, 0.42), (95, -0.85), (97, -1.09), (99, -0.76), (100, -0.65), (101, -0.57), (102, -0.50), (103, -0.53), (104, -0.47), (105, -0.58),
    (106, -0.77), (107, -0.68), (108, -0.92), (109, -0.76), (110, -0.81), (111, -0.82), (112, -0.75), (113, -0.91), (114, -0.76), (115, -0.95),
    (116, -1.02), (117, -0.82), (118, -0.61), (119, -0.74), (120, -0.67), (121, -1.08), (123, -0.95), (124, -0.66), (125, -0.59), (126, -0.31),
    (127, -0.07), (128, 0.17), (129, 0.03), (130, 0.20), (131, -0.09), (132, -0.19), (133, -0.51), (134, -0.41), (136, -0.48), (139, -0.80),
    (141, -0.96), (143, -1.15), (144, -1.00), (145, -1.27), (146, -1.27), (147, -1.48), (148, -1.38), (149, -1.49), (150, -1.31), (151, -1.34),
    (152, -1.24), (153, -1.31), (154, -1.23), (155, -1.33), (156, -1.24), (157, -1.33), (158, -1.21), (159, -1.22), (160, -1.13), (161, -1.13),
    (162, -1.05), (163, -1.01), (164, -0.99), (165, -1.08), (166, -1.12), (167, -1.26), (168, -1.30), (169, -1.47), (170, -1.43), (171, -1.53),
    (172, -1.42), (173, -1.50), (174, -1.41), (175, -1.52), (176, -1.53), (177, -1.62), (178, -1.72), (179, -1.86), (181, -1.97), (185, -1.82),
    (186, -1.61), (187, -1.50), (188, -1.15), (189, -0.99), (190, -0.82), (191, -0.64), (192, -0.56), (193, -0.41), (194, -0.38), (195, -0.35),
    (196, -0.52), (197, -0.72), (198, -1.02), (199, -1.29), (200, -1.48), (201, -1.58), (204, -1.58), (206, -0.71), (209, -1.30)];
pub fn sonne_r(a: i32) -> f64 {
    if a < SONNE_R[0].0 || a > SONNE_R[SONNE_R.len() - 1].0 { return f64::NAN; }
    for w in SONNE_R.windows(2) {
        let ((a0, y0), (a1, y1)) = (w[0], w[1]);
        if a >= a0 && a <= a1 { return y0 + (y1 - y0) * (a - a0) as f64 / (a1 - a0) as f64; }
    }
    f64::NAN
}

/// Ein Element (feste Ladungszahl) im Netz: Kerne von n_lo bis n_hi
#[derive(Clone)]
struct Kette {
    z: i32,
    n_lo: i32,
    /// je Kern: Massenueberschuss (MeV, atomar), Einfang-<σv> (cm³/s), β⁻-Rate (1/s), S_n (MeV)
    delta: Vec<f64>,
    sv: Vec<f64>,
    beta: Vec<f64>,
    /// α-Rate (1/s), nur gemessene α-Strahler der Tabelle (Z ≥ 82)
    alpha: Vec<f64>,
    sn: Vec<f64>,
    gemessen_hl: Vec<bool>,
    gemessen_m: Vec<bool>,
}

/// Netz und Zustand
pub struct Netz {
    ketten: Vec<Kette>,
    /// Haeufigkeit je Kern (pro Saatkern) im Neutronenbad und ausgefroren, gleiche Indizes wie ketten
    pub y: Vec<Vec<f64>>,
    pub y_aus: Vec<Vec<f64>>,
    /// Ausstroemen (Modell): mittlere Verweilzeit im Neutronenbad (s), 0 = alles bleibt bis zum Abschalten
    pub tau_strom: f64,
    pub t: f64,
    pub lg_nn: f64,
    pub t9: f64,
    pub neutronen_an: bool,
    /// Ausdehnung des Auswurfs (Modell): Neutronendichte faellt wie exp(−t/τ), Temperatur wie exp(−t/3τ); 0 = feste Dichte
    pub tau_aus: f64,
    /// Startwerte von Dichte und Temperatur fuer die Ausdehnung
    pub lg_nn0: f64,
    pub t9_0: f64,
    /// Buchhaltung (pro Saatkern): eingefangene minus abgegebene Neutronen, Betazerfaelle (Elektronen), Spaltungen, frei gewordene Energie (MeV)
    pub neutronen_netto: f64,
    pub elektronen: f64,
    pub spaltungen: f64,
    pub energie_frei: f64,
    pub einfaenge: f64,
    pub alphas: f64,
    /// Startwerte fuer die Bilanz
    a0: f64,
    z0: f64,
    m0: f64,
    /// Fluss in die Spaltung, der im naechsten Schritt als Bruchstuecke ankommt
    spalt_rest: Vec<(bool, usize, usize, f64)>,
}

fn idx_z(z: i32) -> usize { (z - Z_MIN) as usize }

impl Netz {
    /// Netz aufbauen und mit Saatkernen (z0, n0) fuellen (Haeufigkeit 1)
    pub fn neu(saat_z: i32, saat_n: i32) -> Netz {
        let mut ketten = Vec::new();
        for z in Z_MIN..=Z_MAX {
            // Massen: gemessen, sonst Modell mit dem Versatz der letzten gemessenen Kerne dieses Elements
            let mut letzte: Vec<f64> = Vec::new();
            let mut n_mess_max = -1;
            for n in z..=(3 * z).min(260) {
                if let Some(d) = delta_gemessen(z, n) { letzte.push(d - delta_modell(z, n)); n_mess_max = n; if letzte.len() > 2 { letzte.remove(0); } }
            }
            let versatz = if letzte.is_empty() { 0.0 } else { letzte.iter().sum::<f64>() / letzte.len() as f64 };
            let delta_von = |n: i32| -> (f64, bool) {
                if n <= n_mess_max { if let Some(d) = delta_gemessen(z, n) { return (d, true); } }
                (delta_modell(z, n) + versatz, false)
            };
            // untere Grenze: N = Z (Saat liegt immer darueber), obere: Neutronenabbruchkante (S_n > 0)
            let n_lo = z.max(if z == Z_MIN { 26 } else { z });
            let mut delta = vec![]; let mut gm = vec![];
            let mut n = n_lo;
            loop {
                let (d, g) = delta_von(n);
                if n > n_lo {
                    let sn = delta[delta.len() - 1] + DELTA_N - d;
                    if sn <= 0.0 || n > 3 * z { break; }
                }
                delta.push(d); gm.push(g);
                n += 1;
            }
            let anz = delta.len();
            let mut sn = vec![f64::NAN; anz];
            for i in 1..anz { sn[i] = delta[i - 1] + DELTA_N - delta[i]; }
            sn[0] = { let (d, _) = delta_von(n_lo - 1); d + DELTA_N - delta[0] };
            ketten.push(Kette { z, n_lo, delta, sv: vec![0.0; anz], beta: vec![0.0; anz], alpha: vec![0.0; anz], sn, gemessen_hl: vec![false; anz], gemessen_m: gm });
        }
        // Betaraten: Q aus dem Netz selbst (atomare Massen), Tochter muss im Netz liegen
        for zi in 0..ketten.len() {
            let z = ketten[zi].z;
            for i in 0..ketten[zi].delta.len() {
                let n = ketten[zi].n_lo + i as i32;
                let q = if zi + 1 < ketten.len() {
                    let t = &ketten[zi + 1];
                    let j = n - 1 - t.n_lo;
                    if j >= 0 && (j as usize) < t.delta.len() { ketten[zi].delta[i] - t.delta[j as usize] } else { delta_aus(z + 1, n - 1, &ketten) .map(|d| ketten[zi].delta[i] - d).unwrap_or(f64::NAN) }
                } else { ketten[zi].delta[i] - (delta_modell(z + 1, n - 1)) };
                let (lam, gem) = beta_rate(z, n, q);
                ketten[zi].beta[i] = lam; ketten[zi].gemessen_hl[i] = gem;
                ketten[zi].alpha[i] = alpha_rate(z, n);
            }
            // Einfang: <σv> fuer Ziel (z, n); Produkt (z, n+1) muss gebunden sein (im Netz)
            for i in 0..ketten[zi].delta.len() {
                let n = ketten[zi].n_lo + i as i32;
                if i + 1 >= ketten[zi].delta.len() { ketten[zi].sv[i] = 0.0; continue; }
                let snc = ketten[zi].sn[i + 1];
                ketten[zi].sv[i] = macs_mb(z, n, snc) * 1e-27 * V_T_30KEV;
            }
        }
        let y: Vec<Vec<f64>> = ketten.iter().map(|k| vec![0.0; k.delta.len()]).collect();
        let y_aus = y.clone();
        let mut nz = Netz { ketten, y, y_aus, tau_strom: 0.0, t: 0.0, lg_nn: 24.0, t9: 1.0, neutronen_an: true, tau_aus: 0.0, lg_nn0: 24.0, t9_0: 1.0, neutronen_netto: 0.0, elektronen: 0.0, spaltungen: 0.0,
            energie_frei: 0.0, einfaenge: 0.0, alphas: 0.0, a0: 0.0, z0: 0.0, m0: 0.0, spalt_rest: vec![] };
        nz.saat(saat_z, saat_n, 1.0);
        nz
    }

    /// Saatkerne setzen (ersetzt alles)
    pub fn saat(&mut self, z: i32, n: i32, menge: f64) {
        for v in self.y.iter_mut().chain(self.y_aus.iter_mut()) { for x in v.iter_mut() { *x = 0.0; } }
        if let Some((zi, i)) = self.ort(z, n) { self.y[zi][i] = menge; }
        self.t = 0.0; self.neutronen_netto = 0.0; self.elektronen = 0.0; self.spaltungen = 0.0; self.energie_frei = 0.0; self.einfaenge = 0.0; self.alphas = 0.0; self.spalt_rest.clear();
        self.a0 = self.baryonen(); self.z0 = self.ladung_kerne(); self.m0 = self.masse_ueberschuss();
    }

    fn ort(&self, z: i32, n: i32) -> Option<(usize, usize)> {
        if z < Z_MIN || z > Z_MAX { return None; }
        let k = &self.ketten[idx_z(z)];
        let i = n - k.n_lo;
        if i < 0 || i as usize >= k.delta.len() { None } else { Some((idx_z(z), i as usize)) }
    }
    pub fn n_lo(&self, z: i32) -> i32 { self.ketten[idx_z(z)].n_lo }
    pub fn n_hi(&self, z: i32) -> i32 { let k = &self.ketten[idx_z(z)]; k.n_lo + k.delta.len() as i32 - 1 }
    pub fn haeufigkeit(&self, z: i32, n: i32) -> f64 { self.ort(z, n).map(|(a, b)| self.y[a][b] + self.y_aus[a][b]).unwrap_or(0.0) }
    /// Anteil, der noch im Neutronenbad ist
    pub fn anteil_im_bad(&self) -> f64 { let a: f64 = self.y.iter().flatten().sum(); let b: f64 = self.y_aus.iter().flatten().sum(); if a + b > 0.0 { a / (a + b) } else { 0.0 } }
    /// Kennwerte eines Kerns im Netz: (S_n MeV, T½ s, T½ gemessen?, Masse gemessen?, Einfang-<σv> cm³/s)
    pub fn kern_info(&self, z: i32, n: i32) -> Option<(f64, f64, bool, bool, f64)> {
        let (zi, i) = self.ort(z, n)?; let k = &self.ketten[zi];
        // Anzeige-T½: gemessener Gesamtwert (NUBASE2020) fuer jeden Zerfallsmodus (auch β⁺/EC, α), sonst aus den Netzraten (β⁻ + α)
        let rate = k.beta[i] + k.alpha[i];
        let mut hl = if rate > 0.0 { LN2 / rate } else { f64::INFINITY };
        let mut gem = k.gemessen_hl[i];
        if let Some(r) = nuklide::roh(z, n) {
            if r.stabil { hl = f64::INFINITY; gem = true; }
            else if r.hl.is_finite() && r.hl > 0.0 && (gem || rate == 0.0) { hl = r.hl; gem = true; }
        }
        Some((k.sn[i], hl, gem, k.gemessen_m[i], k.sv[i]))
    }

    pub fn baryonen(&self) -> f64 { self.summe(|z, n| (z + n) as f64) }
    pub fn ladung_kerne(&self) -> f64 { self.summe(|z, _| z as f64) }
    pub fn masse_ueberschuss(&self) -> f64 {
        let mut s = 0.0;
        for (zi, k) in self.ketten.iter().enumerate() { for (i, d) in k.delta.iter().enumerate() { s += (self.y[zi][i] + self.y_aus[zi][i]) * d; } }
        s
    }
    fn summe(&self, f: impl Fn(i32, i32) -> f64) -> f64 {
        let mut s = 0.0;
        for (zi, k) in self.ketten.iter().enumerate() { for i in 0..k.delta.len() { let y = self.y[zi][i] + self.y_aus[zi][i]; if y != 0.0 { s += y * f(k.z, k.n_lo + i as i32); } } }
        s + self.spalt_rest.iter().map(|&(_, zi, i, m)| m * f(self.ketten[zi].z, self.ketten[zi].n_lo + i as i32)).sum::<f64>()
    }
    fn masse_rest(&self) -> f64 { self.spalt_rest.iter().map(|&(_, zi, i, m)| m * self.ketten[zi].delta[i]).sum() }
    /// Bilanz (pro Saatkern): (Baryonen ist − soll, Ladung ist − soll, Energie ist − soll in MeV)
    /// soll: Baryonen = Start + Neutronen netto − 4·α; Ladung der Kerne = Start + Elektronen (β⁻) − 2·α; frei = Massenabnahme
    pub fn bilanz(&self) -> (f64, f64, f64) {
        let db = self.baryonen() - (self.a0 + self.neutronen_netto - 4.0 * self.alphas);
        let dz = self.ladung_kerne() - (self.z0 + self.elektronen - 2.0 * self.alphas);
        let soll_frei = self.m0 + self.neutronen_netto * DELTA_N - (self.masse_ueberschuss() + self.masse_rest()) - self.alphas * DELTA_HE4;
        (db, dz, self.energie_frei - soll_frei)
    }

    /// Einen Zeitschritt dt (s) rechnen. Rueckgabe: neue Zeit.
    pub fn schritt(&mut self, dt: f64) -> f64 {
        if self.tau_aus > 0.0 && self.neutronen_an {
            let tm = self.t + dt;
            self.lg_nn = self.lg_nn0 - tm / self.tau_aus / std::f64::consts::LN_10;
            self.t9 = self.t9_0 * (-tm / (3.0 * self.tau_aus)).exp();
            if self.lg_nn < 15.0 { self.neutronen_an = false; }
        }
        let nn = if self.neutronen_an { 10f64.powf(self.lg_nn) } else { 0.0 };
        let kt = KT_PRO_T9 * self.t9;
        let saha = if self.t9 > 0.0 && self.neutronen_an { saha_dichte(self.t9) } else { 0.0 };
        // Spaltbruchstuecke aus dem letzten Schritt ankommen lassen
        for (aus, zi, i, m) in std::mem::take(&mut self.spalt_rest) { if aus { self.y_aus[zi][i] += m; } else { self.y[zi][i] += m; } }
        let mut rest = Vec::new();
        let mut y = std::mem::take(&mut self.y);
        self.loese(&mut y, false, dt, nn, saha, kt, &mut rest);
        let mut ya = std::mem::take(&mut self.y_aus);
        self.loese(&mut ya, true, dt, 0.0, 0.0, kt, &mut rest);
        // Ausstroemen (Modell): Anteil dt/τ verlaesst das Neutronenbad und friert aus
        if self.tau_strom > 0.0 && self.neutronen_an {
            let f = 1.0 - (-dt / self.tau_strom).exp();
            for (a, b) in y.iter_mut().zip(ya.iter_mut()) { for (p, q) in a.iter_mut().zip(b.iter_mut()) { let m = *p * f; *p -= m; *q += m; } }
        }
        self.y = y; self.y_aus = ya;
        self.spalt_rest = rest;
        self.t += dt;
        self.t
    }

    /// Implizites Euler-Verfahren fuer einen Teil (im Bad oder ausgefroren). Fluesse und Buchhaltung aus den neuen Werten,
    /// das passt exakt zur impliziten Gleichung (Bilanz bis auf Rundung).
    fn loese(&mut self, y: &mut [Vec<f64>], aus: bool, dt: f64, nn: f64, saha: f64, kt: f64, rest: &mut Vec<(bool, usize, usize, f64)>) {
        let mut zufluss: Vec<f64> = Vec::new(); // β-Zufluss aus der vorigen Kette, Index = N der Tochter − n_lo
        let nk = self.ketten.len();
        for zi in 0..nk {
            let k = &self.ketten[zi];
            let m = k.delta.len();
            let leer = zufluss.iter().all(|&v| v == 0.0) && y[zi].iter().all(|&v| v == 0.0);
            if leer { zufluss = vec![0.0; if zi + 1 < nk { self.ketten[zi + 1].delta.len() } else { 0 }]; continue; }
            let a: Vec<f64> = (0..m).map(|i| nn * k.sv[i]).collect();
            let b: Vec<f64> = (0..m).map(|i| if i == 0 || saha == 0.0 { 0.0 } else {
                let a_ = (k.z + k.n_lo + i as i32) as f64;
                k.sv[i - 1] * 2.0 * saha * ((a_ - 1.0) / a_).powf(1.5) * (-k.sn[i] / kt).exp()
            }).collect();
            let c: Vec<f64> = k.beta.iter().zip(k.alpha.iter()).map(|(b, a)| b + a).collect();
            let mut r: Vec<f64> = (0..m).map(|i| y[zi][i] + zufluss.get(i).copied().unwrap_or(0.0)).collect();
            // Thomas-Algorithmus: Zeile i: −dt a_{i−1} y_{i−1} + (1 + dt(a_i+b_i+c_i)) y_i − dt b_{i+1} y_{i+1} = r_i
            let mut cp = vec![0.0; m];
            let d0 = 1.0 + dt * (a[0] + b[0] + c[0]);
            cp[0] = if m > 1 { -dt * b[1] / d0 } else { 0.0 }; r[0] /= d0;
            for i in 1..m {
                let l = -dt * a[i - 1];
                let den = 1.0 + dt * (a[i] + b[i] + c[i]) - l * cp[i - 1];
                cp[i] = if i + 1 < m { -dt * b[i + 1] / den } else { 0.0 };
                r[i] = (r[i] - l * r[i - 1]) / den;
            }
            for i in (0..m.saturating_sub(1)).rev() { r[i] -= cp[i] * r[i + 1]; }
            let mut zu_neu = vec![0.0; if zi + 1 < nk { self.ketten[zi + 1].delta.len() } else { 0 }];
            for i in 0..m {
                let yi = r[i].max(0.0); r[i] = yi;
                if yi == 0.0 { continue; }
                let n = k.n_lo + i as i32;
                let (fa, fb, fc, fal) = (dt * a[i] * yi, dt * b[i] * yi, dt * k.beta[i] * yi, dt * k.alpha[i] * yi);
                if fal > 0.0 {
                    // α-Zerfall (Z−2, N−2): Tochter kommt im naechsten Schritt an (wie die Spaltbruchstuecke)
                    if let Some(o) = self.ort(k.z - 2, n - 2) {
                        self.alphas += fal; self.energie_frei += fal * (k.delta[i] - self.ketten[o.0].delta[o.1] - DELTA_HE4);
                        rest.push((aus, o.0, o.1, fal));
                    } else { r[i] += fal; }
                }
                if fa > 0.0 { self.einfaenge += fa; self.neutronen_netto += fa; self.energie_frei += fa * k.sn[i + 1]; }
                if fb > 0.0 { self.neutronen_netto -= fb; self.energie_frei -= fb * k.sn[i]; }
                if fc > 0.0 {
                    self.elektronen += fc;
                    if zi + 1 < nk {
                        let t = &self.ketten[zi + 1];
                        let j = n - 1 - t.n_lo;
                        if j >= 0 && (j as usize) < t.delta.len() { zu_neu[j as usize] += fc; self.energie_frei += fc * (k.delta[i] - t.delta[j as usize]); }
                        else { self.elektronen -= fc; r[i] += fc; } // Tochter ausserhalb des Netzes (kommt praktisch nicht vor): Kern behalten
                    } else {
                        // Zerfall ueber Z_MAX hinaus: sofortige Spaltung (Modell) in zwei Bruchstuecke mit Z1 + Z2 = Z + 1
                        let ztoch = k.z + 1;
                        let (z1, z2) = (ztoch * 2 / 5, ztoch - ztoch * 2 / 5); // asymmetrisch etwa 2:3 wie bei der Spaltung schwerer Kerne
                        let nges = n - 1;
                        let n1 = (nges as f64 * z1 as f64 / ztoch as f64).round() as i32;
                        let (mut n1, mut n2) = (n1, nges - n1);
                        let mut frei_n = 0;
                        let (hi1, hi2) = (self.n_hi(z1), self.n_hi(z2));
                        if n1 > hi1 { frei_n += n1 - hi1; n1 = hi1; }
                        if n2 > hi2 { frei_n += n2 - hi2; n2 = hi2; }
                        let (o1, o2) = (self.ort(z1, n1).unwrap(), self.ort(z2, n2).unwrap());
                        let q = k.delta[i] - self.ketten[o1.0].delta[o1.1] - self.ketten[o2.0].delta[o2.1] - frei_n as f64 * DELTA_N;
                        self.energie_frei += fc * q; self.spaltungen += fc; self.neutronen_netto -= fc * frei_n as f64;
                        rest.push((aus, o1.0, o1.1, fc)); rest.push((aus, o2.0, o2.1, fc));
                    }
                }
            }
            y[zi] = r;
            zufluss = zu_neu;
        }
    }

    /// Haeufigkeit je Massenzahl A (Index A). nach_zerfall: jede Masse ist schon an ihrem stabilen Endkern angekommen
    /// (β⁻ erhaelt A, also gleiche Verteilung) – Rueckgabe dann identisch; getrennt bleibt der Name fuer die Oberflaeche.
    pub fn haeufigkeit_a(&self) -> Vec<f64> {
        let mut v = vec![0.0; A_MAX + 1];
        for (zi, k) in self.ketten.iter().enumerate() { for i in 0..k.delta.len() { let a = (k.z + k.n_lo) as usize + i; if a <= A_MAX { v[a] += self.y[zi][i] + self.y_aus[zi][i]; } } }
        for &(_, zi, i, m) in &self.spalt_rest { let a = (self.ketten[zi].z + self.ketten[zi].n_lo) as usize + i; if a <= A_MAX { v[a] += m; } }
        v
    }
    /// Haeufigkeit je Element jetzt
    pub fn haeufigkeit_z(&self) -> Vec<f64> {
        let mut v = vec![0.0; Z_MAX as usize + 1];
        for (zi, k) in self.ketten.iter().enumerate() { v[k.z as usize] += self.y[zi].iter().chain(self.y_aus[zi].iter()).sum::<f64>(); }
        v
    }
    /// Endkern nach allen β⁻-Zerfaellen fuer Masse A: erster Kern der Isobarenkette (von der neutronenreichen Seite), der im Netz nicht mehr β⁻-zerfaellt
    pub fn endkern(&self, a: i32) -> Option<(i32, i32)> {
        let mut best: Option<(i32, i32)> = None;
        for z in Z_MIN..=Z_MAX {
            let n = a - z;
            if let Some((zi, i)) = self.ort(z, n) {
                let k = &self.ketten[zi];
                if k.beta[i] == 0.0 || LN2 / k.beta[i] > 1e17 { best = Some((z, n)); break; } else { best = Some((z + 1, n - 1)); }
            }
        }
        best
    }
    /// Menge, die nach vollstaendigem Rueckzerfall bei (z, n) landet
    pub fn nach_zerfall(&self, z: i32, n: i32) -> f64 {
        if self.endkern(z + n) == Some((z, n)) { self.haeufigkeit_a()[(z + n) as usize] } else { self.haeufigkeit(z, n) }
    }
    /// mittlere Massenzahl
    pub fn mittel_a(&self) -> f64 { let ges = self.summe(|_, _| 1.0); if ges > 0.0 { self.baryonen() / ges } else { 0.0 } }
    /// Liste aller besetzten Kerne: (z, n, y)
    pub fn besetzt(&self, min: f64) -> Vec<(i32, i32, f64)> {
        let mut o = vec![];
        for (zi, k) in self.ketten.iter().enumerate() { for i in 0..k.delta.len() { let y = self.y[zi][i] + self.y_aus[zi][i]; if y > min { o.push((k.z, k.n_lo + i as i32, y)); } } }
        o
    }
    /// r-Pfad: je Element der Kern mit der groessten Haeufigkeit im Neutronenbad (z, n, Anteil am Element)
    pub fn pfad(&self) -> Vec<(i32, i32, f64)> {
        let mut o = vec![];
        for (zi, k) in self.ketten.iter().enumerate() {
            let s: f64 = self.y[zi].iter().sum();
            if s <= 1e-12 { continue; }
            let (i, m) = self.y[zi].iter().enumerate().fold((0, 0.0), |acc, (i, &v)| if v > acc.1 { (i, v) } else { acc });
            o.push((k.z, k.n_lo + i as i32, m / s));
        }
        o
    }
    /// stabile bzw. sehr langlebige Kerne im Netz (Tal der Stabilitaet) fuer die Karte
    pub fn tal(&self) -> Vec<(i32, i32)> {
        let mut o = vec![];
        for k in &self.ketten { for i in 0..k.delta.len() { let n = k.n_lo + i as i32; if let Some(r) = nuklide::roh(k.z, n) { if r.stabil || (r.hl.is_finite() && r.hl > 3e16) { o.push((k.z, n)); } } } }
        o
    }
    pub fn anzahl_kerne(&self) -> usize { self.ketten.iter().map(|k| k.delta.len()).sum() }
}

fn delta_aus(z: i32, n: i32, ketten: &[Kette]) -> Option<f64> {
    if z < Z_MIN || z > Z_MAX { return None; }
    let k = &ketten[idx_z(z)]; let i = n - k.n_lo;
    if i >= 0 && (i as usize) < k.delta.len() { Some(k.delta[i as usize]) } else { None }
}

/// β⁻-Rate (1/s) und ob die Halbwertszeit gemessen ist
fn beta_rate(z: i32, n: i32, q: f64) -> (f64, bool) {
    if let Some(r) = nuklide::roh(z, n) {
        if r.stabil { return (0.0, true); }
        let anteil: f64 = [(r.z1, r.p1), (r.z2, r.p2), (r.z3, r.p3)].iter()
            .filter(|(m, _)| m.starts_with("B-")).map(|(_, p)| if p.is_finite() { *p / 100.0 } else { 1.0 }).sum::<f64>().min(1.0);
        let bm = r.z1.starts_with("B-") || r.z2.starts_with("B-") || r.z3.starts_with("B-");
        if r.hl.is_finite() && r.hl > 0.0 {
            if !bm { return (0.0, true); } // β⁺/EC- oder α-Strahler: kein β⁻ im Netz
            if r.hl >= 1e-5 { return (LN2 / r.hl * anteil.max(0.01), true); }
        }
    }
    if !(q > 0.0) { return (0.0, false); }
    let gg = z % 2 == 0 && n % 2 == 0; let uu = z % 2 == 1 && n % 2 == 1;
    let lg = 4.98385 - 5.74353 * q.max(0.05).log10() - if gg { 0.63588 } else { 0.0 } + if uu { 0.50544 } else { 0.0 };
    (LN2 / 10f64.powf(lg.min(30.0)), false)
}

/// α-Rate (1/s) gemessener α-Strahler (NUBASE2020) ab Z = 82; beendet den s-Prozess am Blei (²¹⁰Po → ²⁰⁶Pb)
fn alpha_rate(z: i32, n: i32) -> f64 {
    if z < 82 { return 0.0; }
    let Some(r) = nuklide::roh(z, n) else { return 0.0 };
    if r.stabil || !(r.hl.is_finite() && r.hl > 0.0) { return 0.0; }
    let anteil: f64 = [(r.z1, r.p1), (r.z2, r.p2), (r.z3, r.p3)].iter().filter(|(m, _)| *m == "A").map(|(_, p)| if p.is_finite() { *p / 100.0 } else { 1.0 }).sum::<f64>().min(1.0);
    LN2 / r.hl * anteil
}

/// Maxwell-gemittelter Einfangquerschnitt bei 30 keV (mb): Richtwert oder Systematik (Modell)
pub fn macs_mb(z: i32, n: i32, sn_compound: f64) -> f64 {
    if let Some(m) = MACS.iter().find(|m| m.0 == z && m.1 == z + n) { return m.2; }
    if !(sn_compound > 0.0) { return 0.0; }
    let a = (z + n + 1) as f64;
    let u = sn_compound.max(0.1);
    let fs = (schale_f(n + 1) + schale_f(z)) / (a / 2.0).powf(2.0 / 3.0);
    let ln = 6.22526 - 3.07786 * a.ln() + 0.35948 * (a * u).sqrt() + 0.31668 * fs + 0.57233 * fs * u.sqrt();
    ln.exp().clamp(1e-3, 5000.0)
}

/// Ein ganzer Lauf ohne Oberflaeche: Bestrahlung (dauer_s) bei lg_nn, t9, dann Ausfrieren und Rueckzerfall bis t_ende.
pub fn lauf(lg_nn: f64, t9: f64, dauer_s: f64, dt: f64, t_ende: f64) -> Netz {
    let mut nz = Netz::neu(26, 30);
    nz.lg_nn = lg_nn; nz.t9 = t9; nz.neutronen_an = true;
    while nz.t < dauer_s - 1e-12 { let d = dt.min(dauer_s - nz.t); nz.schritt(d); }
    nz.neutronen_an = false;
    zerfall_bis(&mut nz, t_ende);
    nz
}
/// Rueckzerfall mit wachsender Schrittweite bis t_ende
pub fn zerfall_bis(nz: &mut Netz, t_ende: f64) {
    let mut d: f64 = 1e-3;
    while nz.t < t_ende { let s = d.min(t_ende - nz.t); nz.schritt(s); d = (d * 1.15).min(nz.t * 0.2).max(1e-3); }
}
