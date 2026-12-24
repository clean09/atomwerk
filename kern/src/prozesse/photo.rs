use crate::atom;
use crate::koerper::*;
use crate::nuklide::*;
use crate::regelwerk::*;
use crate::typen::*;

fn partner<'a>(a: &'a Koerper, b: &'a Koerper) -> Option<&'a Koerper> {
    if a.art.ist_photon() && !b.art.ist_photon() { Some(b) } else if b.art.ist_photon() && !a.art.ist_photon() { Some(a) } else { None }
}

/// Photoabsorptionsquerschnitt (fm^2) des Kerns (Z, N) bei der Photonenenergie `e` (MeV, Schwerpunktsystem).
/// Deuteron: Bethe-Peierls-Form (E1) sigma ~ sqrt(B) (E-B)^(3/2) / E^3 ueber der gemessenen Bindungsenergie
/// B = 2,2246 MeV (AME2020), Maximum bei E = 2B = 4,45 MeV, Hoehe 2,5 mb (gemessene d(gamma,n)p-Daten, EXFOR: rund 2,4-2,5 mb);
/// das Integral bis 40 MeV ist dann 32 mb MeV, nahe der TRK-Summe 60 NZ/A = 30 mb MeV (Modell).
/// Schwerere Kerne: Riesendipolresonanz als Lorentz-Kurve, Lage E0 nach Berman-Fultz, Breite 5 MeV, Flaeche
/// (pi/2) sigma0 Gamma gleich der TRK-Summe 60 NZ/A mb MeV mal 1,2 (Austauschanteil) (Modell; ergibt z. B. Pb-208
/// 455 mb, gemessen rund 640 mb bei 4 MeV Breite). Wird auch vom thermischen Photonenbad (welt.rs) benutzt.
pub fn photoabsorption_fm2(z: i32, n: i32, e: f64) -> f64 {
    if z + n < 2 || e <= 0.0 { return 0.0; }
    let af = (z + n) as f64;
    let sigma_mb = if z + n == 2 && z == 1 {
        let b = 2.2246;
        if e <= b { return 0.0; }
        2.5 * 8.0 * b * b.sqrt() * (e - b).powf(1.5) / (e * e * e)
    } else {
        let e0 = 31.2 * af.powf(-1.0 / 3.0) + 20.6 * af.powf(-1.0 / 6.0);
        let g = 5.0;
        // Flaeche der Lorentz-Kurve (pi/2) s0 g = 1,2 * 60 NZ/A mb MeV (TRK-Summenregel)
        let s0 = 72.0 * (n as f64) * (z as f64) / af * 2.0 / (std::f64::consts::PI * g);
        s0 * e * e * g * g / ((e * e - e0 * e0).powi(2) + e * e * g * g)
    };
    sigma_mb * 0.1 // 1 mb = 0,1 fm^2
}

/// Photodesintegration: gamma + Kern -> angeregter Kern (Riesenresonanz), danach Abdampfen
pub struct Photodesintegration;
impl Prozess for Photodesintegration {
    fn name(&self) -> &'static str { "photodesintegration" }
    fn beschreibung(&self) -> &'static str { "gamma wird vom Kern aufgenommen (Riesendipolresonanz, Lorentz-Kurve); der angeregte Kern dampft n, p oder alpha ab" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Riesendipolresonanz (Lorentz), Summenregel TRK") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let k = match partner(a, b) { Some(k) => k, None => return vec![] };
        let (z, n) = match k.art { Art::Kern { z, n } if z + n >= 2 => (z, n), _ => return vec![] };
        let e = ecm;
        if e <= 0.0 { return vec![]; }
        let sigma = photoabsorption_fm2(z, n, e);
        if sigma <= 0.0 { return vec![]; }
        let mut c = Kandidat::neu("photodesintegration", "Photoabsorption", sigma, 0.0,
            vec![Produkt::kern_e(z, n, k.elektronen).mit_anregung(k.anregung + e)], Herkunft::Modell("Riesendipolresonanz"));
        c.austausch = Some("Photon".into());
        vec![c]
    }
}

