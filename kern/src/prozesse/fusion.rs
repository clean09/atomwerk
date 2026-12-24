use crate::koerper::*;
use crate::nuklide::*;
use crate::regelwerk::*;
use crate::typen::*;
use crate::zerfall::Kin;

/// Kontaktradius zweier Kerne (fm): Summe der Wechselwirkungsradien plus 1 fm Reichweite der Kernkraft
pub fn kontakt_kerne(a1: i32, a2: i32) -> f64 { ww_radius(a1) + ww_radius(a2) + 1.0 }
/// Coulomb-Barriere (MeV) bei Kontakt
pub fn barriere(z1: i32, a1: i32, z2: i32, a2: i32) -> f64 { E2 * (z1 * z2) as f64 / (ww_radius(a1) + ww_radius(a2)) }

/// Fusion zu einem Compoundkern (starke WW) und schwache Fusion p+p -> d e+ nu
/// Hoechste Kernladung eines Compoundkerns (Oganesson, Z = 118)
pub const Z_MAX_COMPOUND: i32 = 118;

/// Darf ein Kern (z, n) als Compoundkern oder Tochter entstehen? Fuer A <= 20 nur mit gemessener Masse
/// (AME2020/NUBASE2020), weil die Weizsaecker-Formel bei leichten Kernen versagt (Modellannahme).
pub fn compound_moeglich(z: i32, n: i32) -> bool { z + n > 20 || massen_gemessen(z, n) }

pub struct Fusion;
impl Prozess for Fusion {
    fn name(&self) -> &'static str { "fusion" }
    fn beschreibung(&self) -> &'static str { "Verschmelzen zweier Kerne zum angeregten Compoundkern (Anregung = Q + Stossenergie), danach Abregung; p+p ueber schwache WW" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Compoundkern-Modell, geometrischer Wirkungsquerschnitt") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _ctx: &Kontext, _rng: &mut Zufall) -> Vec<Kandidat> {
        let ((z1, n1), (z2, n2)) = match (a.art, b.art) { (Art::Kern { z: z1, n: n1 }, Art::Kern { z: z2, n: n2 }) => ((z1, n1), (z2, n2)), _ => return vec![] };
        if z1 + z2 == 0 { return vec![]; }
        // Atome mit Huelle (neutral, also ohne Coulomb-Kraft) duerfen erst unter dem Kernpotential verschmelzen
        if a.elektronen > 0 && b.elektronen > 0 && z1 > 0 && z2 > 0 && ecm < barriere(z1, z1 + n1, z2, z2 + n2) { return vec![]; }
        let (zc, nc) = (z1 + z2, n1 + n2);
        // Grenze der Kernkarte: Der schwerste je erzeugte Kern ist Oganesson (Z = 118, Og-294; Oganessian et al.,
        // Phys. Rev. C 74, 044602 (2006)). Bei noch schwereren Stosssystemen (z. B. U + U, Z = 184) bildet sich kein
        // Compoundkern: Die Kerne beruehren sich kurz, tauschen Nukleonen und trennen sich wieder (Quasispaltung).
        // Modell: hier kein Fusionskanal, das Paar streut elastisch.
        if zc > Z_MAX_COMPOUND { return vec![]; }
        let (m1, m2, mc) = (masse_k(z1, n1), masse_k(z2, n2), masse_k(zc, nc));
        let qf = m1 + m2 - mc;
        let estar = qf + ecm + a.anregung + b.anregung;
        let rc = kontakt_kerne(z1 + n1, z2 + n2);
        let sgeo = std::f64::consts::PI * rc * rc;
        let mut v = Vec::new();
        // Leichte Compoundkerne ohne gemessenen Zustand (z. B. ²He, ³Li, ⁵Be): AME2020/NUBASE2020 kennen dort keinen
        // Kern und keine Resonanz. Das pp-System hat im ¹S₀-Kanal nur einen virtuellen Zustand (Streulaenge
        // a_pp = -7,8 fm), kein Compoundniveau. Die Weizsaecker-Formel ist erst fuer mittelschwere Kerne angepasst
        // (fuer ²He liefert sie B = -37 MeV, ein reines Artefakt). Modell: kein Compoundkanal, das Paar streut
        // elastisch; der schwache Kanal p+p -> d e+ nu unten bleibt.
        let compound_erlaubt = compound_moeglich(zc, nc);
        if estar > 0.0 && compound_erlaubt {
            let mut c = Kandidat::neu("fusion", "Fusion", 0.8 * sgeo, qf,
                vec![Produkt::kern_e(zc, nc, a.elektronen + b.elektronen).mit_anregung(estar)],
                Herkunft::Modell("Compoundkern-Modell"));
            c.austausch = Some("starke WW".into());
            c.hinweis = format!("Compoundkern {} mit E* = {} MeV", kurzname(zc, nc), dez(estar, 2));
            v.push(c);
        }
        if (z1, n1, z2, n2) == (1, 0, 1, 0) {
            let q = 2.0 * masse_k(1, 0) - masse_k(1, 1) - M_E;
            let s0 = 4.01e-23; // S(0) = 4,01e-25 MeV*barn in MeV*fm^2
            let sigma = s0 / ecm.max(1e-4);
            let mut c = Kandidat::neu("fusion", "Fusion (schwach)", sigma, q,
                vec![Produkt::kern_e(1, 1, a.elektronen + b.elektronen), Produkt::teil("e+"), Produkt::teil("nu_e")],
                Herkunft::Modell("astrophysikalischer S-Faktor S(0)=4,01e-25 MeV b"));
            c.kin = Kin::Beta { zd: 1, minus: false };
            c.austausch = Some("W⁺".into());
            v.push(c);
        }
        v
    }
}
