//! Teilchenkatalog des Standardmodells (PDG-Werte) samt Hadronen aus Quarks.
use crate::typen::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Farbe { Keine, Triplett, Antitriplett, Oktett, Singlett }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Klasse { Quark, Lepton, Boson, Hadron }

#[derive(Clone, Debug)]
pub struct TZerfall {
    pub anteil: f64,           // Verzweigung (renormiert auf 1)
    pub produkte: Vec<u16>,
    pub kraft: char,           // 'w' schwach, 'e' elektromagnetisch, 's' stark
}
#[derive(Clone, Debug)]
pub struct TeilchenDef {
    pub id: u16,
    pub key: String,
    pub symbol: String,
    pub name: String,
    pub anti: u16,
    pub masse: f64,        // MeV
    pub ladung3: i32,      // in Dritteln der Elementarladung
    pub spin2: i32,        // 2*Spin
    pub baryon3: i32,      // 3*Baryonenzahl
    pub lepton: [i32; 3],
    pub farbe: Farbe,
    pub generation: u8,
    pub lebensdauer: f64,  // s, INFINITY = stabil / nicht frei
    pub klasse: Klasse,
    pub quarks: String,    // z. B. "uud", Grossbuchstabe = Antiquark
    pub zerfaelle: Vec<TZerfall>,
    pub herkunft: Herkunft,
}
impl TeilchenDef {
    pub fn ist_frei_stabil(&self) -> bool { self.lebensdauer.is_infinite() }
}

