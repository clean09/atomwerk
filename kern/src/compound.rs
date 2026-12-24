//! Abregung angeregter Kerne: Weisskopf-Ewing-Verdampfung (n, p, alpha), Gamma, Spaltung (Modell).
use crate::nuklide::*;
use crate::spaltung;
use crate::typen::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weg { Neutron, Proton, Alpha, Gamma, Spaltung }

#[derive(Clone, Debug)]
pub struct Option_ {
    pub weg: Weg,
    pub gewicht: f64,
    /// Schwelle S (MeV) des Teilchenkanals
    pub schwelle: f64,
    /// gewuerfelte kinetische Energie des Teilchens im Schwerpunktsystem
    pub eps: f64,
}

fn dichte(a: f64, u: f64) -> f64 {
    let u = u + 1.0; // Rueckverschiebung, Modell
    std::f64::consts::PI.sqrt() * (2.0 * (a * u).sqrt()).exp() / (12.0 * a.powf(0.25) * u.powf(1.25))
}

/// Durchlaessigkeit fuer ein geladenes Teilchen (Z_e) aus Tochterkern (Z_d) bei Energie eps (WKB, Modell)
pub fn durchlass_geladen(z1: i32, z2: i32, mu: f64, r: f64, eps: f64) -> f64 {
    if z1 * z2 == 0 { return 1.0; }
    let v = E2 * (z1 * z2) as f64 / r;
    if eps >= v { return 1.0 - 0.5 * v / eps; }
    let x = (eps / v).clamp(1e-12, 1.0);
    // Gamow-Integral ueber die Barriere von r bis zum Umkehrpunkt: 2*sqrt(2 mu eps)/hbarc * r_t*(acos(sqrt x) - sqrt(x(1-x)))
    let rt = r / x;
    let g = 2.0 * (2.0 * mu * eps).sqrt() / HBARC * rt * (x.sqrt().acos() - (x * (1.0 - x)).sqrt());
    0.5 * (-2.0 * g).exp()
}

const NGITTER: usize = 40;
/// Eichfaktor der Teilchenkanaele gegen Spaltung und Gamma (Modell: Neutronenstreuung/Spaltung ~ 1 bei 1 MeV)
const KAPPA: f64 = 0.003;

/// Wege eines angeregten Kerns mit Gewichten (relativ), ohne Zufall fuer die Teilchenenergie
fn gewichte(z: i32, n: i32, estar: f64, rng: Option<&mut Zufall>) -> Vec<Option_> {
    let mut res = Vec::new();
    let mc = masse_k(z, n);
    let a_c = (z + n) as f64;
    let mut rng = rng;
    for (weg, ze, ne, g, mt) in [(Weg::Neutron, 0, 1, 2.0, M_N), (Weg::Proton, 1, 0, 2.0, M_P), (Weg::Alpha, 2, 2, 1.0, masse_k(2, 2))] {
        let (zd, nd) = (z - ze, n - ne);
        if zd < 0 || nd < 0 || zd + nd < 1 { continue; }
        // Tochter ohne gemessenen Zustand (z. B. ²He, Dineutron): kein Kanal (Modell, siehe `fusion::compound_moeglich`)
        if !crate::prozesse::fusion::compound_moeglich(zd, nd) { continue; }
        let s = masse_k(zd, nd) + mt - mc;
        if estar <= s { continue; }
        let emax = estar - s;
        let ad = (zd + nd) as f64 / 8.0;
        let ae = (ze + ne) as f64;
        let mu = mt * (a_c - ae) / a_c;
        let r = ww_radius(zd + nd) + ww_radius(ze + ne);
        let sigma_geo = std::f64::consts::PI * r * r;
        let mut cum = [0.0f64; NGITTER];
        let mut summe = 0.0;
        for i in 0..NGITTER {
            let eps = emax * (i as f64 + 0.5) / NGITTER as f64;
            let t = durchlass_geladen(zd, ze, mu, r, eps);
            let beitrag = eps * sigma_geo * t * dichte(ad, emax - eps);
            summe += beitrag;
            cum[i] = summe;
        }
        let de = emax / NGITTER as f64;
        let faktor = 2.0 * std::f64::consts::PI * g * mu / (std::f64::consts::PI.powi(2) * HBARC * HBARC);
        let gew = if z >= 70 { KAPPA } else { 1.0 } * faktor * summe * de;
        if !(gew > 0.0) { continue; }
        let eps = match rng.as_deref_mut() {
            Some(r) => {
                let x = r.gleich() * summe;
                let i = cum.iter().position(|c| *c >= x).unwrap_or(NGITTER - 1);
                emax * (i as f64 + r.gleich()) / NGITTER as f64
            }
            None => 0.0,
        };
        res.push(Option_ { weg, gewicht: gew, schwelle: s, eps });
    }
    // Spaltung (nur schwere Kerne)
    if z >= 70 {
        let pf = spaltung::durchlass(z, n, estar);
        let uex = (estar - spaltung::barriere(z, n)).max(0.0);
        let nf = pf * (1.0 + 20.0 * uex * uex);
        if nf > 1e-12 { res.push(Option_ { weg: Weg::Spaltung, gewicht: nf, schwelle: 0.0, eps: 0.0 }); }
    }
    // Gamma: effektive Kanalzahl, an Neutroneneinfang U-235 geeicht (alpha = sigma_g/sigma_f ~ 0,17), Modell
    if estar > 0.0 { res.push(Option_ { weg: Weg::Gamma, gewicht: if z >= 70 { 0.15 } else { 0.001 }, schwelle: 0.0, eps: 0.0 }); }
    res
}

pub fn wege(z: i32, n: i32, estar: f64) -> Vec<Option_> { gewichte(z, n, estar, None) }

pub fn waehle(z: i32, n: i32, estar: f64, rng: &mut Zufall) -> Option<Option_> {
    let v = gewichte(z, n, estar, None);
    if v.is_empty() { return None; }
    let w: Vec<f64> = v.iter().map(|o| o.gewicht).collect();
    let i = rng.wahl(&w);
    let mut o = v[i].clone();
    if matches!(o.weg, Weg::Neutron | Weg::Proton | Weg::Alpha) {
        // Energie wuerfeln (zweiter Durchlauf mit Zufall; gleiche Gewichte)
        let w2 = gewichte(z, n, estar, Some(rng));
        if let Some(x) = w2.into_iter().find(|x| x.weg == o.weg) { o.eps = x.eps; }
    }
    Some(o)
}

/// Mittlere Lebensdauer des angeregten Zustands in s (Modell): ist ein Teilchen- oder Spaltkanal offen,
/// tau = hbar/Gamma mit Gamma = N/(2 pi rho(E*)), begrenzt auf [1e-22 s, 1e-15 s]; sonst reiner
/// Gamma-Zerfall mit 6,6e-15 s (Gamma_gamma = 0,1 eV)
pub fn lebensdauer(z: i32, n: i32, estar: f64) -> f64 {
    let w = wege(z, n, estar);
    let summe: f64 = w.iter().filter(|o| o.weg != Weg::Gamma).map(|o| o.gewicht).sum();
    if summe <= 0.0 { return HBAR_S / 1e-7; }
    let rho = dichte(((z + n) as f64 / 8.0).max(0.3), estar);
    let gamma = summe / (2.0 * std::f64::consts::PI * rho);
    (HBAR_S / gamma).clamp(1e-22, 1e-15)
}
