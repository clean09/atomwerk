//! Zerfaelle von Kernen: Arten, Kanaele aus der Tabelle, Q-Werte aus Massendifferenzen.
use crate::compound::{self, Weg};
use crate::elemente::ELEMENTE;
use crate::koerper::*;
use crate::nuklide::*;
use crate::spaltung;
use crate::typen::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ZArt {
    Alpha, BetaMinus, BetaPlus, Ec, P, N, ZweiP, ZweiN,
    ZweiBetaMinus, ZweiBetaPlus, ZweiEc, Spaltung,
    Cluster { z: i32, n: i32 },
    VerzN(u8), VerzA, VerzP, VerzBetaPlusA,
    Gamma,
}
impl ZArt {
    pub fn name(&self) -> String {
        match self {
            ZArt::Alpha => "alpha".into(), ZArt::BetaMinus => "beta-".into(), ZArt::BetaPlus => "beta+".into(),
            ZArt::Ec => "EC".into(), ZArt::P => "p".into(), ZArt::N => "n".into(), ZArt::ZweiP => "2p".into(),
            ZArt::ZweiN => "2n".into(), ZArt::ZweiBetaMinus => "2beta-".into(), ZArt::ZweiBetaPlus => "2beta+".into(),
            ZArt::ZweiEc => "2EC".into(), ZArt::Spaltung => "SF".into(),
            ZArt::Cluster { z, n } => format!("Cluster {}", kurzname(*z, *n)),
            ZArt::VerzN(k) => format!("beta-{}n", k), ZArt::VerzA => "beta-alpha".into(),
            ZArt::VerzP => "beta+p".into(), ZArt::VerzBetaPlusA => "beta+alpha".into(), ZArt::Gamma => "gamma".into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kin { Phase, Beta { zd: i32, minus: bool }, /// Penning-Ionisation: Elektron nimmt den Ueberschuss, Atom und Ion fliegen gemeinsam (Modell)
    Penning }

#[derive(Clone, Debug)]
pub struct ZKanal {
    pub art: ZArt,
    pub anteil: f64,
    /// freigesetzte Energie nach Massendifferenzen (Kernmassen), MeV
    pub q: f64,
    pub produkte: Vec<Produkt>,
    pub kin: Kin,
    pub austausch: Option<&'static str>,
    pub herkunft: Herkunft,
    /// Anregung des ersten Produkts darf in [min,max] liegen (verzoegerte Emission)
    pub anr: Option<(f64, f64)>,
    /// beteiligte Massen waren Modell (Weizsaecker)?
    pub luecke: bool,
}

fn cluster_aus_text(s: &str) -> Option<(i32, i32)> {
    let t: String = s.chars().filter(|c| c.is_alphanumeric()).collect();
    let ziffern: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    let sym: String = t.chars().skip_while(|c| c.is_ascii_digit()).collect();
    let a: i32 = ziffern.parse().ok()?;
    let zc = ELEMENTE.iter().position(|e| e.0.eq_ignore_ascii_case(&sym))? as i32;
    Some((zc, a - zc))
}

fn modi(s: &str) -> Vec<ZArt> {
    match s {
        "A" => vec![ZArt::Alpha], "B-" => vec![ZArt::BetaMinus], "B+" => vec![ZArt::BetaPlus], "EC" => vec![ZArt::Ec],
        "EC+B+" => vec![ZArt::Ec, ZArt::BetaPlus], "P" => vec![ZArt::P], "N" => vec![ZArt::N], "2P" => vec![ZArt::ZweiP],
        "2N" => vec![ZArt::ZweiN], "SF" | "ECSF" => vec![ZArt::Spaltung], "2B-" => vec![ZArt::ZweiBetaMinus],
        "2B+" => vec![ZArt::ZweiBetaPlus], "2EC" => vec![ZArt::ZweiEc],
        "B-N" => vec![ZArt::VerzN(1)], "B-2N" => vec![ZArt::VerzN(2)], "B-3N" => vec![ZArt::VerzN(3)], "B-4N" => vec![ZArt::VerzN(4)],
        "B-A" => vec![ZArt::VerzA], "ECP" | "B+P" => vec![ZArt::VerzP], "ECA" | "B+A" => vec![ZArt::VerzBetaPlusA],
        "SF+EC+B+" => vec![ZArt::Spaltung, ZArt::Ec, ZArt::BetaPlus],
        "IT" | "" => vec![],
        other => match cluster_aus_text(other) { Some((zc, nc)) => vec![ZArt::Cluster { z: zc, n: nc }], None => vec![] },
    }
}

/// Anteil beta+ am Zerfall mit Q_EC (Modell: Phasenraum von beta+ gegen Elektroneneinfang)
fn beta_plus_anteil(z: i32, qec: f64) -> f64 {
    if qec <= 2.0 * M_E { return 0.0; }
    let za = z as f64 * ALPHA;
    let ec = 8.0 * std::f64::consts::PI * za.powi(3) * qec * qec;
    let bp = (qec - 2.0 * M_E).powi(5) / 30.0;
    bp / (bp + ec)
}

fn masse_tochter(z: i32, n: i32) -> Option<(f64, bool)> {
    if z < 0 || n < 0 { return None; }
    Some(atommasse(z, n))
}

/// Baut den Kanal fuer eine Zerfallsart; None wenn nicht moeglich (z. B. EC ohne Elektron).
/// Q-Werte nach der ueblichen Konvention aus Atommassen (neutrale Atome), mit Leptonenmassen bilanziert.
pub fn kanal(art: ZArt, z: i32, n: i32, ne: i32) -> Option<ZKanal> {
    let (m, mg) = atommasse(z, n);
    let herk = |g: bool| if g { Herkunft::Gemessen } else { Herkunft::Modell("Weizsaecker-Massenformel") };
    let mut k = ZKanal { art, anteil: 1.0, q: 0.0, produkte: vec![], kin: Kin::Phase, austausch: None, herkunft: Herkunft::Gemessen, anr: None, luecke: false };
    let mut alle_gemessen = mg;
    let mut tochter = |dz: i32, dn: i32| -> Option<f64> {
        let (md, g) = masse_tochter(z + dz, n + dn)?;
        alle_gemessen &= g;
        Some(md)
    };
    let e = Produkt::teil("e-");
    let ep = Produkt::teil("e+");
    let nue = Produkt::teil("nu_e");
    let anue = Produkt::teil("nu_e~");
    match art {
        ZArt::Alpha => {
            let md = tochter(-2, -2)?; let (ma, _) = atommasse(2, 2);
            k.q = m - md - ma;
            k.produkte = vec![Produkt::kern_e(z - 2, n - 2, ne), Produkt::kern(2, 2)];
            k.austausch = Some("starke WW (Tunneleffekt)");
        }
        ZArt::BetaMinus => {
            let md = tochter(1, -1)?;
            k.q = m - md;
            k.produkte = vec![Produkt::kern_e(z + 1, n - 1, ne), e, anue];
            k.kin = Kin::Beta { zd: z + 1, minus: true };
            k.austausch = Some("W⁻");
        }
        ZArt::BetaPlus => {
            let md = tochter(-1, 1)?;
            k.q = m - md - 2.0 * M_E;
            k.produkte = vec![Produkt::kern_e(z - 1, n + 1, ne), ep, nue];
            k.kin = Kin::Beta { zd: z - 1, minus: false };
            k.austausch = Some("W⁺");
        }
        ZArt::Ec => {
            if ne < 1 { return None; }
            let md = tochter(-1, 1)?;
            k.q = m - md;
            k.produkte = vec![Produkt::kern_e(z - 1, n + 1, ne - 1), nue];
            k.austausch = Some("W⁺");
        }
        ZArt::P => { let md = tochter(-1, 0)?; k.q = m - md - atommasse(1, 0).0; k.produkte = vec![Produkt::kern_e(z - 1, n, ne), Produkt::kern(1, 0)]; k.austausch = Some("starke WW"); }
        ZArt::N => { let md = tochter(0, -1)?; k.q = m - md - M_N; k.produkte = vec![Produkt::kern_e(z, n - 1, ne), Produkt::kern(0, 1)]; k.austausch = Some("starke WW"); }
        ZArt::ZweiP => { let md = tochter(-2, 0)?; k.q = m - md - 2.0 * atommasse(1, 0).0; k.produkte = vec![Produkt::kern_e(z - 2, n, ne), Produkt::kern(1, 0), Produkt::kern(1, 0)]; k.austausch = Some("starke WW"); }
        ZArt::ZweiN => { let md = tochter(0, -2)?; k.q = m - md - 2.0 * M_N; k.produkte = vec![Produkt::kern_e(z, n - 2, ne), Produkt::kern(0, 1), Produkt::kern(0, 1)]; k.austausch = Some("starke WW"); }
        ZArt::ZweiBetaMinus => {
            let md = tochter(2, -2)?;
            k.q = m - md;
            k.produkte = vec![Produkt::kern_e(z + 2, n - 2, ne), e, e, anue, anue];
            k.austausch = Some("W⁻ (2x)");
        }
        ZArt::ZweiBetaPlus => {
            let md = tochter(-2, 2)?;
            k.q = m - md - 4.0 * M_E;
            k.produkte = vec![Produkt::kern_e(z - 2, n + 2, ne), ep, ep, nue, nue];
            k.austausch = Some("W⁺ (2x)");
        }
        ZArt::ZweiEc => {
            if ne < 2 { return None; }
            let md = tochter(-2, 2)?;
            k.q = m - md;
            k.produkte = vec![Produkt::kern_e(z - 2, n + 2, ne - 2), nue, nue];
            k.austausch = Some("W⁺ (2x)");
        }
        ZArt::Spaltung => {
            if z < 40 { return None; }
            let mut r = Zufall::neu(0x5EED ^ (z as u64 * 1000 + n as u64));
            let (p1, p2, _) = spaltung::produkte(z, n, 0.0, ne, &mut r)?;
            let (m1, m2) = match (p1.art, p2.art) { (Art::Kern { z: z1, n: n1 }, Art::Kern { z: z2, n: n2 }) => (atommasse(z1, n1), atommasse(z2, n2)), _ => return None };
            alle_gemessen &= m1.1 && m2.1;
            k.q = m - m1.0 - m2.0;
            k.produkte = vec![Produkt { anregung: 0.0, ..p1 }, Produkt { anregung: 0.0, ..p2 }];
            k.austausch = Some("starke WW (Spaltung)");
        }
        ZArt::Cluster { z: zc, n: nc } => {
            if zc >= z || nc >= n || zc < 1 { return None; }
            let md = tochter(-zc, -nc)?; let (mc, gc) = atommasse(zc, nc);
            alle_gemessen &= gc;
            k.q = m - md - mc;
            k.produkte = vec![Produkt::kern_e(z - zc, n - nc, ne), Produkt::kern(zc, nc)];
            k.austausch = Some("starke WW (Tunneleffekt)");
        }
        ZArt::VerzN(kn) => {
            let md = tochter(1, -1)?;
            if n - 1 - (kn as i32) < 0 { return None; }
            let s = { let (mm, g) = atommasse(z + 1, n - 1 - kn as i32); alle_gemessen &= g; mm + kn as f64 * M_N - md };
            let qb = m - md;
            k.q = qb - s;
            k.produkte = vec![Produkt::kern_e(z + 1, n - 1, ne).mit_anregung(s.max(0.0)), e, anue];
            k.kin = Kin::Beta { zd: z + 1, minus: true };
            k.anr = Some((s.max(0.0), qb.max(s)));
            k.austausch = Some("W⁻");
        }
        ZArt::VerzA => {
            let md = tochter(1, -1)?;
            if n < 3 || z < 1 { return None; }
            let s = { let (mm, g) = atommasse(z - 1, n - 3); alle_gemessen &= g; let (ma, _) = atommasse(2, 2); mm + ma - md };
            let qb = m - md;
            k.q = qb - s;
            k.produkte = vec![Produkt::kern_e(z + 1, n - 1, ne).mit_anregung(s.max(0.0)), e, anue];
            k.kin = Kin::Beta { zd: z + 1, minus: true };
            k.anr = Some((s.max(0.0), qb.max(s)));
            k.austausch = Some("W⁻");
        }
        ZArt::VerzP | ZArt::VerzBetaPlusA => {
            let md = tochter(-1, 1)?;
            if z < 3 { return None; }
            let emitt = if art == ZArt::VerzP { atommasse(z - 2, n + 1).0 + atommasse(1, 0).0 } else { if n < 1 { return None; } atommasse(z - 3, n - 1).0 + atommasse(2, 2).0 };
            let s = emitt - md;
            if ne >= 1 {
                k.q = m - md - s;
                k.produkte = vec![Produkt::kern_e(z - 1, n + 1, ne - 1).mit_anregung(s.max(0.0)), nue];
                k.anr = Some((s.max(0.0), (m - md).max(s)));
            } else {
                let qb = m - md - 2.0 * M_E;
                k.q = qb - s;
                k.produkte = vec![Produkt::kern_e(z - 1, n + 1, ne).mit_anregung(s.max(0.0)), ep, nue];
                k.kin = Kin::Beta { zd: z - 1, minus: false };
                k.anr = Some((s.max(0.0), qb.max(s)));
            }
            k.austausch = Some("W⁺");
        }
        ZArt::Gamma => return None,
    }
    if matches!(art, ZArt::Alpha | ZArt::P | ZArt::ZweiP | ZArt::Cluster { .. }) { verteile_elektronen(&mut k.produkte, ne); }
    k.luecke = !alle_gemessen;
    k.herkunft = if alle_gemessen { Herkunft::Gemessen } else { herk(false) };
    Some(k)
}

/// Halbwertszeit aus der Tabelle oder Modell (Datenluecke)
pub fn halbwertszeit_modell(z: i32, n: i32) -> (f64, Herkunft) {
    if let Some(h) = hl_tabelle(z, n) { return (h, Herkunft::Gemessen); }
    let ks = kanaele(z, n, z);
    if ks.is_empty() { return (f64::INFINITY, Herkunft::Modell("kein offener Zerfallskanal")); }
    let k = ks.iter().max_by(|a, b| a.anteil.partial_cmp(&b.anteil).unwrap()).unwrap();
    let q = k.q.max(0.01);
    let t = match k.art {
        ZArt::N | ZArt::P | ZArt::ZweiN | ZArt::ZweiP => (1e-21, "Kernzeitskala 1e-21 s"),
        ZArt::Alpha => {
            let zz = z as f64;
            (10f64.powf((1.66175 * zz - 8.5166) / q.sqrt() - 0.20228 * zz - 33.9069), "Viola-Seaborg (Alpha)")
        }
        ZArt::Spaltung | ZArt::Cluster { .. } => (1e12, "grobe Schaetzung"),
        _ => (1e5 / q.powi(5), "Sargent-Regel (grob)"),
    };
    (t.0, Herkunft::Modell(t.1))
}

/// Zerfallsart aus Massen ableiten, wenn die Tabelle nichts nennt
fn aus_massen(z: i32, n: i32, ne: i32) -> Vec<ZArt> {
    if n >= 1 && trennung_n(z, n) < 0.0 { return vec![ZArt::N]; }
    if z >= 1 && trennung_p(z, n) < 0.0 && !(z == 1 && n == 0) { return vec![ZArt::P]; }
    let mut v = vec![];
    for a in [ZArt::BetaMinus, ZArt::BetaPlus, ZArt::Alpha] {
        if let Some(k) = kanal(a, z, n, ne.max(1)) { if k.q > 0.0 { v.push(a); break; } }
    }
    v
}

/// Alle Zerfallskanaele eines Grundzustands. `ne` = Elektronen (fuer Elektroneneinfang).
/// Anteile nach Tabelle (Verzweigungsverhaeltnisse), sonst Modell.
pub fn kanaele(z: i32, n: i32, ne: i32) -> Vec<ZKanal> {
    if z == 0 && n == 0 { return vec![]; }
    let r = roh(z, n);
    if matches!(r, Some(r) if r.stabil) { return vec![]; }
    let mut arten: Vec<(ZArt, f64)> = Vec::new();
    let mut herkunft_modell = false;
    if let Some(r) = r {
        let eintraege = [(r.z1, r.p1), (r.z2, r.p2), (r.z3, r.p3)];
        let anzahl = eintraege.iter().filter(|e| !e.0.is_empty()).count();
        let summe_bekannt: f64 = eintraege.iter().filter(|e| !e.0.is_empty() && e.1.is_finite()).map(|e| e.1).sum();
        let unbekannt = eintraege.iter().filter(|e| !e.0.is_empty() && !e.1.is_finite()).count();
        for (idx, (s, p)) in eintraege.iter().enumerate() {
            if s.is_empty() { continue; }
            let anteil = if p.is_finite() { *p } else if anzahl == 1 || idx == 0 && unbekannt == anzahl { if anzahl == 1 { 100.0 } else { 100.0 / anzahl as f64 } } else { ((100.0 - summe_bekannt) / unbekannt.max(1) as f64).max(0.01) };
            let teil = modi(s);
            if teil.is_empty() { continue; }
            if teil.len() == 1 { arten.push((teil[0], anteil)); continue; }
            // EC+B+ (ggf. mit SF) aufteilen
            let (qec, ok) = { let k = kanal(ZArt::Ec, z, n, ne.max(1)); (k.map(|k| k.q).unwrap_or(0.0), true) };
            let _ = ok;
            if teil[0] == ZArt::Spaltung {
                arten.push((ZArt::Spaltung, anteil * 0.5));
                let b = beta_plus_anteil(z, qec);
                arten.push((ZArt::Ec, anteil * 0.5 * (1.0 - b)));
                arten.push((ZArt::BetaPlus, anteil * 0.5 * b));
            } else {
                let b = beta_plus_anteil(z, qec);
                arten.push((ZArt::Ec, anteil * (1.0 - b)));
                arten.push((ZArt::BetaPlus, anteil * b));
            }
        }
    }
    if arten.is_empty() && !matches!(r, Some(r) if r.stabil) {
        for a in aus_massen(z, n, ne) { arten.push((a, 100.0)); herkunft_modell = true; }
    }
    let summe: f64 = arten.iter().map(|a| a.1).sum();
    let mut out = Vec::new();
    for (a, w) in arten {
        // EC braucht ein Elektron: bei nacktem Kern geht der Anteil an beta+ (falls moeglich)
        let k = kanal(a, z, n, ne);
        if let Some(mut k) = k {
            k.anteil = w / summe;
            if herkunft_modell { k.herkunft = Herkunft::Modell("Zerfallsart aus Q-Werten (Tabelle ohne Eintrag)"); }
            out.push(k);
        }
    }
    out
}

pub fn hauptzerfall(z: i32, n: i32) -> String {
    let ks = kanaele(z, n, z);
    match ks.iter().filter(|k| !k.anteil.is_nan()).max_by(|a, b| a.anteil.total_cmp(&b.anteil)) {
        Some(k) => k.art.name(),
        None => if hl_tabelle(z, n).map(|h| h.is_infinite()).unwrap_or(false) { "stabil".into() } else { "unbekannt".into() },
    }
}

/// Moegliche Kanaele eines angeregten Kerns (Gamma, n, p, alpha, Spaltung) als Eintraege (art, Gewicht)
pub fn abregung_wege(z: i32, n: i32, estar: f64) -> Vec<(Weg, f64)> {
    compound::wege(z, n, estar).iter().map(|o| (o.weg, o.gewicht)).collect()
}