// key|anti|symbol|name|masse|q3|s2|B3|L|farbe|gen|tau|klasse|quarks|zerfall
// q3 und B3 = "*" bei Hadronen: werden aus dem Quarkinhalt berechnet.
const TABELLE: &str = "\
u|u~|u|Up-Quark|2.16|2|1|1|0,0,0|T|1|inf|Q|-|-
d|d~|d|Down-Quark|4.67|-1|1|1|0,0,0|T|1|inf|Q|-|-
s|s~|s|Strange-Quark|93.4|-1|1|1|0,0,0|T|2|inf|Q|-|-
c|c~|c|Charm-Quark|1270|2|1|1|0,0,0|T|2|inf|Q|-|-
b|b~|b|Bottom-Quark|4180|-1|1|1|0,0,0|T|3|inf|Q|-|-
t|t~|t|Top-Quark|172760|2|1|1|0,0,0|T|3|4.63e-25|Q|-|100:W+,b@w
e-|e+|e⁻|Elektron|0.51099895|-3|1|0|1,0,0|K|1|inf|L|-|-
mu-|mu+|μ⁻|Myon|105.6583755|-3|1|0|0,1,0|K|2|2.1969811e-6|L|-|100:e-,nu_e~,nu_mu@w
tau-|tau+|τ⁻|Tauon|1776.86|-3|1|0|0,0,1|K|3|2.903e-13|L|-|17.82:e-,nu_e~,nu_tau@w;17.39:mu-,nu_mu~,nu_tau@w;10.82:pi-,nu_tau@w;25.49:pi-,pi0,nu_tau@w;9.26:pi-,pi0,pi0,nu_tau@w;9.31:pi-,pi-,pi+,nu_tau@w
nu_e|nu_e~|νₑ|Elektron-Neutrino|0|0|1|0|1,0,0|K|1|inf|L|-|-
nu_mu|nu_mu~|ν_μ|Myon-Neutrino|0|0|1|0|0,1,0|K|2|inf|L|-|-
nu_tau|nu_tau~|ν_τ|Tau-Neutrino|0|0|1|0|0,0,1|K|3|inf|L|-|-
g||g|Gluon|0|0|2|0|0,0,0|O|-|inf|B|-|-
gamma||γ|Photon|0|0|2|0|0,0,0|K|-|inf|B|-|-
W+|W-|W⁺|W-Boson|80377|3|2|0|0,0,0|K|-|3.16e-25|B|-|10.7:e+,nu_e@w;10.6:mu+,nu_mu@w;11.4:tau+,nu_tau@w;33.7:u,d~@w;33.6:c,s~@w
Z||Z|Z-Boson|91187.6|0|2|0|0,0,0|K|-|2.64e-25|B|-|3.37:e-,e+@w;3.37:mu-,mu+@w;3.37:tau-,tau+@w;6.67:nu_e,nu_e~@w;6.67:nu_mu,nu_mu~@w;6.67:nu_tau,nu_tau~@w;11.6:u,u~@w;15.2:d,d~@w;15.2:s,s~@w;12.0:c,c~@w;15.1:b,b~@w
H||H|Higgs-Boson|125250|0|0|0|0,0,0|K|-|1.6e-22|B|-|58.2:b,b~@w;6.3:tau-,tau+@w;2.9:c,c~@w;8.2:g,g@s;0.23:gamma,gamma@e;0.15:Z,gamma@w
p|p~|p|Proton|938.27208816|*|1|*|0,0,0|H|1|inf|H|uud|-
n|n~|n|Neutron|939.56542052|*|1|*|0,0,0|H|1|878.4|H|udd|100:p,e-,nu_e~@w
pi+|pi-|π⁺|Pion (positiv)|139.57039|*|0|*|0,0,0|H|1|2.6033e-8|H|uD|99.9877:mu+,nu_mu@w;0.0123:e+,nu_e@w
pi0||π⁰|Pion (neutral)|134.9768|*|0|*|0,0,0|H|1|8.43e-17|H|uU|98.823:gamma,gamma@e;1.174:gamma,e+,e-@e
K+|K-|K⁺|Kaon (positiv)|493.677|*|0|*|0,0,0|H|2|1.238e-8|H|uS|63.56:mu+,nu_mu@w;20.67:pi+,pi0@w;5.58:pi+,pi+,pi-@w;5.07:pi0,e+,nu_e@w;3.35:pi0,mu+,nu_mu@w;1.76:pi+,pi0,pi0@w
K0|K0~|K⁰|Kaon (neutral)|497.611|*|0|*|0,0,0|H|2|1e-10|H|dS|34.6:pi+,pi-@w;15.4:pi0,pi0@w;10.0:pi0,pi0,pi0@w;6.3:pi+,pi-,pi0@w;10.1:pi-,e+,nu_e@w;10.1:pi+,e-,nu_e~@w;6.7:pi-,mu+,nu_mu@w;6.7:pi+,mu-,nu_mu~@w
K_S||K_S|Kaon kurz|497.611|0|0|0|0,0,0|H|2|8.954e-11|H|dS|69.2:pi+,pi-@w;30.7:pi0,pi0@w
K_L||K_L|Kaon lang|497.611|0|0|0|0,0,0|H|2|5.116e-8|H|dS|19.5:pi0,pi0,pi0@w;12.5:pi+,pi-,pi0@w;20.27:pi-,e+,nu_e@w;20.27:pi+,e-,nu_e~@w;13.52:pi-,mu+,nu_mu@w;13.52:pi+,mu-,nu_mu~@w
eta||η|Eta-Meson|547.862|0|0|0|0,0,0|H|1|5.02e-19|H|uU|39.4:gamma,gamma@e;32.7:pi0,pi0,pi0@s;22.9:pi+,pi-,pi0@s;4.2:pi+,pi-,gamma@e
Lambda|Lambda~|Λ|Lambda-Baryon|1115.683|*|1|*|0,0,0|H|2|2.632e-10|H|uds|63.9:p,pi-@w;35.8:n,pi0@w
Sigma+|Sigma~-|Σ⁺|Sigma-plus|1189.37|*|1|*|0,0,0|H|2|8.018e-11|H|uus|51.57:p,pi0@w;48.31:n,pi+@w
Sigma0|Sigma~0|Σ⁰|Sigma-null|1192.642|*|1|*|0,0,0|H|2|7.4e-20|H|uds|100:Lambda,gamma@e
Sigma-|Sigma~+|Σ⁻|Sigma-minus|1197.449|*|1|*|0,0,0|H|2|1.479e-10|H|dds|99.848:n,pi-@w
Xi0|Xi~0|Ξ⁰|Xi-null|1314.86|*|1|*|0,0,0|H|2|2.90e-10|H|uss|99.52:Lambda,pi0@w
Xi-|Xi~+|Ξ⁻|Xi-minus|1321.71|*|1|*|0,0,0|H|2|1.639e-10|H|dss|99.887:Lambda,pi-@w
Omega-|Omega~+|Ω⁻|Omega-minus|1672.45|*|3|*|0,0,0|H|2|8.21e-11|H|sss|67.8:Lambda,K-@w;23.6:Xi0,pi-@w;8.6:Xi-,pi0@w
Delta++|Delta~--|Δ⁺⁺|Delta-plusplus|1232|*|3|*|0,0,0|H|1|5.63e-24|H|uuu|100:p,pi+@s
Delta+|Delta~-|Δ⁺|Delta-plus|1232|*|3|*|0,0,0|H|1|5.63e-24|H|uud|66.7:p,pi0@s;33.3:n,pi+@s
Delta0|Delta~0|Δ⁰|Delta-null|1232|*|3|*|0,0,0|H|1|5.63e-24|H|udd|66.7:n,pi0@s;33.3:p,pi-@s
Delta-|Delta~+|Δ⁻|Delta-minus|1232|*|3|*|0,0,0|H|1|5.63e-24|H|ddd|100:n,pi-@s
Jpsi||J/ψ|J/Psi|3096.9|0|2|0|0,0,0|H|2|7.1e-21|H|cC|5.97:e-,e+@e;5.96:mu-,mu+@e;2.1:pi+,pi-,pi0@s;0.21:p,p~@s
D+|D-|D⁺|D-Meson (positiv)|1869.66|*|0|*|0,0,0|H|2|1.033e-12|H|cD|8.7:K0~,e+,nu_e@w;9.4:K-,pi+,pi+@w;5.6:K0~,pi+@w
D0|D0~|D⁰|D-Meson (neutral)|1864.84|*|0|*|0,0,0|H|2|4.103e-13|H|cU|3.95:K-,pi+@w;3.5:K-,e+,nu_e@w;8.2:K-,pi+,pi0@w
B+|B-|B⁺|B-Meson (positiv)|5279.34|*|0|*|0,0,0|H|3|1.638e-12|H|uB|0.48:D0~,pi+@w;0.1:Jpsi,K+@w;10.8:D0~,e+,nu_e@w
B0|B0~|B⁰|B-Meson (neutral)|5279.66|*|0|*|0,0,0|H|3|1.519e-12|H|dB|0.25:D-,pi+@w;0.07:Jpsi,K0@w;10.3:D-,e+,nu_e@w
";

