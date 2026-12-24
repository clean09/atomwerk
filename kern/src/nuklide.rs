//! Nuklidtabelle (IAEA) und Kernmassen. Messwerte zuerst, sonst Weizsaecker (Modell).
use crate::daten::nuklide_tabelle::NUKLIDE;
use crate::daten::RohNuklid;
use crate::elemente::ELEMENTE;
use crate::typen::*;

pub fn anzahl() -> usize { NUKLIDE.len() }
pub fn alle() -> &'static [RohNuklid] { &NUKLIDE }

pub fn roh(z: i32, n: i32) -> Option<&'static RohNuklid> {
    if z < 0 || n < 0 { return None; }
    NUKLIDE.binary_search_by(|r| (r.z, r.n).cmp(&(z as u32, n as u32))).ok().map(|i| &NUKLIDE[i])
}
pub fn symbol(z: i32) -> &'static str { ELEMENTE.get(z as usize).map(|e| e.0).unwrap_or("?") }
pub fn elementname(z: i32) -> &'static str { ELEMENTE.get(z as usize).map(|e| e.1).unwrap_or("unbekannt") }

/// Kurzname wie ¹⁴C, p, n
pub fn kurzname(z: i32, n: i32) -> String {
    match (z, n) {
        (0, 0) => "—".into(),
        (1, 0) => "p".into(),
        (0, 1) => "n".into(),
        (0, k) => format!("{}n", k),
        _ => format!("{}{}", hoch((z + n) as i64), symbol(z)),
    }
}

/// Bindungsenergie der Atomhuelle (alle Z Elektronen), Lunney et al., in MeV
pub fn huellenbindung_neutral(z: i32) -> f64 { crate::atom::huellenbindung(z, z) }

/// Weizsaecker-Bindungsenergie (MeV), Modell. Parameter an mittelschweren und schweren Kernen angepasst; fuer A < 20
/// unbrauchbar (z. B. ²He: B = -37 MeV). Leichte Kerne ohne Messwert bilden deshalb keinen Compound (fusion.rs).
pub fn weizsaecker_bindung(z: i32, n: i32) -> f64 {
    let a = (z + n) as f64;
    if a < 1.0 { return 0.0; }
    let (zf, nf) = (z as f64, n as f64);
    let delta = if z % 2 == 0 && n % 2 == 0 { 11.18 / a.sqrt() } else if z % 2 == 1 && n % 2 == 1 { -11.18 / a.sqrt() } else { 0.0 };
    15.75 * a - 17.8 * a.powf(2.0 / 3.0) - 0.711 * zf * (zf - 1.0).max(0.0) / a.cbrt() - 23.7 * (nf - zf) * (nf - zf) / a + delta
}

/// Kernmasse in MeV (nackter Kern). Zweiter Wert: aus Messung?
pub fn kernmasse(z: i32, n: i32) -> (f64, bool) {
    if z == 0 && n == 0 { return (0.0, true); }
    if z == 0 { return (n as f64 * M_N, n == 1); }
    if let Some(r) = roh(z, n) {
        if r.me.is_finite() {
            let a = (z + n) as f64;
            let atom = a * U_MEV + r.me / 1000.0;
            return (atom - z as f64 * M_E + huellenbindung_neutral(z), true);
        }
    }
    (z as f64 * M_P + n as f64 * M_N - weizsaecker_bindung(z, n), false)
}
pub fn masse_k(z: i32, n: i32) -> f64 { kernmasse(z, n).0 }

/// Atommasse (neutrales Atom) in MeV: Messwert A*u + Massenueberschuss, sonst Modell. Zweiter Wert: gemessen?
pub fn atommasse(z: i32, n: i32) -> (f64, bool) {
    if z == 0 { return kernmasse(z, n); }
    if let Some(r) = roh(z, n) {
        if r.me.is_finite() { return (((z + n) as f64) * U_MEV + r.me / 1000.0, true); }
    }
    (kernmasse(z, n).0 + z as f64 * M_E - huellenbindung_neutral(z), false)
}

pub fn gesamtbindung(z: i32, n: i32) -> f64 { z as f64 * M_P + n as f64 * M_N - masse_k(z, n) }
pub fn trennung_n(z: i32, n: i32) -> f64 { if n < 1 { f64::INFINITY } else { masse_k(z, n - 1) + M_N - masse_k(z, n) } }
pub fn trennung_p(z: i32, n: i32) -> f64 { if z < 1 { f64::INFINITY } else { masse_k(z - 1, n) + M_P - masse_k(z, n) } }
pub fn trennung_alpha(z: i32, n: i32) -> f64 { if z < 2 || n < 2 { f64::INFINITY } else { masse_k(z - 2, n - 2) + masse_k(2, 2) - masse_k(z, n) } }