/// Paarbildung gamma -> e- e+ im Feld eines Kerns (ab 1,022 MeV)
pub struct Paarbildung;
impl Prozess for Paarbildung {
    fn name(&self) -> &'static str { "paarbildung" }
    fn beschreibung(&self) -> &'static str { "gamma + Kern -> e- + e+ + Kern, Schwelle 2 m_e c^2 = 1,022 MeV, Bethe-Heitler-Querschnitt" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Bethe-Heitler, im Schwellenbereich interpoliert") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let k = match partner(a, b) { Some(k) => k, None => return vec![] };
        let (z, n) = match k.art { Art::Kern { z, n } if z >= 1 => (z, n), _ => return vec![] };
        if ecm <= 2.0 * M_E { return vec![]; }
        let kk = ecm / M_E;
        let asym = 28.0 / 9.0 * (2.0 * kk).ln() - 218.0 / 27.0;
        let f = (1.0 - 2.0 / kk).powi(3) * (0.41 + asym.max(0.0));
        let sigma = ALPHA * R_E * R_E * (z * z) as f64 * f;
        let mut c = Kandidat::neu("paarbildung", "Paarbildung", sigma, -2.0 * M_E,
            vec![k.produkt(), Produkt::teil("e-"), Produkt::teil("e+")], Herkunft::Modell("Bethe-Heitler"));
        c.austausch = Some("Photon (Kernfeld)".into());
        vec![c]
    }
}

/// Breit-Wheeler-Wirkungsquerschnitt (fm^2) fuer gamma + gamma -> e- + e+ bei der Schwerpunktsenergie^2 s (MeV^2)
/// (Gesetz, QED niedrigster Ordnung; Breit & Wheeler 1934):
///   sigma = (pi r_e^2 / 2) (1 - b^2) [ (3 - b^4) ln((1 + b)/(1 - b)) - 2 b (2 - b^2) ],  b = sqrt(1 - 4 m_e^2 c^4 / s).
/// Schwelle s = 4 m_e^2 (b -> 0: sigma ~ pi r_e^2 b), Maximum 1,70e-25 cm^2 = 17,0 fm^2 bei s = 1,97 * 4 m_e^2 (b = 0,70),
/// fuer grosse s faellt sigma wie (4 pi r_e^2 m_e^2 / s)(ln(s/m_e^2) - 1).
pub fn breit_wheeler_fm2(s: f64) -> f64 {
    let s0 = 4.0 * M_E * M_E;
    if s <= s0 { return 0.0; }
    let b = (1.0 - s0 / s).sqrt();
    let b2 = b * b;
    let l = if b < 1e-4 { 2.0 * b + 2.0 * b * b2 / 3.0 } else { ((1.0 + b) / (1.0 - b)).ln() };
    let v = std::f64::consts::PI * R_E * R_E / 2.0 * (1.0 - b2) * ((3.0 - b2 * b2) * l - 2.0 * b * (2.0 - b2));
    v.max(0.0)
}
/// Paarvernichtung e- + e+ -> 2 gamma (Dirac 1930), als Funktion von s (MeV^2): sigma = sigma_BW / (2 b^2) mit demselben b
/// (detailliertes Gleichgewicht: gleiche Uebergangsamplitude, Phasenraum p_gamma^2 / p_e^2 = 1/b^2, Faktor 1/2 fuer zwei
/// gleiche Photonen). Langsamer Grenzfall: sigma -> pi r_e^2 c / v_rel. Gesetz.
pub fn dirac_annihilation_fm2(s: f64) -> f64 {
    let s0 = 4.0 * M_E * M_E;
    if s <= s0 { return 0.0; }
    let b2 = 1.0 - s0 / s;
    if b2 < 1e-12 { return std::f64::consts::PI * R_E * R_E / 1e-6; }
    breit_wheeler_fm2(s) / (2.0 * b2)
}

