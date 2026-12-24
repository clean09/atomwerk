use crate::koerper::*;
use crate::regelwerk::*;
use crate::spaltung;
use crate::typen::*;
use crate::zerfall::{self, ZArt};

/// Radioaktive Zerfaelle von Kernen im Grundzustand nach Tabelle (Halbwertszeit, Verzweigung)
pub struct Kernzerfall;
impl Prozess for Kernzerfall {
    fn name(&self) -> &'static str { "kernzerfall" }
    fn beschreibung(&self) -> &'static str { "alpha, beta, Elektroneneinfang, p/n-Emission, Spontanspaltung, Cluster; Halbwertszeiten und Verzweigungen aus der IAEA-Tabelle" }
    fn herkunft(&self) -> Herkunft { Herkunft::Gemessen }
    fn einzeln(&self, k: &Koerper, _ctx: &Kontext, rng: &mut Zufall) -> Vec<Kandidat> {
        let (z, n) = match k.art { Art::Kern { z, n } if k.anregung == 0.0 && k.atom_n == 0 => (z, n), _ => return vec![] };
        let mut v = Vec::new();
        for zk in zerfall::kanaele(z, n, k.elektronen) {
            let mut produkte = zk.produkte.clone();
            let mut q = zk.q;
            if zk.art == ZArt::Spaltung {
                if let Some((p1, p2, _)) = spaltung::produkte(z, n, 0.0, k.elektronen, rng) {
                    produkte = vec![p1, p2];
                    if let (Art::Kern { z: z1, n: n1 }, Art::Kern { z: z2, n: n2 }) = (p1.art, p2.art) {
                        q = crate::nuklide::atommasse(z, n).0 - crate::nuklide::atommasse(z1, n1).0 - crate::nuklide::atommasse(z2, n2).0;
                    }
                } else { continue; }
            }
            if let Some((lo, hi)) = zk.anr {
                let e = lo + (hi - lo) * rng.gleich();
                produkte[0].anregung = e;
            }
            let mut c = Kandidat::neu("kernzerfall", "Zerfall", zk.anteil, q, produkte, zk.herkunft);
            c.kin = zk.kin;
            c.austausch = zk.austausch.map(|s| s.to_string());
            c.hinweis = zk.art.name();
            v.push(c);
        }
        v
    }
}
