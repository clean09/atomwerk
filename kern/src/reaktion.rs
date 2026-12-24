//! Vorschau auf Reaktionskanaele eines Paars bei gegebener Energie, ohne die Kammer zu veraendern.
use crate::compound::{self, Weg};
use crate::koerper::*;
use crate::nuklide::*;
use crate::prozesse::fusion::kontakt_kerne;
use crate::regelwerk::*;
use crate::spaltung;
use crate::typen::*;

#[derive(Clone, Debug)]
pub struct KanalInfo {
    pub art: String,
    pub gleichung: String,
    pub eingang: Vec<String>,
    pub produkte: Vec<String>,
    /// Gesamt-Q ab Eingang bis zu den Grundzustaenden der genannten Produkte (MeV)
    pub q: f64,
    pub barriere: f64,
    pub p_tunnel: f64,
    /// Wirkungsquerschnitt in fm^2 (ohne Tunnelfaktor)
    pub sigma: f64,
    /// relative Wahrscheinlichkeit unter den reaktiven Kanaelen (Summe 1)
    pub anteil: f64,
    pub herkunft: Herkunft,
    pub hinweis: String,
}

fn koerper_ruhend(art: Art, id: u32) -> Koerper {
    Koerper { id, art, x: 0.0, y: 0.0, px: 0.0, py: 0.0, anregung: 0.0, elektronen: 0, atom_n: 0, uhr: f64::INFINITY, virt: 0.0, gen: 0, m: masse_von(art, 0.0, 0), spalt: false }
}

/// Moegliche Kanaele (mit Q, Barriere, Wahrscheinlichkeit, Herkunft) fuer a + b bei Energie `ecm` (MeV, ab Unendlich im Schwerpunktsystem)
pub fn vorschau(a: Art, b: Art, ecm: f64) -> Vec<KanalInfo> {
    let (ka, kb) = (koerper_ruhend(a, 1), koerper_ruhend(b, 2));
    let rw = Regelwerk::standard();
    let mut rng = Zufall::neu(12345);
    let ctx = Kontext { verstaerkung: 1.0, roehre: false };
    let kand = rw.paar(&ka, &kb, ecm, &ctx, &mut rng);
    let (z1, z2) = (ka.ladung3() / 3, kb.ladung3() / 3);
    let (a1, a2) = match (a, b) { (Art::Kern { z, n }, Art::Kern { z: zz, n: nn }) => (z + n, zz + nn), _ => (0, 0) };
    let rbar = if a1 > 0 && a2 > 0 { ww_radius(a1) + ww_radius(a2) } else { 5.0 };
    let v = if z1 * z2 > 0 { E2 * (z1 * z2) as f64 / rbar } else { 0.0 };
    let (ma, mb) = (ka.masse(), kb.masse());
    let mu = ma * mb / (ma + mb).max(1e-9);
    let pt = if z1 * z2 > 0 { compound::durchlass_geladen(z1, z2, mu, rbar, ecm.max(1e-9)) } else { 1.0 };
    let namen_ein = vec![ka.name(), kb.name()];
    let mut liste: Vec<KanalInfo> = Vec::new();
    for c in kand.iter().filter(|c| !c.elastisch && c.gewicht > 0.0) {
        if c.produkte.len() == 1 && c.produkte[0].anregung > 0.0 {
            if let Art::Kern { z: zc, n: nc } = c.produkte[0].art {
                let estar = c.produkte[0].anregung;
                let wege = compound::wege(zc, nc, estar);
                let summe: f64 = wege.iter().map(|w| w.gewicht).sum();
                let (m1, m2) = (ka.masse(), kb.masse());
                for w in &wege {
                    let (prod, q): (Vec<String>, f64) = match w.weg {
                        Weg::Neutron => (vec![kurzname(zc, nc - 1), "n".into()], m1 + m2 - masse_k(zc, nc - 1) - M_N),
                        Weg::Proton => (vec![kurzname(zc - 1, nc), "p".into()], m1 + m2 - masse_k(zc - 1, nc) - M_P),
                        Weg::Alpha => (vec![kurzname(zc - 2, nc - 2), kurzname(2, 2)], m1 + m2 - masse_k(zc - 2, nc - 2) - masse_k(2, 2)),
                        Weg::Gamma => (vec![kurzname(zc, nc), "γ".into()], m1 + m2 - masse_k(zc, nc)),
                        Weg::Spaltung => {
                            let mut r = Zufall::neu(777);
                            let (f1, f2, _) = spaltung::fragmente(zc, nc, estar, &mut r);
                            (vec![kurzname(f1.0, f1.1), kurzname(f2.0, f2.1), "Spaltneutronen".into()], m1 + m2 - masse_k(f1.0, f1.1) - masse_k(f2.0, f2.1))
                        }
                    };
                    let art = match w.weg { Weg::Gamma => "Einfang (Gamma)", Weg::Spaltung => "Spaltung", _ => "Compoundkern, Abdampfen" };
                    liste.push(KanalInfo {
                        art: art.into(),
                        gleichung: format!("{} + {} → {}* → {} + {} MeV", namen_ein[0], namen_ein[1], kurzname(zc, nc), prod.join(" + "), dez(q, 2)),
                        eingang: namen_ein.clone(), produkte: prod, q, barriere: v, p_tunnel: pt, sigma: c.gewicht * w.gewicht / summe,
                        anteil: 0.0, herkunft: Herkunft::Modell("Compoundkern, Weisskopf-Ewing"), hinweis: format!("E* = {} MeV", dez(estar, 2)),
                    });
                }
                continue;
            }
        }
        let prod: Vec<String> = c.produkte.iter().map(|p| p.name()).collect();
        liste.push(KanalInfo {
            art: c.art.to_string(),
            gleichung: format!("{} + {} → {} + {} MeV", namen_ein[0], namen_ein[1], prod.join(" + "), dez(c.q, 2)),
            eingang: namen_ein.clone(), produkte: prod, q: c.q, barriere: v, p_tunnel: pt, sigma: c.gewicht, anteil: 0.0, herkunft: c.herkunft, hinweis: c.hinweis.clone(),
        });
    }
    let tot: f64 = liste.iter().map(|k| k.sigma * k.p_tunnel).sum();
    for k in liste.iter_mut() { k.anteil = if tot > 0.0 { k.sigma * k.p_tunnel / tot } else { 0.0 }; }
    liste
}

