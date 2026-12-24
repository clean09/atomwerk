use crate::atom;
use crate::koerper::*;

use crate::regelwerk::*;
use crate::typen::*;

/// Strahlende Rekombination: Ion + langsames Elektron -> Ion mit einem Elektron mehr + Photon.
/// Die frei werdende Energie ist die Bindungsenergie des Elektrons in der Huelle (gemessen, eV-Bereich).
pub struct Rekombination;
impl Prozess for Rekombination {
    fn name(&self) -> &'static str { "rekombination" }
    fn beschreibung(&self) -> &'static str { "Kern faengt ein langsames Elektron in die Huelle ein und sendet ein Photon aus; haeufig nur, wenn die Stossenergie kleiner als die Bindungsenergie ist (sigma ~ 1/E)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Bindungsenergien gemessen; Querschnitt vereinfacht ~ E_bind/E") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, ctx: &Kontext, _rng: &mut Zufall) -> Vec<Kandidat> {
        let e = Art::aus_key("e-");
        let (k, el) = if a.art.ist_kern() { (a, b) } else { (b, a) };
        if el.art != e { return vec![]; }
        let (z, n) = match k.art { Art::Kern { z, n } if z >= 1 && k.elektronen < z => (z, n), _ => return vec![] };
        let ne = k.elektronen;
        let bind = atom::huellenbindung(z, ne + 1) - atom::huellenbindung(z, ne);
        if bind <= 0.0 { return vec![]; }
        let rc = 30.0; // Einfang schon beim Anflug (Modell): weit vor dem Kern, wo die Bahn noch genau gerechnet ist
        let mut anteil = (bind / ecm.max(1e-12)).min(1.0);
        // Gasentladung (Modell): Volumenrekombination ist dort vernachlaessigbar, Ionen werden an der Kathode neutralisiert
        if ctx.roehre { anteil *= 1e-3; }
        let mut p = Produkt::kern_e(z, n, ne + 1);
        p.anregung = k.anregung;
        let mut c = Kandidat::neu("rekombination", "Rekombination", std::f64::consts::PI * rc * rc * anteil, bind, vec![p, Produkt::teil("gamma")],
            Herkunft::Modell("Bindungsenergien gemessen; Querschnitt vereinfacht ~ E_bind/E"));
        c.austausch = Some("Photon".into());
        vec![c]
    }
}
