use crate::koerper::*;
use crate::regelwerk::*;
use crate::typen::*;

/// Elastische Kernstreuung bei Kontakt (Rutherford-Streuung auf Abstand ergibt sich aus der Coulomb-Kraft)
pub struct Elastisch;
impl Prozess for Elastisch {
    fn name(&self) -> &'static str { "elastisch" }
    fn beschreibung(&self) -> &'static str { "Streuung ohne Reaktion: Rutherford-Bahnen durch Coulomb-Kraft, bei Kontakt isotrope Kernstreuung" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("isotrope Streuung im Schwerpunktsystem bei Kontakt") }
    fn paar(&self, a: &Koerper, b: &Koerper, _ecm: f64, _ctx: &Kontext, _rng: &mut Zufall) -> Vec<Kandidat> {
        if !(a.art.ist_kern() && b.art.ist_kern()) { return vec![]; }
        let mut c = Kandidat::neu("elastisch", "Streuung", 0.0, 0.0, vec![a.produkt(), b.produkt()], Herkunft::Modell("isotrope Streuung"));
        c.elastisch = true;
        vec![c]
    }
}
