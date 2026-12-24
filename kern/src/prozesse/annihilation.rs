use crate::koerper::*;
use crate::regelwerk::*;
use crate::teilchen;
use crate::typen::*;

/// Annihilation: e- e+ -> 2 gamma, p p-bar und n n-bar -> Pionen
pub struct Annihilation;
impl Prozess for Annihilation {
    fn name(&self) -> &'static str { "annihilation" }
    fn beschreibung(&self) -> &'static str { "e- + e+ -> 2 gamma (Dirac-Querschnitt, exakt), Nukleon + Antinukleon -> Pionen (Multiplizitaet gewuerfelt)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Dirac-Wirkungsquerschnitt; Pionen-Multiplizitaet gewuerfelt") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _ctx: &Kontext, rng: &mut Zufall) -> Vec<Kandidat> {
        let (ea, ep) = (Art::aus_key("e-"), Art::aus_key("e+"));
        let (pbar, nbar) = (Art::aus_key("p~"), Art::aus_key("n~"));
        let (ma, mb) = (a.masse(), b.masse());
        let minv = ecm + ma + mb;
        let ist = |x: Art, y: Art| (a.art == x && b.art == y) || (a.art == y && b.art == x);
        if ist(ea, ep) {
            // Dirac-Querschnitt (exakt, siehe photo::dirac_annihilation_fm2); frueher pi r_e^2 / b_cm, das ist bei kleinen
            // Geschwindigkeiten doppelt so gross (b_cm = v_rel/2) und bei hohen Energien viel zu gross
            let s = (minv * minv).max(4.0 * M_E * M_E * (1.0 + 1e-12));
            let sigma = crate::prozesse::photo::dirac_annihilation_fm2(s).min(1e6);
            let mut c = Kandidat::neu("annihilation", "Annihilation", sigma, 2.0 * M_E, vec![Produkt::teil("gamma"), Produkt::teil("gamma")], Herkunft::Gesetz);
            c.austausch = Some("Elektron (virtuell)".into());
            return vec![c];
        }
        let nukleon = if ist(Art::Kern { z: 1, n: 0 }, pbar) { true } else if ist(Art::Kern { z: 0, n: 1 }, nbar) { true } else { false };
        if nukleon {
            // Ladung: p+pbar = 0 -> gleich viele pi+ und pi-
            let paare = [1usize, 2, 3][rng.wahl(&[0.3, 0.5, 0.2])];
            let neutral = [0usize, 1, 2, 3][rng.wahl(&[0.25, 0.35, 0.25, 0.15])];
            let mut prod = Vec::new();
            for _ in 0..paare { prod.push(Produkt::teil("pi+")); prod.push(Produkt::teil("pi-")); }
            for _ in 0..neutral { prod.push(Produkt::teil("pi0")); }
            if prod.len() < 2 { prod.push(Produkt::teil("pi0")); prod.push(Produkt::teil("pi0")); }
            let msum: f64 = prod.iter().map(|p| p.masse()).sum();
            if msum >= minv { prod = vec![Produkt::teil("pi+"), Produkt::teil("pi-")]; }
            let q = ma + mb - prod.iter().map(|p| p.masse()).sum::<f64>();
            let beta = ((ecm / (ma + mb)).max(1e-6)).sqrt().min(1.0);
            let mut c = Kandidat::neu("annihilation", "Annihilation", 10.0 / beta, q, prod, Herkunft::Modell("Pionen-Multiplizitaet gewuerfelt"));
            c.austausch = Some("Gluon/Quark-Austausch".into());
            return vec![c];
        }
        let _ = teilchen::katalog;
        vec![]
    }
}
