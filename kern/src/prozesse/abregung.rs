use crate::compound::{self, Weg};
use crate::koerper::*;
use crate::nuklide::*;
use crate::regelwerk::*;
use crate::spaltung;
use crate::typen::*;

/// Abregung angeregter Kerne: Gamma, Abdampfen von n/p/alpha, Spaltung
pub struct Abregung;
impl Prozess for Abregung {
    fn name(&self) -> &'static str { "abregung" }
    fn beschreibung(&self) -> &'static str { "angeregte Kerne: Gamma-Kaskade, Verdampfung von n, p, alpha (Weisskopf-Ewing), Spaltung (Spaltbarriere)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Weisskopf-Ewing-Verdampfung, Hill-Wheeler-Spaltbarriere") }
    fn einzeln(&self, k: &Koerper, _ctx: &Kontext, rng: &mut Zufall) -> Vec<Kandidat> {
        let (z, n) = match k.art { Art::Kern { z, n } if k.anregung > 0.0 => (z, n), _ => return vec![] };
        let e = k.anregung;
        let ne = k.elektronen;
        let hk = Herkunft::Modell("Weisskopf-Ewing-Verdampfung");
        let o = match compound::waehle(z, n, e, rng) { Some(o) => o, None => return vec![] };
        let c = match o.weg {
            Weg::Gamma => {
                let ed = if e < 0.05 || rng.gleich() < 0.5 { 0.0 } else { e * (0.1 + 0.8 * rng.gleich()) };
                Kandidat::neu("abregung", "Gamma-Abregung", 1.0, e - ed, vec![Produkt::kern_e(z, n, ne).mit_anregung(ed), Produkt::teil("gamma")], Herkunft::Modell("Gamma-Kaskade, Zwischenniveaus gewuerfelt"))
            }
            Weg::Neutron | Weg::Proton | Weg::Alpha => {
                let (ze, ne_, emit) = match o.weg { Weg::Neutron => (0, 1, Produkt::kern(0, 1)), Weg::Proton => (1, 0, Produkt::kern(1, 0)), _ => (2, 2, Produkt::kern(2, 2)) };
                let ed = if (z - ze) + (n - ne_) <= 4 { 0.0 } else { (e - o.schwelle - o.eps).max(0.0) };
                let art = match o.weg { Weg::Neutron => "Neutronenemission", Weg::Proton => "Protonenemission", _ => "Alpha-Emission" };
                let mut prod = vec![Produkt::kern_e(z - ze, n - ne_, ne).mit_anregung(ed), emit];
                if matches!(o.weg, Weg::Proton | Weg::Alpha) { verteile_elektronen(&mut prod, ne); }
                let mut c = Kandidat::neu("abregung", art, 1.0, e - o.schwelle - ed, prod, hk);
                c.austausch = Some("starke WW".into());
                c
            }
            Weg::Spaltung => {
                match spaltung::produkte(z, n, e, ne, rng) {
                    Some((p1, p2, _)) => {
                        let (a, b) = match (p1.art, p2.art) { (Art::Kern { z: z1, n: n1 }, Art::Kern { z: z2, n: n2 }) => ((z1, n1), (z2, n2)), _ => return vec![] };
                        let q = masse_k(z, n) + e - masse_k(a.0, a.1) - masse_k(b.0, b.1);
                        let mut c = Kandidat::neu("abregung", "Spaltung", 1.0, q, vec![p1, p2], Herkunft::Modell("Doppel-Gauss-Fragmentverteilung, Viola-TKE"));
                        c.austausch = Some("starke WW (Spaltung)".into());
                        c
                    }
                    None => return vec![],
                }
            }
        };
        vec![c]
    }
}