fn quark_q3(c: char) -> i32 {
    let q = match c.to_ascii_lowercase() { 'u' | 'c' | 't' => 2, _ => -1 };
    if c.is_ascii_uppercase() { -q } else { q }
}
pub fn quark_gen(c: char) -> u8 { match c.to_ascii_lowercase() { 'u' | 'd' => 1, 's' | 'c' => 2, _ => 3 } }

fn anti_symbol(t: &TeilchenDef) -> String {
    let mut z: Vec<char> = t.symbol.chars().collect();
    let n = z.len();
    let letzt = z[n - 1];
    for c in z.iter_mut().skip(1) {
        if *c == '⁺' { *c = '⁻'; } else if *c == '⁻' { *c = '⁺'; }
    }
    let _ = letzt;
    let querstrich = match t.klasse {
        Klasse::Quark => true,
        Klasse::Lepton => t.ladung3 == 0,
        Klasse::Boson => false,
        Klasse::Hadron => t.baryon3 != 0 || t.ladung3 == 0,
    };
    if querstrich { z.insert(1, '\u{304}'); }
    z.into_iter().collect()
}

static KATALOG: OnceLock<Vec<TeilchenDef>> = OnceLock::new();

pub fn katalog() -> &'static [TeilchenDef] {
    KATALOG.get_or_init(baue)
}
static INDEX: OnceLock<std::collections::HashMap<String, usize>> = OnceLock::new();
pub fn finde(key: &str) -> Option<&'static TeilchenDef> {
    // Schluessel -> Position (erster Treffer wie bei der linearen Suche); schnell, weil Kontaktpruefungen es oft brauchen
    let idx = INDEX.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for (i, t) in katalog().iter().enumerate() { m.entry(t.key.clone()).or_insert(i); }
        m
    });
    idx.get(key).map(|&i| &katalog()[i])
}
pub fn id(key: &str) -> u16 {
    finde(key).unwrap_or_else(|| panic!("Teilchen {} unbekannt", key)).id
}
pub fn get(id: u16) -> &'static TeilchenDef { &katalog()[id as usize] }