/// Breit-Wheeler-Paarbildung gamma + gamma -> e- + e+ (Licht wird Materie, ganz ohne Kern). Im thermischen
/// Photonenbad (welt.rs) als Ratengleichung; zwei sichtbare Photonen treffen sich in 2D praktisch nie.
pub struct BreitWheeler;
impl Prozess for BreitWheeler {
    fn name(&self) -> &'static str { "breit_wheeler" }
    fn beschreibung(&self) -> &'static str { "gamma + gamma -> e- + e+ (Breit-Wheeler, ab s = 4 m_e^2 c^4); im heissen Photonenbad mit der Vernichtung e+ e- -> 2 gamma im Gleichgewicht" }
    fn herkunft(&self) -> Herkunft { Herkunft::Gesetz }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        if !(a.art.ist_photon() && b.art.ist_photon()) { return vec![]; }
        let s = ecm * ecm;
        let sigma = breit_wheeler_fm2(s);
        if sigma <= 0.0 { return vec![]; }
        let mut c = Kandidat::neu("breit_wheeler", "Breit-Wheeler-Paarbildung", sigma, -2.0 * M_E, vec![Produkt::teil("e-"), Produkt::teil("e+")], Herkunft::Gesetz);
        c.austausch = Some("Elektron (virtuell)".into());
        vec![c]
    }
}

/// Compton-Streuung an freien Elektronen (Klein-Nishina)
pub struct Compton;
impl Prozess for Compton {
    fn name(&self) -> &'static str { "compton" }
    fn beschreibung(&self) -> &'static str { "gamma + e -> gamma' + e, Klein-Nishina-Gesamtquerschnitt, Winkel isotrop (Naeherung)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Klein-Nishina (Querschnitt exakt, Winkelverteilung isotrop genaehert)") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let k = match partner(a, b) { Some(k) => k, None => return vec![] };
        if !(k.art == Art::aus_key("e-") || k.art == Art::aus_key("e+")) { return vec![]; }
        let s = (ecm + M_E).powi(2);
        let eps = (s - M_E * M_E) / (2.0 * M_E);
        let x = eps / M_E;
        if x < 1e-6 { return vec![]; }
        let l = (1.0 + 2.0 * x).ln();
        let sigma = 2.0 * std::f64::consts::PI * R_E * R_E * ((1.0 + x) / (x * x) * (2.0 * (1.0 + x) / (1.0 + 2.0 * x) - l / x) + l / (2.0 * x) - (1.0 + 3.0 * x) / (1.0 + 2.0 * x).powi(2));
        let mut c = Kandidat::neu("compton", "Compton-Streuung", sigma, 0.0, vec![k.produkt(), Produkt::teil("gamma")], Herkunft::Modell("Klein-Nishina"));
        c.austausch = Some("Elektron (virtuell)".into());
        vec![c]
    }
}

/// Photoeffekt/Ionisation: gamma + Atom -> Ion + e-
pub struct Photoeffekt;
impl Prozess for Photoeffekt {
    fn name(&self) -> &'static str { "photoeffekt" }
    fn beschreibung(&self) -> &'static str { "gamma loest das aeusserste Elektron aus Atom oder Ion; Energie ueber der Ionisierungsenergie wird kinetische Energie des Elektrons" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Ionisierungsenergien: Messwert (Z<=36 neutral) sonst Slater; Querschnitt wasserstoffartig ~ E^-3") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let k = match partner(a, b) { Some(k) => k, None => return vec![] };
        let (z, n) = match k.art { Art::Kern { z, n } if k.elektronen >= 1 && z >= 1 => (z, n), _ => return vec![] };
        let (ion0, _) = atom::ionisierungsenergie_ion(z, k.elektronen);
        // aus einem angeregten Atom ist die Ionisierung um die Anregungsenergie leichter
        let ion = (ion0 - crate::niveaus::anregung_ev(z, n, k.elektronen, k.atom_n)).max(1e-3);
        let e_ev = ecm * 1e6;
        if e_ev <= ion { return vec![]; }
        let sigma = 6.3e8 / (z * z) as f64 * (ion / e_ev).powi(3);
        let aus = Produkt::kern_e(z, n, k.elektronen - 1).mit_anregung(k.anregung);
        let q = -(aus.masse() + M_E - k.masse());
        let mut c = Kandidat::neu("photoeffekt", "Photoeffekt", sigma, q, vec![aus, Produkt::teil("e-")], Herkunft::Modell("Photoeffekt, Slater-Ionisierungsenergie"));
        c.austausch = Some("Photon".into());
        let _ = n;
        vec![c]
    }
}