pub fn vorschau_json(a: Art, b: Art, ecm: f64) -> String {
    let liste = vorschau(a, b, ecm);
    let teile: Vec<String> = liste.iter().map(|k| format!(
        "{{\"art\":{},\"gleichung\":{},\"produkte\":{},\"q\":{},\"barriere\":{},\"tunnelwahrscheinlichkeit\":{},\"wirkungsquerschnitt_fm2\":{},\"anteil\":{},\"herkunft\":{},\"hinweis\":{}}}",
        jstr(&k.art), jstr(&k.gleichung), jarr(&k.produkte.iter().map(|p| jstr(p)).collect::<Vec<_>>()), jnum(k.q), jnum(k.barriere), jnum(k.p_tunnel), jnum(k.sigma), jnum(k.anteil), k.herkunft.json(), jstr(&k.hinweis))).collect();
    let (ka, kb) = (koerper_ruhend(a, 1), koerper_ruhend(b, 2));
    let rc = match (a, b) { (Art::Kern { z, n }, Art::Kern { z: z2, n: n2 }) => kontakt_kerne(z + n, z2 + n2), _ => 5.0 };
    format!("{{\"eingang\":[{},{}],\"ecm\":{},\"kontaktradius_fm\":{},\"kanaele\":{}}}", jstr(&ka.name()), jstr(&kb.name()), jnum(ecm), jnum(rc), jarr(&teile))
}

/// Q-Wert einer Reaktion aus Atommassen neutraler Atome (Summe Eingang minus Summe Ausgang),
/// `lepton_me` = zusaetzlich abzuziehende Leptonenmassen in Einheiten von m_e
/// (z. B. beta+: 2, Elektroneneinfang: 0). Neutronen als (0,1).
pub fn q_atom(ein: &[(i32, i32)], aus: &[(i32, i32)], lepton_me: f64) -> f64 {
    let m = |l: &[(i32, i32)]| -> f64 { l.iter().map(|k| atommasse(k.0, k.1).0).sum() };
    m(ein) - m(aus) - lepton_me * M_E
}