fn baue() -> Vec<TeilchenDef> {
    struct Roh { key: String, anti: String, zeile: Vec<String> }
    let mut roh: Vec<Roh> = Vec::new();
    for l in TABELLE.lines() {
        if l.trim().is_empty() { continue; }
        let f: Vec<String> = l.split('|').map(|s| s.to_string()).collect();
        assert!(f.len() == 15, "Katalogzeile fehlerhaft: {}", l);
        roh.push(Roh { key: f[0].clone(), anti: f[1].clone(), zeile: f });
    }
    // Basisteilchen + Antiteilchen
    let mut liste: Vec<TeilchenDef> = Vec::new();
    let mut anti_map: Vec<(String, String)> = Vec::new();
    for r in &roh {
        if !r.anti.is_empty() {
            anti_map.push((r.key.clone(), r.anti.clone()));
            anti_map.push((r.anti.clone(), r.key.clone()));
        }
    }
    let anti_von = |k: &str| -> String {
        anti_map.iter().find(|(a, _)| a == k).map(|(_, b)| b.clone()).unwrap_or(k.to_string())
    };
    let mut basis_zerf: Vec<(String, String)> = Vec::new();
    for r in &roh {
        let f = &r.zeile;
        let klasse = match f[12].as_str() { "Q" => Klasse::Quark, "L" => Klasse::Lepton, "B" => Klasse::Boson, _ => Klasse::Hadron };
        let quarks = if f[13] == "-" { String::new() } else { f[13].clone() };
        let (mut q3, mut b3) = (0, 0);
        if f[5] == "*" {
            q3 = quarks.chars().map(quark_q3).sum();
            b3 = quarks.chars().map(|c| if c.is_ascii_lowercase() { 1 } else { -1 }).sum();
        } else {
            q3 = f[5].parse().unwrap();
            b3 = f[7].parse::<i32>().unwrap();
            if klasse == Klasse::Quark { b3 = 1; }
        }
        let lep: Vec<i32> = f[8].split(',').map(|x| x.parse().unwrap()).collect();
        let farbe = match f[9].as_str() { "T" => Farbe::Triplett, "O" => Farbe::Oktett, "H" => Farbe::Singlett, _ => Farbe::Keine };
        let tau = if f[11] == "inf" { f64::INFINITY } else { f[11].parse().unwrap() };
        let def = TeilchenDef {
            id: 0, key: r.key.clone(), symbol: f[2].clone(), name: f[3].clone(), anti: 0,
            masse: f[4].parse().unwrap(), ladung3: q3, spin2: f[6].parse().unwrap(), baryon3: b3,
            lepton: [lep[0], lep[1], lep[2]], farbe, generation: f[10].parse().unwrap_or(0), lebensdauer: tau,
            klasse, quarks, zerfaelle: vec![],
            herkunft: if klasse == Klasse::Quark { Herkunft::Modell("Stromquarkmasse (MS-bar), Quarks nie frei") } else { Herkunft::Gemessen },
        };
        liste.push(def);
        basis_zerf.push((r.key.clone(), f[14].clone()));
    }
    let nb = liste.len();
    // Antiteilchen anhaengen
    for i in 0..nb {
        let a = liste[i].clone();
        let r = &roh[i];
        if r.anti.is_empty() { continue; }
        let mut d = a.clone();
        d.key = r.anti.clone();
        d.symbol = anti_symbol(&a);
        d.name = format!("Anti-{}", a.name);
        d.ladung3 = -a.ladung3;
        d.baryon3 = -a.baryon3;
        d.lepton = [-a.lepton[0], -a.lepton[1], -a.lepton[2]];
        d.farbe = match a.farbe { Farbe::Triplett => Farbe::Antitriplett, Farbe::Antitriplett => Farbe::Triplett, o => o };
        d.quarks = a.quarks.chars().map(|c| if c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }).collect();
        liste.push(d);
    }
    for (i, t) in liste.iter_mut().enumerate() { t.id = i as u16; }
    // Anti-Verweise
    let keys: Vec<String> = liste.iter().map(|t| t.key.clone()).collect();
    for i in 0..liste.len() {
        let ak = anti_von(&liste[i].key);
        liste[i].anti = keys.iter().position(|k| *k == ak).unwrap() as u16;
    }
    // Zerfaelle
    let parse_zerf = |spec: &str, spiegeln: bool| -> Vec<TZerfall> {
        let mut v = Vec::new();
        if spec == "-" { return v; }
        for ch in spec.split(';') {
            let (pct, rest) = ch.split_once(':').unwrap();
            let (prod, kraft) = rest.split_once('@').unwrap();
            let ids: Vec<u16> = prod.split(',').map(|k| {
                let k2 = if spiegeln { anti_von(k) } else { k.to_string() };
                keys.iter().position(|x| *x == k2).unwrap_or_else(|| panic!("Zerfallsprodukt {} fehlt", k2)) as u16
            }).collect();
            v.push(TZerfall { anteil: pct.parse::<f64>().unwrap(), produkte: ids, kraft: kraft.chars().next().unwrap() });
        }
        let s: f64 = v.iter().map(|z| z.anteil).sum();
        for z in v.iter_mut() { z.anteil /= s; }
        v
    };
    for (i, (_, spec)) in basis_zerf.iter().enumerate() {
        liste[i].zerfaelle = parse_zerf(spec, false);
        if !roh[i].anti.is_empty() {
            let j = keys.iter().position(|k| *k == roh[i].anti).unwrap();
            liste[j].zerfaelle = parse_zerf(spec, true);
        }
    }
    liste
}