pub fn ww_radius(a: i32) -> f64 { 1.2 * (a.max(1) as f64).cbrt() }
/// Anzeige-Radius (rms-Ladungsradius gemessen, sonst 1,2*A^(1/3))
pub fn radius(z: i32, n: i32) -> (f64, Herkunft) {
    if let Some(r) = roh(z, n) {
        if r.radius.is_finite() && r.radius > 0.0 { return (r.radius, Herkunft::Gemessen); }
    }
    (ww_radius(z + n), Herkunft::Modell("R = 1,2 fm * A^(1/3)"))
}

/// Halbwertszeit aus der Tabelle: Some(INF) = stabil, None = fehlt
pub fn hl_tabelle(z: i32, n: i32) -> Option<f64> {
    let r = roh(z, n)?;
    if r.stabil { return Some(f64::INFINITY); }
    if r.hl.is_finite() && r.hl > 0.0 { Some(r.hl) } else { None }
}
pub fn massen_gemessen(z: i32, n: i32) -> bool { kernmasse(z, n).1 }

/// ist der Kern teilchenstabil gebunden (nach Massen)?
pub fn teilchenstabil(z: i32, n: i32) -> bool {
    !(trennung_n(z, n) < 0.0 || trennung_p(z, n) < 0.0)
}

pub fn steckbrief_json(z: i32, n: i32) -> String {
    let (m, mg) = kernmasse(z, n);
    let (rad, rh) = radius(z, n);
    let r = roh(z, n);
    let hl = hl_tabelle(z, n);
    let (hlw, hlh) = match hl {
        Some(h) => (h, Herkunft::Gemessen),
        None => { let (h, hh) = crate::zerfall::halbwertszeit_modell(z, n); (h, hh) }
    };
    let zk = crate::zerfall::kanaele(z, n, z);
    let zf: Vec<String> = zk.iter().map(|k| format!("{{\"art\":{},\"anteil\":{},\"q\":{},\"herkunft\":{}}}", jstr(&k.art.name()), jnum(k.anteil), jnum(k.q), k.herkunft.json())).collect();
    format!("{{\"z\":{},\"n\":{},\"a\":{},\"symbol\":{},\"element\":{},\"name\":{},\"kernmasse\":{},\"masse_herkunft\":{},\"radius\":{},\"radius_herkunft\":{},\"bindungsenergie\":{},\"bindung_je_nukleon\":{},\"sn\":{},\"sp\":{},\"salpha\":{},\"spin_paritaet\":{},\"haeufigkeit\":{},\"halbwertszeit\":{},\"halbwertszeit_herkunft\":{},\"stabil\":{},\"teilchenstabil\":{},\"in_tabelle\":{},\"zerfaelle\":{}}}",
        z, n, z + n, jstr(symbol(z)), jstr(elementname(z)), jstr(&kurzname(z, n)), jnum(m),
        if mg { Herkunft::Gemessen.json() } else { Herkunft::Modell("Weizsaecker-Massenformel").json() },
        jnum(rad), rh.json(), jnum(gesamtbindung(z, n)), jnum(if z + n > 0 { gesamtbindung(z, n) / (z + n) as f64 } else { 0.0 }),
        jnum(trennung_n(z, n)), jnum(trennung_p(z, n)), jnum(trennung_alpha(z, n)),
        jstr(r.map(|r| r.jp).unwrap_or("")), jnum(r.map(|r| if r.haeufigkeit.is_finite() { r.haeufigkeit } else { 0.0 }).unwrap_or(0.0)),
        jnum(hlw), hlh.json(), hlw.is_infinite(), teilchenstabil(z, n), r.is_some(), jarr(&zf))
}

/// Alle Nuklide fuer die Nuklidkarte: [z,n,log10(T1/2/s) (-99 unbekannt, 99 stabil),Hauptzerfall,stabil]
pub fn karte_json() -> String {
    let mut o = String::from("[");
    for (i, r) in NUKLIDE.iter().enumerate() {
        if i > 0 { o.push(','); }
        let (z, n) = (r.z as i32, r.n as i32);
        let (lg, stabil) = if r.stabil { (99.0, true) } else {
            match hl_tabelle(z, n) { Some(h) => (h.log10(), false), None => (-99.0, false) }
        };
        let haupt = if r.stabil { "stabil".to_string() } else { crate::zerfall::hauptzerfall(z, n) };
        o.push_str(&format!("[{},{},{:.3},{},{}]", z, n, lg, jstr(&haupt), stabil));
    }
    o.push(']');
    o
}
