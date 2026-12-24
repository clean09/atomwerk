use crate::koerper::*;
use crate::regelwerk::*;
use crate::teilchen::{self, Klasse};
use crate::typen::*;

/// Zerfaelle von Leptonen, Hadronen und Bosonen nach PDG-Verzweigungen
pub struct Teilchenzerfall;
impl Prozess for Teilchenzerfall {
    fn name(&self) -> &'static str { "teilchenzerfall" }
    fn beschreibung(&self) -> &'static str { "Zerfaelle von Myon, Tau, Pionen, Kaonen, Hyperonen, Delta, J/psi, D, B, W, Z, Higgs, Top (PDG-Hauptkanaele, renormiert)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Gemessen }
    fn einzeln(&self, k: &Koerper, _ctx: &Kontext, _rng: &mut Zufall) -> Vec<Kandidat> {
        let id = match k.art { Art::Teilchen(i) => i, _ => return vec![] };
        let t = teilchen::get(id);
        let mut v = Vec::new();
        let m = k.masse();
        if k.virt > 0.0 {
            // virtuelles W aus dem Betazerfall: Es steht nur fuer das Paar e + Neutrino, aus dem es gebildet wurde
            // (Elektron-Flavour, siehe `Welt::wende_an`). Ein Zerfall in mu oder tau wuerde die Elektron-Leptonenzahl
            // des urspruenglichen Zerfalls aendern.
            let (lep, nu): (&[&str], &[&str]) = if t.ladung3 < 0 { (&["e-"], &["nu_e~"]) } else { (&["e+"], &["nu_e"]) };
            for i in 0..lep.len() {
                let p = vec![Produkt::teil(lep[i]), Produkt::teil(nu[i])];
                // <=: bei verschwindender Neutrinoenergie ist die Masse des W gleich m_e (Rundung zulassen)
                if p.iter().map(|x| x.masse()).sum::<f64>() <= m + 1e-12 {
                    let mut c = Kandidat::neu("teilchenzerfall", "Zerfall des virtuellen W", 1.0, m - p.iter().map(|x| x.masse()).sum::<f64>(), p, Herkunft::Gesetz);
                    c.austausch = Some(t.symbol.clone());
                    v.push(c);
                }
            }
            return v;
        }
        for z in &t.zerfaelle {
            let prod: Vec<Produkt> = z.produkte.iter().map(|&p| Produkt::neu(Art::aus_id(p))).collect();
            let msum: f64 = prod.iter().map(|p| p.masse()).sum();
            if msum >= m { continue; }
            let mut c = Kandidat::neu("teilchenzerfall", "Zerfall", z.anteil, m - msum, prod, if t.klasse == Klasse::Quark { Herkunft::Modell("Quarkzerfall, Stromquarkmasse") } else { Herkunft::Gemessen });
            c.austausch = Some(match z.kraft { 'w' => if t.ladung3 > 0 || t.klasse == Klasse::Boson && t.ladung3 != 0 { "W±".to_string() } else { "W±/Z".to_string() }, 'e' => "Photon".to_string(), _ => "Gluon (starke WW)".to_string() });
            v.push(c);
        }
        v
    }
}