/// Hadron per Quarkinhalt (sortiert verglichen), leichtestes passendes
pub fn hadron_nach_inhalt(inhalt: &str) -> Option<&'static TeilchenDef> {
    let mut s: Vec<char> = inhalt.chars().collect();
    s.sort();
    katalog().iter().filter(|t| t.klasse == Klasse::Hadron && !t.quarks.is_empty()).filter(|t| {
        let mut q: Vec<char> = t.quarks.chars().collect();
        q.sort();
        q == s
    }).min_by(|a, b| a.masse.partial_cmp(&b.masse).unwrap())
}

/// Hadron farbneutral? (Dreiklang aus drei Quarks, drei Antiquarks oder Quark-Antiquark)
pub fn farbneutral(quarks: &str) -> bool {
    let q = quarks.chars().filter(|c| c.is_ascii_lowercase()).count() as i32;
    let a = quarks.chars().filter(|c| c.is_ascii_uppercase()).count() as i32;
    (q - a).rem_euclid(3) == 0 && !quarks.is_empty()
}

pub fn katalog_json() -> String {
    let teile: Vec<String> = katalog().iter().map(|t| {
        let zf: Vec<String> = t.zerfaelle.iter().map(|z| format!(
            "{{\"anteil\":{},\"produkte\":{},\"kraft\":\"{}\"}}", jnum(z.anteil),
            jarr(&z.produkte.iter().map(|p| jstr(&get(*p).symbol)).collect::<Vec<_>>()), z.kraft)).collect();
        format!("{{\"id\":{},\"key\":{},\"symbol\":{},\"name\":{},\"anti\":{},\"masse\":{},\"ladung\":{},\"spin\":{},\"baryonenzahl\":{},\"lepton\":[{},{},{}],\"farbe\":{},\"generation\":{},\"lebensdauer\":{},\"klasse\":{},\"quarks\":{},\"zerfaelle\":{},\"herkunft\":{}}}",
            t.id, jstr(&t.key), jstr(&t.symbol), jstr(&t.name), t.anti, jnum(t.masse), jnum(t.ladung3 as f64 / 3.0), jnum(t.spin2 as f64 / 2.0),
            jnum(t.baryon3 as f64 / 3.0), t.lepton[0], t.lepton[1], t.lepton[2],
            jstr(match t.farbe { Farbe::Keine => "keine", Farbe::Triplett => "triplett", Farbe::Antitriplett => "antitriplett", Farbe::Oktett => "oktett", Farbe::Singlett => "neutral" }),
            t.generation, jnum(t.lebensdauer),
            jstr(match t.klasse { Klasse::Quark => "quark", Klasse::Lepton => "lepton", Klasse::Boson => "boson", Klasse::Hadron => "hadron" }),
            jstr(&t.quarks), jarr(&zf), t.herkunft.json())
    }).collect();
    jarr(&teile)
}
