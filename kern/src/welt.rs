//! Die Kammer (2D): Koerper, Kraefte, Kontakte, Zerfallsuhr, Ereignisse, Bilanz.
use crate::compound;
use crate::compound::durchlass_geladen;
use crate::atom;
use crate::erhaltung::{self, Bilanz};
use crate::kinematik;
use crate::koerper::*;
use crate::niveaus;
use crate::nuklide;
use crate::prozesse::fusion::kontakt_kerne;
use crate::regelwerk::*;
use crate::teilchen;
use crate::typen::*;
use crate::zerfall::{self, Kin};
use std::collections::BTreeSet;

const EPS2: f64 = 0.25; // Weichzeichnung (fm^2) der Coulomb-Kraft
/// Bindung (MeV), ab der ein freies Elektron als Huellenelektron gilt: tiefer als jede echte Atomhuelle
/// (K-Schale Z = 92: 0,116 MeV; Z = 118 rund 0,3 MeV)
const TIEF_GEBUNDEN_MEV: f64 = 0.5;
/// kleinster Teilschritt = dt / H_TEILER (fm/c)
const H_TEILER: f64 = 2000.0;
/// hoechstens so viele Teilschritte je Schritt
const MAX_TEILSCHRITTE: usize = 4000;

#[derive(Clone, Debug)]
pub struct Ereignis {
    pub nr: u64,
    pub zeit_bew: f64,
    pub zeit_zerfall: f64,
    pub art: String,
    pub prozess: &'static str,
    pub ein: Vec<(u32, String)>,
    pub aus: Vec<(u32, String)>,
    pub q: f64,
    pub x: f64,
    pub y: f64,
    pub austausch: Option<String>,
    pub herkunft: Herkunft,
    pub gleichung: String,
}
impl Ereignis {
    pub fn json(&self) -> String {
        let l = |v: &Vec<(u32, String)>| jarr(&v.iter().map(|(i, n)| format!("{{\"id\":{},\"name\":{}}}", i, jstr(n))).collect::<Vec<_>>());
        format!("{{\"nr\":{},\"zeit_bewegung_fm\":{},\"zeit_zerfall_s\":{},\"art\":{},\"prozess\":{},\"eingaenge\":{},\"ausgaenge\":{},\"q\":{},\"x\":{},\"y\":{},\"austausch\":{},\"herkunft\":{},\"gleichung\":{}}}",
            self.nr, jnum(self.zeit_bew), jnum(self.zeit_zerfall), jstr(&self.art), jstr(self.prozess), l(&self.ein), l(&self.aus), jnum(self.q), jnum(self.x), jnum(self.y),
            match &self.austausch { Some(a) => jstr(a), None => "null".into() }, self.herkunft.json(), jstr(&self.gleichung))
    }
}

/// Ein Photon, das die Kammer verlassen hat (Detektor)
#[derive(Clone, Debug)]
pub struct DetektorEintrag {
    pub e_mev: f64,
    pub x: f64,
    pub y: f64,
    /// Flugrichtung in rad
    pub richtung: f64,
    pub zeit_zerfall: f64,
}
impl DetektorEintrag {
    pub fn json(&self) -> String {
        let ev = self.e_mev * 1e6;
        let nm = if ev > 0.0 { atom::HC_EV_NM / ev } else { 0.0 };
        format!("{{\"e\":{},\"e_ev\":{},\"lambda_nm\":{},\"x\":{},\"y\":{},\"richtung\":{},\"zeit_zerfall_s\":{}}}",
            jnum(self.e_mev), jnum(ev), jnum(nm), jnum(self.x), jnum(self.y), jnum(self.richtung), jnum(self.zeit_zerfall))
    }
}
/// Groesse des Detektor-Puffers
pub const DETEKTOR_MAX: usize = 4096;

pub struct Welt {
    pub koerper: Vec<Koerper>,
    pub naechste_id: u32,
    pub zeit_bew: f64,
    pub zeit_zerfall: f64,
    pub dt: f64,
    pub zerfall_s_pro_schritt: f64,
    pub b_feld: f64,
    pub temperatur_kev: f64,
    pub thermisch: bool,
    pub breite: f64,
    pub hoehe: f64,
    pub kraefte: bool,
    pub w_sichtbar: bool,
    /// Geschlossene Kammer: alle massiven Koerper prallen an der Wand ab (Photonen und Neutrinos nicht)
    pub wand_fest: bool,
    /// Neutronenreflektor: nur freie Neutronen prallen an der Wand ab, alles andere verlaesst die Kammer
    pub reflektor: bool,
    pub verstaerkung: f64,
    /// Roehrenspannung in Volt zwischen Kathode (x = 0) und Anode (x = breite); positiv = Anode positiv.
    /// Darstellungstrick: die Kammer ist nur Hunderte fm breit, die Spannung wirkt als Energiegewinn e*U ueber die Breite.
    pub spannung: f64,
    /// Gasentladungsroehre: Elektroden aktiv (Elektronen an der Anode kehren an der Kathode zurueck, Ionen werden dort neutral)
    pub roehre: bool,
    /// Anzahl freier Elektronen im Stromkreis (mehr Elektronen werden an der Anode abgefuehrt)
    pub elektronen_soll: usize,
    /// Elektronen, die die Anode erreicht haben (Strom)
    pub strom_zaehler: u64,
    /// Ionen, die an der Kathode neutralisiert wurden
    pub neutralisiert: u64,
    pub rng: Zufall,
    pub start: u64,
    pub regelwerk: Regelwerk,
    pub ereignisse: Vec<Ereignis>,
    pub ereignis_zaehler: u64,
    /// Photonen, die die Kammer verlassen haben (seit dem letzten Abruf), hoechstens `DETEKTOR_MAX`
    pub detektor: Vec<DetektorEintrag>,
    /// Photonen, die wegen vollem Puffer nicht eingetragen wurden
    pub detektor_verloren: u64,
    pub verworfen: u64,
    pub entw: Bilanz,
    pub entw_anzahl: u64,
    pub soll: Bilanz,
    kontakte: BTreeSet<(u32, u32)>,
    /// gleichzeitig erzeugte Paare: kurze Sperre (Restzeit in fm/c), damit sie nicht sofort wieder reagieren
    frisch: std::collections::BTreeMap<(u32, u32), f64>,
    pub schritt_zaehler: u64,
    /// geborene Spaltneutronen je Generation (Index 0 = Startneutronen)
    pub geburten: Vec<u64>,
    /// Summe der Grundzustands-Ruhemassen (MeV) zum Referenzzeitpunkt plus alles, was seitdem von aussen hinzukam
    /// (Hinzufuegen, Elektroden). Grundlage fuer `kernenergie_frei`.
    pub ruhe_ref: f64,
    /// Grundzustands-Ruhemasse (MeV) aller Koerper, die die Kammer verlassen haben
    pub entw_ruhe: f64,
    /// Energie (MeV), die das Waermebad (Temperaturregler und thermische Wand) seit dem Referenzzeitpunkt zugefuehrt hat
    pub waermebad: f64,
    /// Ids der sichtbaren Photonen des thermischen Photonenbads (die Wand nimmt sie wieder auf)
    pub bad_photonen: BTreeSet<u32>,
    /// Photoabsorptionsrate (je fm/c) und Energieverteilung je Kernsorte bei `bad_kt` (Zwischenspeicher)
    bad_tabelle: std::collections::BTreeMap<(i32, i32), BadRate>,
    bad_kt: f64,
    /// Raten fuer gamma gamma <-> e+ e- im Photonenbad bei der aktuellen Temperatur (Zwischenspeicher)
    paar_rate: Option<PaarRate>,
    /// Zaehler der Bad-Paarprozesse seit dem letzten referenz_neu: (Breit-Wheeler aus dem Bad, Vernichtung ins Bad)
    pub bad_paare: (u64, u64),
}

/// Grundzustands-Ruhemasse eines Koerpers (ohne Kern- und Huellenanregung). Ein virtuelles W zaehlt mit der Masse
/// des Elektrons, in das es zerfaellt (das Neutrino ist masselos), denn seine Masse ist nur gebundene Bewegungsenergie.
pub fn ruhe_grund(k: &Koerper) -> f64 {
    if k.virt > 0.0 { return M_E; }
    masse_von_a(k.art, 0.0, k.elektronen, 0)
}

fn sorted(a: u32, b: u32) -> (u32, u32) { if a < b { (a, b) } else { (b, a) } }

impl Welt {
    pub fn neu(seed: u64) -> Welt {
        Welt {
            koerper: Vec::new(), naechste_id: 1, zeit_bew: 0.0, zeit_zerfall: 0.0, dt: 0.25, zerfall_s_pro_schritt: 0.0,
            b_feld: 0.0, temperatur_kev: 0.0, thermisch: false, breite: 1000.0, hoehe: 1000.0, kraefte: true, w_sichtbar: false, wand_fest: false, reflektor: false,
            verstaerkung: 1.0, spannung: 0.0, roehre: false, elektronen_soll: 0, strom_zaehler: 0, neutralisiert: 0, rng: Zufall::neu(seed), start: seed, regelwerk: Regelwerk::standard(), ereignisse: Vec::new(),
            ereignis_zaehler: 0, detektor: Vec::new(), detektor_verloren: 0, verworfen: 0, entw: Bilanz::leer(), entw_anzahl: 0, soll: Bilanz::leer(), kontakte: BTreeSet::new(), frisch: std::collections::BTreeMap::new(), schritt_zaehler: 0, geburten: vec![0],
            ruhe_ref: 0.0, entw_ruhe: 0.0, waermebad: 0.0,
            bad_photonen: BTreeSet::new(), bad_tabelle: std::collections::BTreeMap::new(), bad_kt: -1.0, paar_rate: None, bad_paare: (0, 0),
        }
    }
    pub fn leeren(&mut self) {
        self.koerper.clear(); self.ereignisse.clear(); self.detektor.clear(); self.detektor_verloren = 0; self.kontakte.clear(); self.frisch.clear();
        self.entw = Bilanz::leer(); self.soll = Bilanz::leer(); self.entw_anzahl = 0; self.ereignis_zaehler = 0; self.verworfen = 0;
        self.zeit_bew = 0.0; self.zeit_zerfall = 0.0; self.schritt_zaehler = 0; self.geburten = vec![0]; self.strom_zaehler = 0; self.neutralisiert = 0;
        self.elektronen_soll = 0; // sonst wuerde eine leere Roehre sofort wieder Elektronen einspeisen
        self.ruhe_ref = 0.0; self.entw_ruhe = 0.0; self.waermebad = 0.0;
        self.bad_photonen.clear();
    }
    pub fn setze_startwert(&mut self, s: u64) { self.start = s; self.rng = Zufall::neu(s); }
    fn ctx(&self) -> Kontext { Kontext { verstaerkung: self.verstaerkung, roehre: self.roehre } }
    pub fn pos(&self, id: u32) -> Option<usize> { self.koerper.iter().position(|k| k.id == id) }

    // ---------- Energie ----------
    fn u_paar(a: &Koerper, b: &Koerper) -> f64 {
        let (qa, qb) = (a.ladung3(), b.ladung3());
        if qa == 0 || qb == 0 { return 0.0; }
        let (dx, dy) = (a.x - b.x, a.y - b.y);
        E2 * (qa as f64 / 3.0) * (qb as f64 / 3.0) / (dx * dx + dy * dy + EPS2).sqrt()
    }
    /// Coulombenergie zweier Produkte an gegebenen Orten (MeV)
    fn u_paar_ort(a: &Produkt, pa: (f64, f64), b: &Produkt, pb: (f64, f64)) -> f64 {
        let (qa, qb) = (a.ladung3(), b.ladung3());
        if qa == 0 || qb == 0 { return 0.0; }
        let (dx, dy) = (pa.0 - pb.0, pa.1 - pb.1);
        E2 * (qa as f64 / 3.0) * (qb as f64 / 3.0) / (dx * dx + dy * dy + EPS2).sqrt()
    }
    /// Impulsaustausch s entlang der Flugrichtung des Leptons (Tochter bekommt -s): Die kinetische Energie beider
    /// aendert sich um genau `de`, der Gesamtimpuls bleibt. Ohne Loesung (Positron zu langsam fuer die Barriere): None.
    fn coulomb_tausch(r: V3, mr: f64, e: V3, me: f64, de: f64, rng: &mut Zufall) -> Option<(V3, V3)> {
        if de.abs() < 1e-12 { return Some((r, e)); }
        let pe = (e.x * e.x + e.y * e.y).sqrt();
        let (nx, ny) = if pe > 1e-12 { (e.x / pe, e.y / pe) } else { let w = rng.winkel(); (w.cos(), w.sin()) };
        let en = |m: f64, x: f64, y: f64| (m * m + x * x + y * y).sqrt();
        let e0 = e.e + r.e;
        let g = |s: f64| en(me, e.x + s * nx, e.y + s * ny) + en(mr, r.x - s * nx, r.y - s * ny) - e0 - de;
        // g ist fuer s >= -pe streng monoton steigend (das Lepton ist viel leichter als der Tochterkern)
        let (mut lo, mut hi) = if de > 0.0 { (0.0, de + 1.0) } else { (-pe, 0.0) };
        if de > 0.0 { while g(hi) < 0.0 { hi *= 2.0; if hi > 1e9 { return None; } } } else if g(lo) > 0.0 { return None; }
        for _ in 0..200 { let m = 0.5 * (lo + hi); if g(m) < 0.0 { lo = m; } else { hi = m; } }
        let s = 0.5 * (lo + hi);
        let (ex, ey, rx, ry) = (e.x + s * nx, e.y + s * ny, r.x - s * nx, r.y - s * ny);
        Some((V3 { e: en(mr, rx, ry), x: rx, y: ry }, V3 { e: en(me, ex, ey), x: ex, y: ey }))
    }
    /// Feldstaerke der Roehre in MeV je fm und Einheitsladung (aus Spannung und Kammerbreite)
    pub fn feldstaerke(&self) -> f64 { if self.breite > 0.0 { self.spannung * 1e-6 / self.breite } else { 0.0 } }
    /// Potentielle Energie eines Koerpers im homogenen Roehrenfeld: q * E * x (die Anode bei x = breite liegt hoeher)
    pub fn u_feld(&self, k: &Koerper) -> f64 { k.ladung() * self.feldstaerke() * k.x }
    /// Wechselwirkung mit allen anderen plus Feldenergie (fuer die Buchfuehrung beim Hinzufuegen, Entfernen, Erzeugen)
    fn u_voll(&self, k: &Koerper, ausser: &[u32]) -> f64 { self.u_mit_allen(k, ausser) + self.u_feld(k) }
    pub fn u_gesamt(&self) -> f64 {
        let mut u = 0.0;
        if self.kraefte {
            let ks: Vec<&Koerper> = self.koerper.iter().filter(|k| k.ladung3() != 0).collect();
            for i in 0..ks.len() { for j in (i + 1)..ks.len() { u += Self::u_paar(ks[i], ks[j]); } }
        }
        if self.spannung != 0.0 { u += self.koerper.iter().map(|k| self.u_feld(k)).sum::<f64>(); }
        u
    }
    /// Potentielle Energie eines Koerpers mit allen anderen (ausser `ausser`)
    fn u_mit_allen(&self, k: &Koerper, ausser: &[u32]) -> f64 {
        if !self.kraefte || k.ladung3() == 0 { return 0.0; }
        self.koerper.iter().filter(|o| o.id != k.id && !ausser.contains(&o.id)).map(|o| Self::u_paar(k, o)).sum()
    }
    pub fn energie_gesamt(&self) -> f64 {
        self.koerper.iter().map(|k| k.energie()).sum::<f64>() + self.u_gesamt() + self.entw.e
    }

    pub fn bilanz_ist(&self) -> Bilanz {
        let mut b = Bilanz::leer();
        for k in &self.koerper { let mut p = k.posten(); p.v.e = 0.0; p.v.x = 0.0; p.v.y = 0.0; b.addiere(&p); }
        b.ladung3 += self.entw.ladung3; b.baryon3 += self.entw.baryon3;
        for i in 0..3 { b.lepton[i] += self.entw.lepton[i]; }
        b.e = self.energie_gesamt();
        b
    }
    /// Referenz neu auf den aktuellen Zustand setzen (nach Laden einer Szene)
    pub fn referenz_neu(&mut self) {
        self.soll = self.bilanz_ist();
        self.ruhe_ref = self.ruhemasse_jetzt() + self.entw_ruhe;
        self.waermebad = 0.0;
        self.bad_paare = (0, 0);
    }
    /// Summe der Grundzustands-Ruhemassen aller Koerper in der Kammer (MeV)
    pub fn ruhemasse_jetzt(&self) -> f64 { self.koerper.iter().map(ruhe_grund).sum() }
    /// Seit dem Referenzzeitpunkt aus Ruhemasse frei gewordene Energie (Massendefekt, MeV): Grundzustandsmassen vorher
    /// (plus Hinzugefuegtes) minus Grundzustandsmassen jetzt (in der Kammer und entwichen). Negativ: Bewegungsenergie
    /// wurde in Masse verwandelt (z. B. Paarbildung, endotherme Reaktionen). Die Zufuhr aus dem Waermebad steckt
    /// nicht darin, sie steht in `waermebad`.
    pub fn kernenergie_frei(&self) -> f64 { self.ruhe_ref - self.ruhemasse_jetzt() - self.entw_ruhe }
    pub fn energie_abweichung(&self) -> f64 { self.bilanz_ist().e - self.soll.e }
    pub fn bilanz_json(&self) -> String {
        let (i, s) = (self.bilanz_ist(), &self.soll);
        let l: Vec<String> = (0..3).map(|k| format!("{{\"ist\":{},\"soll\":{}}}", i.lepton[k], s.lepton[k])).collect();
        let (px, py) = self.koerper.iter().fold((0.0, 0.0), |a, k| (a.0 + k.px, a.1 + k.py));
        format!("{{\"ladung\":{{\"ist\":{},\"soll\":{}}},\"baryonenzahl\":{{\"ist\":{},\"soll\":{}}},\"leptonenzahl\":{{\"e\":{},\"mu\":{},\"tau\":{}}},\"energie_mev\":{{\"ist\":{},\"soll\":{},\"abweichung\":{}}},\"impuls\":[{},{}],\"koerper\":{},\"entwichen\":{},\"ereignisse_gesamt\":{},\"verworfene_kanaele\":{},\"zeit_bewegung_s\":{},\"zeit_zerfall_s\":{},\"erhalten\":{},\"kernenergie_frei_mev\":{},\"waermebad_mev\":{},\"ruhemasse_mev\":{}}}",
            i.ladung3 as f64 / 3.0, s.ladung3 as f64 / 3.0, i.baryon3 as f64 / 3.0, s.baryon3 as f64 / 3.0, l[0], l[1], l[2],
            jnum(i.e), jnum(s.e), jnum(i.e - s.e), jnum(px), jnum(py), self.koerper.len(), self.entw_anzahl, self.ereignis_zaehler, self.verworfen,
            jnum(self.zeit_bew * FMC_S), jnum(self.zeit_zerfall), self.zahlen_erhalten(),
            jnum(self.kernenergie_frei()), jnum(self.waermebad), jnum(self.ruhemasse_jetzt()))
    }
    pub fn zahlen_erhalten(&self) -> bool {
        let (i, s) = (self.bilanz_ist(), &self.soll);
        i.ladung3 == s.ladung3 && i.baryon3 == s.baryon3 && i.lepton == s.lepton
    }

    // ---------- Koerper hinzufuegen ----------
    fn uhr_fuer(&mut self, k: &Koerper) -> f64 {
        match k.art {
            Art::Kern { z, n } => {
                if k.anregung > 0.0 { return self.rng.expo(compound::lebensdauer(z, n, k.anregung)); }
                if k.atom_n > 0 && niveaus::hat_niveaus(z, k.elektronen) {
                    let tau = niveaus::lebensdauer_s(z, k.elektronen, k.atom_n);
                    return if tau.is_finite() { self.rng.expo(tau) } else { f64::INFINITY };
                }
                let ks = zerfall::kanaele(z, n, k.elektronen);
                let frac: f64 = ks.iter().map(|c| c.anteil).sum();
                if frac <= 0.0 { return f64::INFINITY; }
                let (hl, _) = zerfall::halbwertszeit_modell(z, n);
                if hl.is_infinite() { return f64::INFINITY; }
                self.rng.expo(hl / std::f64::consts::LN_2 / frac)
            }
            Art::Teilchen(id) => {
                if k.virt > 0.0 { return 0.0; }
                let t = teilchen::get(id);
                if t.lebensdauer.is_infinite() || t.zerfaelle.is_empty() { f64::INFINITY } else { self.rng.expo(t.lebensdauer) }
            }
        }
    }
    fn neuer_koerper(&mut self, p: &Produkt, x: f64, y: f64, px: f64, py: f64) -> u32 {
        let id = self.naechste_id;
        self.naechste_id += 1;
        let mut k = Koerper { id, art: p.art, x, y, px, py, anregung: p.anregung, elektronen: p.elektronen, atom_n: p.atom_n, uhr: f64::INFINITY, virt: 0.0, gen: 0, m: masse_von_a(p.art, p.anregung, p.elektronen, p.atom_n), spalt: false };
        k.uhr = self.uhr_fuer(&k);
        self.koerper.push(k);
        id
    }
    /// Koerper hinzufuegen (Bilanz-Soll wird nachgefuehrt)
    pub fn fuege_hinzu(&mut self, art: Art, x: f64, y: f64, px: f64, py: f64, anregung: f64, elektronen: i32) -> u32 {
        let id = self.neuer_koerper(&Produkt { art, anregung, elektronen, atom_n: 0 }, x, y, px, py);
        let i = self.pos(id).unwrap();
        let k = self.koerper[i].clone();
        let mut p = k.posten();
        p.v.e = k.energie() + self.u_voll(&k, &[]);
        self.soll.addiere(&p);
        self.ruhe_ref += ruhe_grund(&k);
        self.soll.px = 0.0;
        self.soll.py = 0.0;
        if art == (Art::Kern { z: 0, n: 1 }) { self.geburten[0] += 1; }
        id
    }
    /// Mit kinetischer Energie (MeV) in Richtung `winkel` (rad) schiessen
    pub fn schiesse(&mut self, art: Art, x: f64, y: f64, winkel: f64, e_kin: f64, elektronen: i32) -> u32 {
        let m = masse_von(art, 0.0, elektronen);
        let p = if m == 0.0 { e_kin } else { ((m + e_kin).powi(2) - m * m).max(0.0).sqrt() };
        self.fuege_hinzu(art, x, y, p * winkel.cos(), p * winkel.sin(), 0.0, elektronen)
    }
    pub fn entferne(&mut self, id: u32) -> bool {
        if let Some(i) = self.pos(id) {
            let k = self.koerper[i].clone();
            let mut p = k.posten();
            p.v.e = k.energie() + self.u_voll(&k, &[]);
            self.soll.ladung3 -= p.ladung3 as i64;
            self.soll.baryon3 -= p.baryon3 as i64;
            for j in 0..3 { self.soll.lepton[j] -= p.lepton[j] as i64; }
            self.soll.e -= p.v.e;
            self.ruhe_ref -= ruhe_grund(&k);
            self.koerper.remove(i);
            self.kontakte.retain(|(a, b)| *a != id && *b != id);
            true
        } else { false }
    }
    /// Greifen und bewegen (Impuls bleibt, Potentialaenderung wird im Soll verbucht)
    pub fn bewege_zu(&mut self, id: u32, x: f64, y: f64) -> bool {
        if let Some(i) = self.pos(id) {
            let k = self.koerper[i].clone();
            let u0 = self.u_voll(&k, &[]);
            self.koerper[i].x = x;
            self.koerper[i].y = y;
            let k2 = self.koerper[i].clone();
            let u1 = self.u_voll(&k2, &[]);
            self.soll.e += u1 - u0;
            true
        } else { false }
    }
    pub fn setze_impuls(&mut self, id: u32, px: f64, py: f64) -> bool {
        if let Some(i) = self.pos(id) {
            let e0 = self.koerper[i].energie();
            self.koerper[i].px = px;
            self.koerper[i].py = py;
            self.soll.e += self.koerper[i].energie() - e0;
            true
        } else { false }
    }
    /// Atom in eine atomare Anregungsstufe setzen (Soll-Energie wird nachgefuehrt). Rueckgabe: false, wenn es kein
    /// Atom mit Niveaus ist oder die Stufe nicht passt.
    pub fn setze_atomstufe(&mut self, id: u32, stufe: i32) -> bool {
        let i = match self.pos(id) { Some(i) => i, None => return false };
        let (z, ne) = match self.koerper[i].art { Art::Kern { z, .. } => (z, self.koerper[i].elektronen), _ => return false };
        if !niveaus::hat_niveaus(z, ne) || self.koerper[i].anregung > 0.0 { return false; }
        let s = niveaus::normiere(z, ne, stufe);
        let e0 = self.koerper[i].energie();
        {
            let k = &mut self.koerper[i];
            k.atom_n = s;
            k.m = masse_von_a(k.art, k.anregung, k.elektronen, s);
        }
        let kc = self.koerper[i].clone();
        self.koerper[i].uhr = self.uhr_fuer(&kc);
        self.soll.e += self.koerper[i].energie() - e0;
        true
    }
    /// Thermischer Modus: Maxwell-Boltzmann-Impulse (2D) fuer alle massiven Koerper
    pub fn setze_temperatur(&mut self, kev: f64) {
        self.temperatur_kev = kev.max(0.0);
        self.thermisch = kev > 0.0;
        let kt = self.temperatur_kev / 1000.0; // MeV
        if kt > 0.0 {
            let e0: f64 = self.koerper.iter().map(|k| k.energie()).sum();
            for i in 0..self.koerper.len() {
                let m = self.koerper[i].masse();
                // virtuelle Teilchen (W im Betazerfall) leben kuerzer als 1e-24 s und werden nicht thermalisiert
                if m <= 0.0 || self.koerper[i].virt > 0.0 { continue; }
                let s = (m * kt).sqrt();
                let (a, b) = (self.rng.normal(), self.rng.normal());
                self.koerper[i].px = s * a;
                self.koerper[i].py = s * b;
            }
            // Die Energie kommt aus dem Waermebad: im Soll verbuchen (nicht die Referenz zuruecksetzen, sonst
            // verschwaende die Zufuhr aus der Buchfuehrung)
            let de = self.koerper.iter().map(|k| k.energie()).sum::<f64>() - e0;
            self.soll.e += de;
            self.waermebad += de;
        }
        self.bad_fuellen();
    }

    // ---------- Kontakte ----------
    /// Metastables neutrales Atom neben einem neutralen Atom: Kontakt im Wirkradius fuer die Penning-Ionisation (Darstellungstrick)
    fn ist_penning_paar(a: &Koerper, b: &Koerper) -> bool {
        let neutral = |k: &Koerper| match k.art { Art::Kern { z, .. } => z >= 1 && k.elektronen == z && k.anregung <= 0.0, _ => false };
        let meta = |k: &Koerper| match k.art { Art::Kern { z, .. } => niveaus::hat_niveaus(z, k.elektronen) && niveaus::ist_metastabil(z, k.elektronen, k.atom_n), _ => false };
        neutral(a) && neutral(b) && (meta(a) || meta(b))
    }
    fn kontakt_radius(a: &Koerper, b: &Koerper) -> f64 {
        match (a.art, b.art) {
            (Art::Kern { z: za, .. }, Art::Kern { z: zb, .. }) if Self::ist_penning_paar(a, b) => {
                // Resonanter Energieuebertrag (He* + Ne) moeglich: groesserer Kontaktradius (Darstellungstrick, siehe `niveaus::UEBERTRAG_RADIUS_FM`)
                // (nur wenn der Partner im Grundzustand ist, wie in `prozesse::licht::Stossuebertrag`)
                if (b.atom_n == 0 && !niveaus::uebertrag_ziele(za, a.elektronen, a.atom_n, zb, b.elektronen).is_empty()) || (a.atom_n == 0 && !niveaus::uebertrag_ziele(zb, b.elektronen, b.atom_n, za, a.elektronen).is_empty()) { niveaus::UEBERTRAG_RADIUS_FM } else { niveaus::WIRKRADIUS_FM }
            }
            (Art::Kern { z: z1, n: n1 }, Art::Kern { z: z2, n: n2 }) => kontakt_kerne(z1 + n1, z2 + n2),
            _ => {
                let (ph, o) = if a.art.ist_photon() { (true, b) } else if b.art.ist_photon() { (true, a) } else { (false, a) };
                if ph {
                    return match o.art {
                        Art::Kern { z, n } => if o.elektronen > 0 { if niveaus::hat_niveaus(z, o.elektronen) { niveaus::WIRKRADIUS_FM } else { 6.0 } } else { nuklide::ww_radius(z + n) + 1.0 },
                        Art::Teilchen(_) => if o.art == Art::aus_key("e-") || o.art == Art::aus_key("e+") { 3.0 } else { 0.0 },
                    };
                }
                let (e1, e2) = (Art::aus_key("e-"), Art::aus_key("e+"));
                if (a.art == e1 && b.art == e2) || (a.art == e2 && b.art == e1) { return 5.0; }
                let (pb, nb) = (Art::aus_key("p~"), Art::aus_key("n~"));
                let anti = |x: &Koerper| x.art == pb || x.art == nb;
                if (anti(a) && b.art.ist_kern()) || (anti(b) && a.art.ist_kern()) { return 3.0; }
                // Ion + Elektron: Rekombination moeglich
                let (k, el) = if a.art.ist_kern() { (a, b) } else { (b, a) };
                if el.art == e1 { if let Art::Kern { z, n } = k.art { if z >= 1 && (k.elektronen < z || niveaus::hat_niveaus(z, k.elektronen)) { let _ = n; return niveaus::WIRKRADIUS_FM; } } }
                0.0
            }
        }
    }

    pub fn ecm_paar(&self, a: &Koerper, b: &Koerper) -> f64 {
        let t = a.v3().plus(&b.v3());
        let tcm = t.masse() - a.masse() - b.masse();
        tcm + if self.kraefte { Self::u_paar(a, b) } else { 0.0 }
    }

    fn paar_versuch(&mut self, ida: u32, idb: u32, tunnel: Option<f64>) {
        let (ia, ib) = match (self.pos(ida), self.pos(idb)) { (Some(a), Some(b)) => (a, b), _ => return };
        let (a, b) = (self.koerper[ia].clone(), self.koerper[ib].clone());
        let rc = Self::kontakt_radius(&a, &b);
        if rc <= 0.0 { return; }
        let ecm = self.ecm_paar(&a, &b);
        let ctx = self.ctx();
        let mut rng = self.rng.clone();
        let kand: Vec<Kandidat> = self.regelwerk.paar(&a, &b, ecm, &ctx, &mut rng);
        self.rng = rng;
        let reakt: Vec<&Kandidat> = kand.iter().filter(|k| !k.elastisch && k.gewicht > 0.0).collect();
        let summe: f64 = reakt.iter().map(|k| k.gewicht).sum();
        let sgeo = std::f64::consts::PI * rc * rc;
        let mut p = (summe / sgeo).min(1.0);
        if tunnel.is_some() {
            // Durchtunneln der Coulomb-Barriere von der Umkehrstelle bis zum Kontakt
            let (z1, z2) = (a.ladung3() / 3, b.ladung3() / 3);
            let (ma, mb) = (a.masse(), b.masse());
            let mu = ma * mb / (ma + mb);
            p *= durchlass_geladen(z1, z2, mu, rc, ecm.max(1e-9));
        }
        p = (p * self.verstaerkung).min(1.0);
        if p > 0.0 && self.rng.gleich() < p {
            let mut gew: Vec<f64> = reakt.iter().map(|k| k.gewicht).collect();
            for _ in 0..reakt.len() {
                if gew.iter().sum::<f64>() <= 0.0 { break; }
                let i = self.rng.wahl(&gew);
                let c = reakt[i].clone();
                if c.prozess == "absorption" {
                    if self.absorbiere(ida, idb, &c) { return; }
                } else if self.wende_an(&[ida, idb], &c).is_some() { return; }
                if c.prozess == "rekombination" && self.einfang_gebunden(ida, idb) { return; }
                gew[i] = 0.0;
            }
        }
        // keine Reaktion: bei Kontakt zweier geladener Kerne elastisch streuen
        if tunnel.is_none() && a.art.ist_kern() && b.art.ist_kern() && a.ladung3() != 0 && b.ladung3() != 0 {
            self.streue(ida, idb);
        }
    }

    /// Absorption eines Photons durch ein Atom (Darstellungstrick Linienbreite): Das Atom nimmt Impuls und Energie des
    /// Photons auf und geht in die Zielstufe ueber. Es behaelt Id und Ort. Die Photonenenergie darf um bis zu
    /// `LINIENBREITE_EV` von der Resonanz abweichen; diese winzige Differenz (< 1e-7 MeV) wird wie beim Einfang
    /// im Soll verbucht, Impuls, Ladung und Leptonenzahl bleiben exakt.
    fn absorbiere(&mut self, ida: u32, idb: u32, kand: &Kandidat) -> bool {
        let (ia, ib) = match (self.pos(ida), self.pos(idb)) { (Some(a), Some(b)) => (a, b), _ => return false };
        let (ip, ik) = if self.koerper[ia].art.ist_photon() { (ia, ib) } else { (ib, ia) };
        if !self.koerper[ip].art.ist_photon() || kand.produkte.len() != 1 { return false; }
        let (ph, vorher) = (self.koerper[ip].clone(), self.koerper[ik].clone());
        let ziel = kand.produkte[0].atom_n;
        let (z, n) = match vorher.art { Art::Kern { z, n } => (z, n), _ => return false };
        if niveaus::normiere(z, vorher.elektronen, ziel) != ziel || ziel == vorher.atom_n { return false; }
        let e0 = self.energie_gesamt();
        {
            let k = &mut self.koerper[ik];
            k.atom_n = ziel;
            k.m = masse_von_a(k.art, k.anregung, k.elektronen, ziel);
            k.px += ph.px;
            k.py += ph.py;
        }
        let kid = vorher.id;
        self.entferne_still(&[ph.id]);
        let ik = match self.pos(kid) { Some(i) => i, None => return false };
        let kc = self.koerper[ik].clone();
        self.koerper[ik].uhr = self.uhr_fuer(&kc);
        self.soll.e += self.energie_gesamt() - e0;
        let nach = self.koerper[ik].clone();
        let de = niveaus::uebergang_ev(z, n, vorher.elektronen, vorher.atom_n, ziel);
        self.logge(Ereignis { nr: 0, zeit_bew: 0.0, zeit_zerfall: 0.0, art: "Absorption".into(), prozess: "absorption", ein: vec![(vorher.id, vorher.name()), (ph.id, ph.name())],
            aus: vec![(nach.id, nach.name())], q: 0.0, x: nach.x, y: nach.y, austausch: Some("Photon".into()), herkunft: kand.herkunft,
            gleichung: format!("{} + {} → {} (ΔE = {} eV)", vorher.name(), ph.name(), nach.name(), dez(de, 3)) });
        true
    }

    /// Photon hat die Kammer verlassen: Austrittsort ist der Schnittpunkt der rueckwaerts verlaengerten Flugbahn mit dem Kammerrand
    fn detektor_buchen(&mut self, k: &Koerper) {
        if self.detektor.len() >= DETEKTOR_MAX { self.detektor_verloren += 1; return; }
        let e = k.energie();
        if !(e > 0.0) { return; }
        let (dx, dy) = (k.px / e, k.py / e);
        // Rueckwaerts: P(s) = (x - s dx, y - s dy), s >= 0; erster Punkt innerhalb [0,w]x[0,h]
        let (mut lo, mut hi) = (0.0f64, f64::INFINITY);
        let mut treffer = true;
        for &(p, d, l) in &[(k.x, dx, self.breite), (k.y, dy, self.hoehe)] {
            if d.abs() < 1e-12 { if p < 0.0 || p > l { treffer = false; } continue; }
            let (s1, s2) = (( p - l) / d, p / d);
            let (a, b) = if s1 < s2 { (s1, s2) } else { (s2, s1) };
            lo = lo.max(a);
            hi = hi.min(b);
        }
        let (x, y) = if treffer && lo <= hi { (k.x - lo * dx, k.y - lo * dy) } else { (k.x.clamp(0.0, self.breite), k.y.clamp(0.0, self.hoehe)) };
        self.detektor.push(DetektorEintrag { e_mev: e, x, y, richtung: dy.atan2(dx), zeit_zerfall: self.zeit_zerfall });
    }

    /// Einfang eines Elektrons, das klassisch schon tiefer als der Grundzustand gebunden ist.
    /// Die Kammer (einige hundert fm) ist viel kleiner als ein Atom (rund 50 000 fm): Ein langsames Elektron
    /// in der Kammer sitzt in Wahrheit laengst in der Huelle. Es wird zum Huellenelektron; die Differenz zur
    /// Punktladungs-Rechnung wird im Soll verbucht (Darstellungstrick, kein Photon).
    fn einfang_gebunden(&mut self, ida: u32, idb: u32) -> bool {
        let (ia, ib) = match (self.pos(ida), self.pos(idb)) { (Some(a), Some(b)) => (a, b), _ => return false };
        let (ik, ie) = if self.koerper[ia].art.ist_kern() { (ia, ib) } else { (ib, ia) };
        let (z, n) = match self.koerper[ik].art { Art::Kern { z, n } => (z, n), _ => return false };
        if self.koerper[ie].art != Art::aus_key("e-") || self.koerper[ik].elektronen >= z { return false; }
        let e0 = self.energie_gesamt();
        let (el, vorher) = (self.koerper[ie].clone(), self.koerper[ik].clone());
        {
            let k = &mut self.koerper[ik];
            k.elektronen += 1;
            k.atom_n = 0;
            k.m = masse_von(k.art, k.anregung, k.elektronen);
            k.px += el.px;
            k.py += el.py;
        }
        let kid = vorher.id;
        self.entferne_still(&[el.id]);
        self.soll.e += self.energie_gesamt() - e0;
        let nach = match self.pos(kid) { Some(i) => self.koerper[i].clone(), None => return true };
        let name = format!("{} (Atom, {} e⁻)", nuklide::kurzname(z, n), nach.elektronen);
        self.logge(Ereignis { nr: 0, zeit_bew: 0.0, zeit_zerfall: 0.0, art: "Rekombination".into(), prozess: "rekombination", ein: vec![(vorher.id, vorher.name()), (el.id, el.name())],
            aus: vec![(nach.id, nach.name())], q: 0.0, x: nach.x, y: nach.y, austausch: Some("Photon".into()), herkunft: Herkunft::Modell("Kammer kleiner als ein Atom: Elektron gilt als eingefangen"),
            gleichung: format!("{} + e⁻ → {}", vorher.name(), name) });
        true
    }

    /// Freie Elektronen, die klassisch tiefer an ein Ion gebunden sind als jede echte Atomhuelle (Paarenergie unter
    /// `-TIEF_GEBUNDEN_MEV`), werden zum Huellenelektron (`einfang_gebunden`, Darstellungstrick). Solche Bahnen von
    /// Bruchteilen eines fm gibt es in der Natur nicht (kleinster Bahnradius ~ a0/Z > 500 fm); in der Punktladungs-
    /// Rechnung entstehen sie durch Dreikoerperstoesse und wuerden winzige Zeitschritte erzwingen.
    fn tief_gebundene_einfangen(&mut self) {
        if !self.kraefte { return; }
        let e_minus = Art::aus_key("e-");
        let mut paare: Vec<(u32, u32)> = Vec::new();
        let mut belegt: BTreeSet<u32> = BTreeSet::new();
        for el in self.koerper.iter().filter(|k| k.art == e_minus) {
            let mut best: Option<(f64, u32)> = None;
            for k in self.koerper.iter() {
                let z = match k.art { Art::Kern { z, .. } => z, _ => continue };
                if k.elektronen >= z || belegt.contains(&k.id) { continue; }
                if (k.x - el.x).powi(2) + (k.y - el.y).powi(2) > 400.0 { continue; }
                let e = self.ecm_paar(el, k);
                if e < -TIEF_GEBUNDEN_MEV && best.map(|b| e < b.0).unwrap_or(true) { best = Some((e, k.id)); }
            }
            if let Some((_, kid)) = best { belegt.insert(kid); paare.push((kid, el.id)); }
        }
        for (kid, eid) in paare { self.einfang_gebunden(kid, eid); }
    }

    /// isotrope elastische Streuung im Schwerpunktsystem (Ort bleibt, Energie bleibt)
    fn streue(&mut self, ida: u32, idb: u32) {
        let (ia, ib) = match (self.pos(ida), self.pos(idb)) { (Some(a), Some(b)) => (a, b), _ => return };
        let (a, b) = (self.koerper[ia].v3(), self.koerper[ib].v3());
        let t = a.plus(&b);
        let (bx, by) = (t.x / t.e, t.y / t.e);
        let (sa, sb) = (a.boost(-bx, -by), b.boost(-bx, -by));
        let p = (sa.x * sa.x + sa.y * sa.y).sqrt();
        let ph = self.rng.winkel();
        let na = V3 { e: sa.e, x: p * ph.cos(), y: p * ph.sin() };
        let nb = V3 { e: sb.e, x: -na.x, y: -na.y };
        let (na, nb) = (na.boost(bx, by), nb.boost(bx, by));
        self.koerper[ia].px = na.x;
        self.koerper[ia].py = na.y;
        self.koerper[ib].px = nb.x;
        self.koerper[ib].py = nb.y;
        let (qa, qb) = (self.koerper[ia].clone(), self.koerper[ib].clone());
        self.logge(Ereignis { nr: 0, zeit_bew: 0.0, zeit_zerfall: 0.0, art: "Streuung".into(), prozess: "elastisch", ein: vec![(qa.id, qa.name()), (qb.id, qb.name())],
            aus: vec![(qa.id, qa.name()), (qb.id, qb.name())], q: 0.0, x: qa.x, y: qa.y, austausch: Some("Coulomb/starke WW".into()), herkunft: Herkunft::Modell("isotrope Streuung"),
            gleichung: format!("{} + {} → {} + {} (elastisch)", qa.name(), qb.name(), qa.name(), qb.name()) });
    }

    fn logge(&mut self, mut e: Ereignis) {
        self.ereignis_zaehler += 1;
        e.nr = self.ereignis_zaehler;
        e.zeit_bew = self.zeit_bew;
        e.zeit_zerfall = self.zeit_zerfall;
        if self.ereignisse.len() < 4000 { self.ereignisse.push(e); }
    }

    // ---------- Anwenden eines Kandidaten ----------
    /// Fuehrt einen Prozess aus. Rueckgabe: ids der neuen Koerper oder None (Kanal verworfen).
    pub fn wende_an(&mut self, ein_ids: &[u32], kand: &Kandidat) -> Option<Vec<u32>> {
        let idx: Vec<usize> = ein_ids.iter().filter_map(|i| self.pos(*i)).collect();
        if idx.len() != ein_ids.len() { return None; }
        let ein: Vec<Koerper> = idx.iter().map(|&i| self.koerper[i].clone()).collect();
        let mut p_in = V3::default();
        for k in &ein { p_in = p_in.plus(&k.v3()); }
        let mut u_vor = 0.0;
        for (i, k) in ein.iter().enumerate() {
            u_vor += self.u_voll(k, ein_ids);
            if self.kraefte { for l in (i + 1)..ein.len() { u_vor += Self::u_paar(k, &ein[l]); } }
        }
        let mut produkte = kand.produkte.clone();
        let (mut cx, mut cy, mut es) = (0.0, 0.0, 0.0);
        for k in &ein { cx += k.energie() * k.x; cy += k.energie() * k.y; es += k.energie(); }
        let (cx, cy) = (cx / es, cy / es);
        let n = produkte.len();
        let e_ein = p_in.e + u_vor;
        let mut positionen = vec![(cx, cy); n];
        let w_gesamt;
        let mut vier: Vec<V3>;
        let u_nach = |welt: &Welt, prod: &[Produkt], pos: &[(f64, f64)]| -> f64 {
            let mut u = 0.0;
            let ef = welt.feldstaerke();
            for (i, p) in prod.iter().enumerate() {
                let qi = p.ladung3() as f64 / 3.0;
                if qi == 0.0 { continue; }
                u += qi * ef * pos[i].0; // Feldenergie
                if !welt.kraefte { continue; }
                for o in welt.koerper.iter().filter(|o| !ein_ids.contains(&o.id) && o.ladung3() != 0) {
                    let (dx, dy) = (pos[i].0 - o.x, pos[i].1 - o.y);
                    u += E2 * qi * (o.ladung3() as f64 / 3.0) / (dx * dx + dy * dy + EPS2).sqrt();
                }
                for j in (i + 1)..prod.len() {
                    let qj = prod[j].ladung3() as f64 / 3.0;
                    if qj == 0.0 { continue; }
                    let (dx, dy) = (pos[i].0 - pos[j].0, pos[i].1 - pos[j].1);
                    u += E2 * qi * qj / (dx * dx + dy * dy + EPS2).sqrt();
                }
            }
            u
        };
        if n == 1 {
            let u_n = u_nach(self, &produkte, &positionen);
            let e_tot = e_ein - u_n;
            let m2 = e_tot * e_tot - p_in.x * p_in.x - p_in.y * p_in.y;
            let minv = m2.max(0.0).sqrt();
            let grund = Produkt { anregung: 0.0, ..produkte[0] }.masse();
            if minv < grund - 1e-9 { return None; }
            produkte[0].anregung = (minv - grund).max(0.0);
            w_gesamt = e_tot;
            vier = vec![V3 { e: e_tot, x: p_in.x, y: p_in.y }];
        } else {
            let msum: f64 = produkte.iter().map(|p| p.masse()).sum();
            // Virtuelles Teilchen (W im Betazerfall): Die Produkte entstehen genau am Ort des W. Ein virtuelles W lebt
            // kuerzer als 1e-24 s und fliegt keine messbare Strecke; das geladene Lepton hat dort dieselbe
            // Coulombenergie wie das W (gleiche Ladung), die Energie bleibt also ohne Korrektur exakt erhalten.
            let virt_ein = ein.len() == 1 && ein[0].virt > 0.0;
            // Vorabpruefung: Coulomb- und Feldenergie der Produkte am Schwerpunkt gegen die uebrigen Koerper (ohne die
            // Paarenergie der Produkte untereinander, die von der Trennung abhaengt). Sie steht genauso in e_ein (u_vor).
            let u_ext0 = {
                let ef = self.feldstaerke();
                let mut u = 0.0;
                for p in produkte.iter() {
                    let qi = p.ladung3() as f64 / 3.0;
                    if qi == 0.0 { continue; }
                    u += qi * ef * cx;
                    if !self.kraefte { continue; }
                    for o in self.koerper.iter().filter(|o| !ein_ids.contains(&o.id) && o.ladung3() != 0) {
                        let (dx, dy) = (cx - o.x, cy - o.y);
                        u += E2 * qi * (o.ladung3() as f64 / 3.0) / (dx * dx + dy * dy + EPS2).sqrt();
                    }
                }
                u
            };
            if e_ein - u_ext0 - msum < -1e-9 { return None; }
            let mut sep = if virt_ein { 0.0 } else { 1.5 };
            let ph0 = self.rng.winkel();
            let mut u_a = 0.0;
            if virt_ein { u_a = u_nach(self, &produkte, &positionen); }
            for _ in 0..(if virt_ein { 0 } else { 60 }) {
                for i in 0..n {
                    let ph = ph0 + 2.0 * std::f64::consts::PI * i as f64 / n as f64;
                    positionen[i] = (cx + 0.5 * sep * ph.cos(), cy + 0.5 * sep * ph.sin());
                }
                u_a = u_nach(self, &produkte, &positionen);
                if u_a <= 0.0 && e_ein - u_a - msum >= 0.0 { break; }
                if e_ein - u_a - msum >= 0.0 && u_a <= 0.9 * (e_ein - msum) + 1e-12 { break; }
                sep *= 1.3;
                if sep > 3000.0 { break; }
            }
            if e_ein - u_a - msum < -1e-12 { return None; }
            w_gesamt = e_ein - u_a;
            let total = V3 { e: w_gesamt, x: p_in.x, y: p_in.y };
            let masses: Vec<f64> = produkte.iter().map(|p| p.masse()).collect();
            let mut rng = self.rng.clone();
            let res = match kand.kin {
                Kin::Beta { zd, minus } if n == 3 => {
                    // Coulombenergie zwischen Tochterkern und Lepton am Geburtsort: Sie gehoert allein dem geladenen
                    // Lepton (das Neutrino spuert sie nicht). Deshalb das Spektrum (mit Fermi-Funktion) mit der
                    // asymptotischen Energie wuerfeln und die Paarenergie danach zwischen Lepton und Tochter
                    // verbuchen. Frueher ging sie in die invariante Masse ein und wurde mit dem Neutrino geteilt:
                    // Das Elektron blieb dann oft im Potentialtopf des nackten Kerns gefangen.
                    let u_paar = if self.kraefte { Self::u_paar_ort(&produkte[0], positionen[0], &produkte[1], positionen[1]) } else { 0.0 };
                    let asym = V3 { e: total.e + u_paar, x: total.x, y: total.y };
                    let minv = asym.m2().max(0.0).sqrt();
                    kinematik::beta_ruhesystem(minv, masses[0], masses[1], zd, minus, &mut rng).and_then(|(r, e, nu)| {
                        let (bx, by) = (asym.x / asym.e, asym.y / asym.e);
                        let (r, e) = (r.boost(bx, by), e.boost(bx, by));
                        let (r, e) = Self::coulomb_tausch(r, masses[0], e, masses[1], -u_paar, &mut rng)?;
                        Some(vec![r, e, nu.boost(bx, by)])
                    })
                }
                Kin::Penning if n == 3 => kinematik::penning(&masses, total, &mut rng),
                _ => kinematik::zerlege(&masses, total, &mut rng),
            };
            self.rng = rng;
            vier = match res { Some(v) => v, None => return None };
        }
        // sichtbares W-Boson im Betazerfall
        let mut produkte = produkte;
        let mut w_virt: Option<(usize, f64)> = None;
        if self.w_sichtbar && matches!(kand.kin, Kin::Beta { .. }) && produkte.len() == 3 {
            let w4 = vier[1].plus(&vier[2]);
            let minus = produkte[1].art == Art::aus_key("e-");
            produkte = vec![produkte[0], Produkt::teil(if minus { "W-" } else { "W+" })];
            vier = vec![vier[0], w4];
            w_virt = Some((1, w4.masse()));
        }
        // Pruefung durch die zentrale Erhaltung
        let mut aus_posten = Vec::new();
        for (i, p) in produkte.iter().enumerate() {
            let mut po = p.posten(vier[i]);
            if w_virt.is_some() && i == 1 { po.lepton = [0; 3]; }
            aus_posten.push(po);
        }
        let ein_posten: Vec<Posten> = ein.iter().map(|k| k.posten()).collect();
        for (i, p) in produkte.iter().enumerate() {
            if w_virt.map(|w| w.0 == i).unwrap_or(false) { continue; }
            let m2 = vier[i].m2();
            if (m2 - p.masse().powi(2)).abs() > 1e-6 * (1.0 + vier[i].e.abs()) * (1.0 + p.masse()) { self.verworfen += 1; return None; }
        }
        let u_a_end = e_ein - w_gesamt;
        let extra = u_vor - u_a_end;
        if erhaltung::pruefe(&ein_posten, &aus_posten, extra).is_err() { self.verworfen += 1; return None; }
        // anwenden
        let q = kand.q;
        let namen_ein: Vec<(u32, String)> = ein.iter().map(|k| (k.id, k.name())).collect();
        let g_in = ein.iter().map(|k| k.gen).max().unwrap_or(0);
        let sp_in = ein.iter().any(|k| k.spalt);
        let ist_spalt = kand.art == "Spaltung";
        self.entferne_still(ein_ids);
        let mut neue = Vec::new();
        let mut namen_aus = Vec::new();
        for (i, p) in produkte.iter().enumerate() {
            let id = self.neuer_koerper(p, positionen[i].0, positionen[i].1, vier[i].x, vier[i].y);
            if let Some((wi, vm)) = w_virt {
                if wi == i { let j = self.pos(id).unwrap(); self.koerper[j].virt = vm; self.koerper[j].uhr = 0.0; }
            }
            {
                let j = self.pos(id).unwrap();
                let ist_n = p.art == (Art::Kern { z: 0, n: 1 });
                self.koerper[j].spalt = if ist_n { false } else { sp_in || ist_spalt };
                self.koerper[j].gen = if ist_n && sp_in { g_in + 1 } else { g_in };
                if ist_n && sp_in {
                    let g = (g_in + 1) as usize;
                    if self.geburten.len() <= g { self.geburten.resize(g + 1, 0); }
                    self.geburten[g] += 1;
                }
            }
            let nm = { let j = self.pos(id).unwrap(); self.koerper[j].name() };
            namen_aus.push((id, nm));
            neue.push(id);
        }
        for a in 0..neue.len() { for b in (a + 1)..neue.len() { self.frisch.insert(sorted(neue[a], neue[b]), 6.0); } }
        // Neu entstandene Koerper, die schon bei der Geburt einen anderen ueberlappen, haben sich ihm nicht genaehert:
        // kein Stoss. Die Sperre haelt, bis sie sich getrennt haben (siehe `schritt`).
        for &nid in &neue {
            if let Some(i) = self.pos(nid) {
                let k = self.koerper[i].clone();
                let mut zu: Vec<(u32, u32)> = Vec::new();
                for o in self.koerper.iter() {
                    if o.id == nid { continue; }
                    let rc = Self::kontakt_radius(&k, o);
                    // Atome ruhen in der Roehre: ein Metastabiles, das neben einem Atom entsteht, soll dessen Penning-Stoss erleben (keine Sperre)
                    if Self::ist_penning_paar(&k, o) { continue; }
                    if rc > 0.0 && (k.x - o.x).powi(2) + (k.y - o.y).powi(2) < (rc * 1.2).powi(2) { zu.push(sorted(nid, o.id)); }
                }
                for key in zu { self.frisch.entry(key).or_insert(6.0); }
            }
        }
        let qtxt = if q >= 0.0 { format!(" + {} MeV", dez(q, 2)) } else { format!(" ({} MeV)", dez(q, 2)) };
        let gl = format!("{} → {}{}", namen_ein.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(" + "), namen_aus.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(" + "), qtxt);
        self.logge(Ereignis { nr: 0, zeit_bew: 0.0, zeit_zerfall: 0.0, art: kand.art.to_string(), prozess: kand.prozess, ein: namen_ein, aus: namen_aus, q, x: cx, y: cy,
            austausch: kand.austausch.clone(), herkunft: kand.herkunft, gleichung: gl });
        Some(neue)
    }
    fn entferne_still(&mut self, ids: &[u32]) {
        self.koerper.retain(|k| !ids.contains(&k.id));
        self.kontakte.retain(|(a, b)| !ids.contains(a) && !ids.contains(b));
    }

    // ---------- Zerfaelle ----------
    fn zerfall_von(&mut self, id: u32) -> Option<Vec<u32>> {
        let i = self.pos(id)?;
        let k = self.koerper[i].clone();
        let ctx = self.ctx();
        let mut rng = self.rng.clone();
        let mut kand = self.regelwerk.einzeln(&k, &ctx, &mut rng);
        self.rng = rng;
        kand.retain(|c| c.gewicht > 0.0);
        while !kand.is_empty() {
            let w: Vec<f64> = kand.iter().map(|c| c.gewicht).collect();
            let j = self.rng.wahl(&w);
            let c = kand.remove(j);
            if let Some(neue) = self.wende_an(&[id], &c) { return Some(neue); }
            // Gescheitert, weil ein fremdes Coulombfeld die Energie verschiebt (z. B. ein eben erst ausgesandtes
            // Elektron sitzt noch auf dem Kern)? Dann nicht auf einen seltenen Kanal ausweichen, sondern warten.
            // Nicht fuer virtuelle Teilchen: Ein virtuelles W darf nicht warten (Lebensdauer < 1e-24 s).
            // Auch ein neutrales Atom wartet, wenn ein geladener Koerper ganz nah ist (z. B. das eben ausgesandte
            // Alphateilchen im Zeitraffer): Die Produkte (Ion + Elektron) spueren dessen Feld, der Mutterkern nicht.
            let nah = self.koerper.iter().any(|o| o.id != id && o.ladung3() != 0 && (o.x - k.x).powi(2) + (o.y - k.y).powi(2) < 900.0);
            if self.kraefte && k.virt == 0.0 && (self.u_mit_allen(&k, &[id]).abs() > 1e-3 || nah) {
                if let Some(i) = self.pos(id) { self.koerper[i].uhr = 1e-300; }
                return None;
            }
        }
        // kein Kanal moeglich: Zerfallsuhr stilllegen (virtuelle Teilchen: im naechsten Schritt erneut)
        if let Some(i) = self.pos(id) { self.koerper[i].uhr = if k.virt > 0.0 { 0.0 } else { f64::INFINITY }; }
        None
    }
    fn zerfaelle_verarbeiten(&mut self, dz: f64) {
        let mut q: Vec<(u32, f64)> = Vec::new();
        for k in self.koerper.iter_mut() {
            if k.uhr.is_finite() {
                k.uhr -= dz;
                if k.uhr <= 0.0 { q.push((k.id, -k.uhr)); }
            }
        }
        let mut zaehler = 0;
        while let Some((id, rest)) = q.pop() {
            zaehler += 1;
            if zaehler > 200_000 { break; }
            if let Some(neue) = self.zerfall_von(id) {
                for nid in neue {
                    if let Some(j) = self.pos(nid) {
                        let u = self.koerper[j].uhr - rest;
                        if self.koerper[j].uhr.is_finite() {
                            if u <= 0.0 && rest > 0.0 { self.koerper[j].uhr = 0.0; q.push((nid, -u)); }
                            else { self.koerper[j].uhr = u.max(0.0); }
                        }
                    }
                }
            }
        }
    }

    // ---------- Bewegung ----------
    fn krafte_berechnen(&self) -> Vec<(f64, f64)> {
        let n = self.koerper.len();
        let mut f = vec![(0.0, 0.0); n];
        let ef = self.feldstaerke();
        if ef != 0.0 { for (i, k) in self.koerper.iter().enumerate() { f[i].0 -= k.ladung() * ef; } }
        if !self.kraefte { return f; }
        let geladen: Vec<usize> = (0..n).filter(|&i| self.koerper[i].ladung3() != 0).collect();
        for a in 0..geladen.len() {
            for b in (a + 1)..geladen.len() {
                let (i, j) = (geladen[a], geladen[b]);
                let (ki, kj) = (&self.koerper[i], &self.koerper[j]);
                let (dx, dy) = (ki.x - kj.x, ki.y - kj.y);
                let r2 = dx * dx + dy * dy + EPS2;
                let s = E2 * ki.ladung() * kj.ladung() / (r2 * r2.sqrt());
                f[i].0 += s * dx;
                f[i].1 += s * dy;
                f[j].0 -= s * dx;
                f[j].1 -= s * dy;
            }
        }
        f
    }
    fn schrittweite(&self, rest: f64) -> f64 {
        // Ohne Kraefte und Magnetfeld laufen die Koerper geradlinig (oder im homogenen Roehrenfeld exakt parabolisch): ein Teilschritt genuegt
        let mut h = if !self.kraefte && self.b_feld == 0.0 { rest } else { rest.min(1.0) };
        let geladen: Vec<&Koerper> = self.koerper.iter().filter(|k| k.ladung3() != 0 && k.masse() > 0.0).collect();
        if self.kraefte {
            for a in 0..geladen.len() {
                for b in (a + 1)..geladen.len() {
                    let (ki, kj) = (geladen[a], geladen[b]);
                    let (dx, dy) = (ki.x - kj.x, ki.y - kj.y);
                    if dx * dx + dy * dy > 1600.0 { continue; }
                    let d = (dx * dx + dy * dy + EPS2).sqrt();
                    let (vx, vy) = (ki.vx() - kj.vx(), ki.vy() - kj.vy());
                    let vr = (vx * vx + vy * vy).sqrt();
                    let mu = ki.energie() * kj.energie() / (ki.energie() + kj.energie());
                    let tf = (mu * d * d * d / (E2 * (ki.ladung() * kj.ladung()).abs()).max(1e-30)).sqrt();
                    h = h.min(0.006 * tf);
                    if vr > 1e-12 { h = h.min(0.01 * d / vr); }
                }
            }
        }
        if self.b_feld != 0.0 {
            for k in &geladen { h = h.min(0.05 * k.energie() / (k.ladung().abs() * self.b_feld.abs()).max(1e-30)); }
        }
        // Untergrenze: Frueher rest/40 (0,05 fm/c bei dt = 2). Das war fuer Elektronen in der Coulombmulde eines
        // hochgeladenen nackten Kerns (Tiefe bis -265 MeV bei Z = 92) viel zu grob; die Energie schaukelte sich auf.
        h.max(rest / H_TEILER)
    }
    fn kick(&mut self, h: f64) {
        let f = self.krafte_berechnen();
        for (k, fk) in self.koerper.iter_mut().zip(f.iter()) { k.px += fk.0 * h; k.py += fk.1 * h; }
    }
    fn magnet(&mut self, h: f64) {
        if self.b_feld == 0.0 { return; }
        let b = self.b_feld;
        for k in self.koerper.iter_mut() {
            let q = k.ladung();
            if q == 0.0 { continue; }
            let th = -q * b * h / k.energie();
            let (c, s) = (th.cos(), th.sin());
            let (px, py) = (k.px, k.py);
            k.px = c * px - s * py;
            k.py = s * px + c * py;
        }
    }
    fn teilschritt(&mut self, h: f64) {
        let alt: Vec<(u32, f64, f64, f64, f64)> = self.koerper.iter().map(|k| (k.id, k.x, k.y, k.vx(), k.vy())).collect();
        self.kick(0.5 * h);
        self.magnet(0.5 * h);
        for k in self.koerper.iter_mut() { let e = k.energie(); k.x += k.px / e * h; k.y += k.py / e * h; }
        self.magnet(0.5 * h);
        self.kick(0.5 * h);
        self.kontakte_pruefen(&alt);
        self.waende();
    }

    fn kontakte_pruefen(&mut self, alt: &[(u32, f64, f64, f64, f64)]) {
        let n = self.koerper.len();
        if n < 2 { return; }
        let mut paare: Vec<(usize, usize)> = Vec::new();
        if n <= 120 {
            for i in 0..n { for j in (i + 1)..n { paare.push((i, j)); } }
        } else {
            let zell = 64.0;
            let mut raster: std::collections::BTreeMap<(i32, i32), Vec<usize>> = std::collections::BTreeMap::new();
            for (i, k) in self.koerper.iter().enumerate() { raster.entry(((k.x / zell).floor() as i32, (k.y / zell).floor() as i32)).or_default().push(i); }
            for (&(cx, cy), liste) in raster.iter() {
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        if let Some(nl) = raster.get(&(cx + dx, cy + dy)) {
                            for &i in liste { for &j in nl { if i < j { paare.push((i, j)); } } }
                        }
                    }
                }
            }
        }
        let mut treffer: Vec<(u32, u32, Option<f64>, f64)> = Vec::new();
        for (i, j) in paare {
            let (a, b) = (&self.koerper[i], &self.koerper[j]);
            let rc = Self::kontakt_radius(a, b);
            if rc <= 0.0 { continue; }
            let (ao, bo) = (&(alt[i].1, alt[i].2, alt[i].3, alt[i].4), &(alt[j].1, alt[j].2, alt[j].3, alt[j].4));
            let r0 = (ao.0 - bo.0, ao.1 - bo.1);
            let r1 = (a.x - b.x, a.y - b.y);
            let (sx, sy) = (r1.0 - r0.0, r1.1 - r0.1);
            let s2 = sx * sx + sy * sy;
            let t = if s2 > 1e-18 { (-(r0.0 * sx + r0.1 * sy) / s2).clamp(0.0, 1.0) } else { 0.0 };
            let dmin = ((r0.0 + t * sx).powi(2) + (r0.1 + t * sy).powi(2)).sqrt();
            let key = sorted(a.id, b.id);
            if self.frisch.contains_key(&key) { continue; }
            let d_end = (r1.0 * r1.0 + r1.1 * r1.1).sqrt();
            if dmin < rc {
                let vrel = ((a.vx() - b.vx()).powi(2) + (a.vy() - b.vy()).powi(2)).sqrt().max(1e-4);
                treffer.push((a.id, b.id, None, (2.0 * rc / vrel).clamp(5.0, 3000.0)));
            } else {
                if self.kraefte && a.ladung3() * b.ladung3() > 0 && a.art.ist_kern() && b.art.ist_kern() && d_end < 400.0 {
                    let (v0x, v0y) = (ao.2 - bo.2, ao.3 - bo.3);
                    let (v1x, v1y) = (a.vx() - b.vx(), a.vy() - b.vy());
                    let rv0 = r0.0 * v0x + r0.1 * v0y;
                    let rv1 = r1.0 * v1x + r1.1 * v1y;
                    if rv0 < 0.0 && rv1 >= 0.0 { treffer.push((a.id, b.id, Some(d_end), 0.0)); }
                }
            }
        }
        for (ia, ib, tun, block) in treffer {
            if tun.is_none() { self.frisch.insert(sorted(ia, ib), block); }
            self.paar_versuch(ia, ib, tun);
        }
    }

    /// Mittlerer Strom in Ampere seit Szenenbeginn: durchgelaufene Elektronen mal Elementarladung durch die Zerfallszeit
    /// (Darstellungstrick: die Zeit laeuft im Zeitraffer, der Wert ist also der Strom des gedachten Zeitraffers)
    pub fn strom_ampere(&self) -> f64 { if self.zeit_zerfall > 0.0 { self.strom_zaehler as f64 * 1.602_176_634e-19 / self.zeit_zerfall } else { 0.0 } }
    /// Roehre einschalten oder ausschalten; beim Einschalten gilt die jetzige Zahl freier Elektronen als Stromkreis-Soll
    pub fn setze_roehre(&mut self, an: bool) {
        if an && !self.roehre {
            let e = Art::aus_key("e-");
            self.elektronen_soll = self.koerper.iter().filter(|k| k.art == e).count();
        }
        self.roehre = an;
    }
    /// Elektroden der Gasentladungsroehre (Darstellungstricks, Buchfuehrung siehe PHYSIK.md):
    /// - Elektron hinter der Anode (rechte Wand): Es zaehlt als Strom. Sind mehr freie Elektronen da als im Stromkreis
    ///   vorgesehen, wird es abgefuehrt (Rueckgabe: Ids); sonst kehrt es mit 0,5 eV an der Kathode (linke Wand) zurueck.
    ///   Die Energiedifferenz buchen wir im Soll (aeussere Spannungsquelle).
    /// - Positives Ion hinter der Kathode: Es holt sich dort Elektronen und wird neutral (Grundzustand). Die Elektronen kommen
    ///   aus der Elektrode: Ladung, Leptonenzahl und Energie verbucht die Elektrode in `entw` (Reservoir), so dass Ladung
    ///   und Leptonenzahl exakt erhalten bleiben.
    /// Soll-Zahl freier Elektronen im Stromkreis setzen. Fehlende Elektronen entstehen sofort an der Kathode (linke Wand, 0,5 eV, Richtung
    /// nach rechts gestreut), ueberzaehlige werden an der Anode abgefuehrt (siehe `elektroden`). Rueckgabe: Anzahl neu eingespeister Elektronen.
    pub fn setze_elektronen_soll(&mut self, n: usize) -> usize {
        self.elektronen_soll = n;
        self.speise_elektronen_ein()
    }
    /// Fehlende Elektronen (weniger frei als Soll) aus der Kathode nachliefern. Ladung, Leptonenzahl und Energie verbucht das
    /// Elektrodenreservoir (`entw`), wie bei der Neutralisation der Ionen; so bleiben alle Erhaltungssaetze exakt.
    fn speise_elektronen_ein(&mut self) -> usize {
        if !self.roehre { return 0; }
        let e_minus = Art::aus_key("e-");
        let frei = self.koerper.iter().filter(|k| k.art == e_minus).count();
        if frei >= self.elektronen_soll { return 0; }
        let fehlt = self.elektronen_soll - frei;
        let h = self.hoehe;
        for _ in 0..fehlt {
            let m = masse_von(e_minus, 0.0, 0);
            let p = ((m + 0.5e-6).powi(2) - m * m).sqrt();
            let phi = (self.rng.gleich() - 0.5) * std::f64::consts::PI;
            let y = self.rng.gleich() * h;
            let id = self.neuer_koerper(&Produkt { art: e_minus, anregung: 0.0, elektronen: 0, atom_n: 0 }, 1.0, y, p * phi.cos(), p * phi.sin());
            let k = match self.pos(id) { Some(i) => self.koerper[i].clone(), None => continue };
            self.entw.ladung3 += 3;
            self.entw.lepton[0] -= 1;
            self.entw.e -= k.energie() + self.u_voll(&k, &[]);
            self.ruhe_ref += ruhe_grund(&k);
        }
        fehlt
    }
    fn elektroden(&mut self) -> Vec<u32> {
        let (w, h) = (self.breite, self.hoehe);
        let e_minus = Art::aus_key("e-");
        let mut abgefuehrt = Vec::new();
        self.speise_elektronen_ein();
        let mut frei = self.koerper.iter().filter(|k| k.art == e_minus).count();
        for i in 0..self.koerper.len() {
            let k = self.koerper[i].clone();
            if k.art == e_minus && k.x > w {
                self.strom_zaehler += 1;
                if frei > self.elektronen_soll { frei -= 1; abgefuehrt.push(k.id); continue; }
                let vor = k.energie() + self.u_voll(&k, &[]);
                let (m, ekin) = (k.masse(), 0.5e-6);
                let p = ((m + ekin).powi(2) - m * m).sqrt();
                let phi = (self.rng.gleich() - 0.5) * std::f64::consts::PI;
                let y = self.rng.gleich() * h;
                { let kk = &mut self.koerper[i]; kk.x = 1.0; kk.y = y; kk.px = p * phi.cos(); kk.py = p * phi.sin(); }
                let nach = self.koerper[i].clone();
                self.soll.e += nach.energie() + self.u_voll(&nach, &[]) - vor;
            } else if k.x < 0.0 && k.ladung3() > 0 {
                if let Art::Kern { z, .. } = k.art {
                    if k.elektronen >= z { continue; }
                    let fehlt = z - k.elektronen;
                    let vor = k.energie() + self.u_voll(&k, &[]);
                    let ruhe_vor = ruhe_grund(&k);
                    {
                        let kk = &mut self.koerper[i];
                        kk.elektronen = z; kk.atom_n = 0;
                        kk.m = masse_von_a(kk.art, kk.anregung, z, 0);
                        kk.x = -kk.x; if kk.px < 0.0 { kk.px = -kk.px; }
                    }
                    let kc = self.koerper[i].clone();
                    self.koerper[i].uhr = self.uhr_fuer(&kc);
                    let nach = self.koerper[i].clone();
                    let delta = nach.energie() + self.u_voll(&nach, &[]) - vor;
                    self.entw.ladung3 += 3 * fehlt as i64;
                    self.entw.lepton[0] -= fehlt as i64;
                    self.entw.e -= delta;
                    self.ruhe_ref += ruhe_grund(&nach) - ruhe_vor;
                    self.neutralisiert += 1;
                }
            }
        }
        abgefuehrt
    }

    fn waende(&mut self) {
        if !self.bad_photonen.is_empty() { self.bad_wand_nimmt_auf(); }
        let (w, h) = (self.breite, self.hoehe);
        let thermisch = self.thermisch;
        let abgefuehrt = if self.roehre { self.elektroden() } else { Vec::new() };
        let mut raus: Vec<u32> = abgefuehrt.clone();
        let mut spiegel: Vec<usize> = Vec::new();
        // Ueberdruckventil der Thermokammer (Darstellungstrick, siehe BAD_KOERPER_MAX): so viele leichte Teilchen duerfen
        // durch die Wand hinaus, wie die Kammer ueber der Grenze liegt
        let mut ventil = if thermisch { self.koerper.len().saturating_sub(self.bad_photonen.len()).saturating_sub(BAD_KOERPER_MAX) } else { 0 };
        for (i, k) in self.koerper.iter().enumerate() {
            if abgefuehrt.contains(&k.id) { continue; }
            let masselos = k.masse() <= 0.0;
            let draussen = k.x < 0.0 || k.x > w || k.y < 0.0 || k.y > h;
            if thermisch && draussen {
                // Die Wand der Thermokammer ist ein schwarzer Koerper: Photonen (und Neutrinos, die durch sie hindurchgehen)
                // verlassen die Kammer schon an der Wand, nicht erst weit draussen (gilt fuer Badphotonen schon in bad_wand_nimmt_auf)
                if masselos || k.art.ist_photon() || k.art.ist_neutrino() { raus.push(k.id); continue; }
                if ventil > 0 && k.virt == 0.0 && ventil_leicht(k.art) { raus.push(k.id); ventil -= 1; continue; }
            }
            // Heisse Reaktionsprodukte (kinetisch ueber 30 kT) verlassen die Thermokammer, die uebrigen werden gespiegelt (Modell)
            let ekin = k.energie() - k.masse();
            let grenze = (30.0 * self.temperatur_kev / 1000.0).max(0.5);
            if (self.wand_fest && k.masse() > 0.1) || (self.reflektor && k.art == (Art::Kern { z: 0, n: 1 })) || (thermisch && !masselos && ekin <= grenze) {
                if k.x < 0.0 || k.x > w || k.y < 0.0 || k.y > h { spiegel.push(i); }
            } else if thermisch && !masselos && k.x >= 0.0 && k.x <= w && k.y >= 0.0 && k.y <= h {
                // noch innerhalb: darf fliegen
            } else if k.x < -w || k.x > 2.0 * w || k.y < -h || k.y > 2.0 * h {
                raus.push(k.id);
            }
        }
        for i in spiegel {
            let vor = self.koerper[i].clone();
            let u0 = self.u_voll(&vor, &[]);
            let (za, zb) = (self.rng.normal(), self.rng.normal());
            let kt = self.temperatur_kev / 1000.0;
            {
                let k = &mut self.koerper[i];
                let (links, rechts, oben) = (k.x < 0.0, k.x > w, k.y < 0.0);
                // Waermebad: ein thermisches Teilchen verlaesst die Wand mit der Temperatur der Wand (Modell)
                let m = k.masse();
                if thermisch && m > 0.0 && k.virt == 0.0 && k.energie() - m <= (30.0 * kt).max(0.5) {
                    let s = (m * kt).sqrt();
                    if links || rechts { k.px = -s * za.abs() * if links { 1.0 } else { -1.0 }; k.py = s * zb; }
                    else { k.py = -s * za.abs() * if oben { 1.0 } else { -1.0 }; k.px = s * zb; }
                }
                if k.x < 0.0 { k.x = -k.x; k.px = -k.px; } else if k.x > w { k.x = 2.0 * w - k.x; k.px = -k.px; }
                if k.y < 0.0 { k.y = -k.y; k.py = -k.py; } else if k.y > h { k.y = 2.0 * h - k.y; k.py = -k.py; }
                k.x = k.x.clamp(0.0, w); k.y = k.y.clamp(0.0, h);
            }
            let nach = self.koerper[i].clone();
            // Die Wand ist ein Waermebad: die Arbeit der Positionskorrektur wird im Soll verbucht
            let de = self.u_voll(&nach, &[]) - u0 + nach.energie() - vor.energie();
            self.soll.e += de;
            self.waermebad += de;
        }
        for id in raus {
            if let Some(i) = self.pos(id) {
                let k = self.koerper[i].clone();
                if k.art.ist_photon() { self.detektor_buchen(&k); }
                let mut p = k.posten();
                p.v.e = k.energie() + self.u_voll(&k, &[]);
                self.entw.ladung3 += p.ladung3 as i64;
                self.entw.baryon3 += p.baryon3 as i64;
                for j in 0..3 { self.entw.lepton[j] += p.lepton[j] as i64; }
                self.entw.e += p.v.e;
                self.entw_ruhe += ruhe_grund(&k);
                self.entw_anzahl += 1;
                self.koerper.remove(i);
                self.kontakte.retain(|(a, b)| *a != id && *b != id);
            }
        }
    }

    /// Ein Schritt: Zerfallsuhr, dann Bewegung um `dt` (fm/c)
    pub fn schritt(&mut self) {
        self.ereignisse.clear();
        self.schritt_zaehler += 1;
        // Zerfallsuhr: echte Bewegungszeit des Schritts plus eingestellte Beschleunigung
        let dz = self.zerfall_s_pro_schritt + self.dt * FMC_S;
        self.zerfaelle_verarbeiten(dz);
        self.zeit_zerfall += dz;
        let mut rest = self.dt;
        let mut guard = 0;
        while rest > 1e-12 && guard < MAX_TEILSCHRITTE {
            let h = self.schrittweite(rest).min(rest);
            self.teilschritt(h);
            rest -= h;
            guard += 1;
        }
        self.zeit_bew += self.dt;
        if self.thermisch && self.temperatur_kev > 0.0 { self.bad_schritt(); }
        self.tief_gebundene_einfangen();
        if !self.frisch.is_empty() {
            let dt = self.dt;
            let orte: std::collections::BTreeMap<u32, usize> = self.koerper.iter().enumerate().map(|(i, k)| (k.id, i)).collect();
            let ks = &self.koerper;
            self.frisch.retain(|key, t| {
                *t -= dt;
                if *t > 0.0 { return true; }
                // abgelaufen: Sperre bleibt, solange sich die beiden noch ueberlappen
                match (orte.get(&key.0), orte.get(&key.1)) {
                    (Some(&i), Some(&j)) => {
                        let rc = Self::kontakt_radius(&ks[i], &ks[j]);
                        (ks[i].x - ks[j].x).powi(2) + (ks[i].y - ks[j].y).powi(2) < rc * rc
                    }
                    _ => false,
                }
            });
        }
    }
    /// Vermehrungsfaktor k = Spaltneutronen der naechsten Generation / Neutronen dieser Generation
    pub fn kettenreaktion_json(&self) -> String {
        let g = &self.geburten;
        let letzte = g.len() - 1;
        let k_je: Vec<String> = (0..letzte).map(|i| if g[i] > 0 { jnum(g[i + 1] as f64 / g[i] as f64) } else { "null".into() }).collect();
        let summe_alle: u64 = g[1..].iter().sum();
        let summe_vor: u64 = g[..letzte].iter().sum();
        let k_gesamt = if summe_vor > 0 { summe_alle as f64 / summe_vor as f64 } else { 0.0 };
        let k_zuletzt = if letzte >= 2 && g[letzte - 2] > 0 { g[letzte - 1] as f64 / g[letzte - 2] as f64 } else if letzte >= 1 && g[0] > 0 { g[1] as f64 / g[0] as f64 } else { 0.0 };
        let freie_n = self.koerper.iter().filter(|k| k.art == (Art::Kern { z: 0, n: 1 })).count();
        format!("{{\"geburten_je_generation\":{},\"k_je_generation\":{},\"k_zuletzt_vollstaendig\":{},\"k_gesamt\":{},\"freie_neutronen\":{},\"bewertung\":{},\"herkunft\":{}}}",
            jarr(&g.iter().map(|x| x.to_string()).collect::<Vec<_>>()), jarr(&k_je), jnum(k_zuletzt), jnum(k_gesamt), freie_n,
            jstr(if k_gesamt > 1.05 { "ueberkritisch" } else if k_gesamt < 0.95 { "unterkritisch" } else { "kritisch" }), Herkunft::Gesetz.json())
    }
    pub fn ereignisse_json(&self) -> String { jarr(&self.ereignisse.iter().map(|e| e.json()).collect::<Vec<_>>()) }
}

// ================= Thermisches Photonenbad =================
// Die Wand der Thermokammer ist ein schwarzer Koerper der eingestellten Temperatur. Sie fuellt die Kammer mit
// Waermestrahlung (Planck-Spektrum) und nimmt Photonen, die sie trifft, wieder auf. Jede Energie, die das Bad
// abgibt oder zuruecknimmt, steht im Soll und im Feld `waermebad`; im Kern bleibt die Bilanz streng.

/// zeta(3) (Apery-Konstante), fuer die Photonen-Anzahldichte
pub const ZETA3: f64 = 1.202_056_903_159_594_3;
/// Hoechstens so viele sichtbare Badphotonen gleichzeitig (Obergrenze, Darstellungstrick: der Browser bleibt fluessig).
/// Ohne Grenze waeren es bei kT = 2 MeV in einem 1000-fm-Wuerfel rund 250.
pub const BAD_PHOTONEN_MAX: usize = 120;
/// Ab so vielen Koerpern (ohne die sichtbaren Badphotonen) in der Kammer zerlegt das Bad keine weiteren Kerne (Obergrenze, Darstellungstrick:
/// ein heisser Urankern zerfiele sonst ganz in rund 235 Nukleonen, und die Kammer wuerde zaeh).
/// Ueber der Grenze wirkt die Wand ausserdem als Ueberdruckventil (Darstellungstrick): Leichte Teilchen (Nukleonen, d, t, ³He, α,
/// e±, Myonen, Pionen), die die Wand erreichen, verlassen die Kammer, bis die Grenze wieder erreicht ist. Gemessen (heiss_e,
/// 6 U-235 bei kT = 2 MeV, 1500 Schritte): ohne Ventil rund 1050 Koerper (vor allem n und p aus dem Abdampfen der Spalt- und
/// Compoundkerne, Gammas der Abregung, e± aus Paarbildung). Sie verschwinden nicht aus der Buchfuehrung: Ladung, Baryonen-,
/// Leptonenzahl und Energie stehen bei den entwichenen Teilchen, die Erhaltungssaetze bleiben exakt.
pub const BAD_KOERPER_MAX: usize = 300;
/// Darf durch das Ueberdruckventil: leichte Kerne bis A = 4 und alle Teilchen ausser virtuellen (siehe BAD_KOERPER_MAX)
/// Elektronen und Positronen gehoeren zum thermischen Paarplasma (siehe `paar_bad_schritt`) und bleiben in der Kammer.
fn ventil_leicht(art: Art) -> bool {
    match art { Art::Kern { z, n } => z + n <= 4, Art::Teilchen(_) => !(art == Art::aus_key("e-") || art == Art::aus_key("e+")) }
}
/// Zeitraffer der Photodesintegration durch das Bad (Darstellungstrick). Echt ist die Rate winzig gegen die
/// Bewegungszeit der Kammer: Ein Deuteron bei kT = 1,5 MeV lebt im Photonenbad rund 1e-16 s, ein Schritt dauert
/// aber nur rund 1e-24 s. Der Faktor verkuerzt diese Wartezeit fuer alle Kerne und Temperaturen gleich, so dass
/// die Verhaeltnisse (Temperaturabhaengigkeit, Kernsorten) echt bleiben.
pub const BAD_ZEITRAFFER: f64 = 1.0e5;

/// Photoabsorptionsrate eines ruhenden Kerns im Planck-Bad und Verteilung der aufgenommenen Photonenenergie
struct BadRate {
    /// Rate je fm/c (ohne Zeitraffer)
    gamma: f64,
    e: Vec<f64>,
    /// kumulierte Rate bis e[i]
    cdf: Vec<f64>,
}
impl BadRate {
    /// Photonenenergie (MeV) nach der Verteilung n(E) sigma(E), u gleichverteilt in [0,1)
    fn ziehe(&self, u: f64) -> f64 {
        let ziel = u * self.gamma;
        let i = self.cdf.partition_point(|&c| c < ziel).clamp(1, self.e.len() - 1);
        let (c0, c1) = (self.cdf[i - 1], self.cdf[i]);
        let f = if c1 > c0 { (ziel - c0) / (c1 - c0) } else { 0.5 };
        self.e[i - 1] + f.clamp(0.0, 1.0) * (self.e[i] - self.e[i - 1])
    }
}

/// Anzahldichte der Photonen der Hohlraumstrahlung (fm^-3): n = 2 zeta(3)/pi^2 (kT/(hbar c))^3 (Gesetz;
/// hbar c = 197,3269804 MeV fm, CODATA 2018). Beispiel kT = 1 MeV: 3,17e-8 fm^-3.
pub fn photonen_dichte(kt_mev: f64) -> f64 {
    if kt_mev <= 0.0 { return 0.0; }
    2.0 * ZETA3 / (std::f64::consts::PI * std::f64::consts::PI) * (kt_mev / HBARC).powi(3)
}

/// Photonenenergie (MeV) nach dem Planck-Spektrum der Anzahl, n(E) ~ E^2/(e^(E/kT)-1), Mittelwert 2,701 kT.
/// Exaktes Verfahren: x^2/(e^x-1) = Summe_j x^2 e^(-jx); Summand j mit Gewicht 1/j^3 waehlen, dann x aus Gamma(3, 1/j).
pub fn planck_energie(kt_mev: f64, rng: &mut Zufall) -> f64 {
    let u = rng.gleich() * ZETA3;
    let (mut j, mut s) = (1u32, 1.0f64);
    while s < u && j < 100_000 { j += 1; s += 1.0 / (j as f64).powi(3); }
    let x = -(rng.gleich_pos() * rng.gleich_pos() * rng.gleich_pos()).ln() / j as f64;
    x * kt_mev
}

/// Kleinste Abtrennenergie (MeV) fuer n, p oder alpha aus den Kernmassen (AME2020 ueber `masse_von`)
pub fn abtrennschwelle(z: i32, n: i32) -> f64 {
    let m = |z: i32, n: i32| masse_von(Art::Kern { z, n }, 0.0, 0);
    let m0 = m(z, n);
    let mut s = f64::INFINITY;
    for &(ze, ne) in &[(0, 1), (1, 0), (2, 2)] {
        let (zr, nr) = (z - ze, n - ne);
        if zr < 0 || nr < 0 || zr + nr < 1 { continue; }
        let v = m(zr, nr) + m(ze, ne) - m0;
        if v.is_finite() { s = s.min(v); }
    }
    s
}

/// Rate c * Integral n(E) sigma(E) dE ab der Abtrennschwelle fuer einen ruhenden Kern (Z, N) bei kT (MeV).
/// Unter der Schwelle wird ein Photon nur wieder abgestrahlt (Kern unveraendert): das bleibt weg.
fn bad_rate_berechnen(z: i32, n: i32, kt: f64) -> BadRate {
    let leer = BadRate { gamma: 0.0, e: Vec::new(), cdf: Vec::new() };
    let s = abtrennschwelle(z, n);
    if !s.is_finite() || kt <= 0.0 || s > 60.0 * kt { return leer; }
    let m = masse_von(Art::Kern { z, n }, 0.0, 0);
    let (e0, e1) = (s.max(0.0), s.max(0.0) + 40.0 * kt);
    let schritte = 800;
    let de = (e1 - e0) / schritte as f64;
    let vorf = 1.0 / (std::f64::consts::PI * std::f64::consts::PI * HBARC.powi(3));
    let (mut e, mut cdf) = (Vec::with_capacity(schritte + 1), Vec::with_capacity(schritte + 1));
    let (mut summe, mut f_alt) = (0.0, 0.0);
    for i in 0..=schritte {
        let eg = e0 + i as f64 * de;
        // Energie im Schwerpunktsystem Photon + ruhender Kern
        let ecm = (m * m + 2.0 * eg * m).sqrt() - m;
        let f = if eg <= 0.0 { 0.0 } else { vorf * eg * eg / (eg / kt).exp_m1() * crate::prozesse::photo::photoabsorption_fm2(z, n, ecm) };
        if i > 0 { summe += 0.5 * (f + f_alt) * de; }
        e.push(eg);
        cdf.push(summe);
        f_alt = f;
    }
    // c = 1 fm je fm/c
    BadRate { gamma: summe, e, cdf }
}

impl Welt {
    /// Erwartete Zahl sichtbarer Badphotonen: n_gamma mal Kammervolumen (Modell: Tiefe = kleinere Kantenlaenge, also ein
    /// Wuerfel), hoechstens `BAD_PHOTONEN_MAX`
    pub fn bad_soll(&self) -> f64 {
        if !self.thermisch { return 0.0; }
        let v = self.breite * self.hoehe * self.breite.min(self.hoehe);
        (photonen_dichte(self.temperatur_kev / 1000.0) * v).min(BAD_PHOTONEN_MAX as f64)
    }
    /// Photoabsorptionsrate (je fm/c, ohne Zeitraffer) eines ruhenden Kerns (Z, N) im Bad der aktuellen Temperatur
    pub fn bad_rate(&mut self, z: i32, n: i32) -> f64 {
        let kt = self.temperatur_kev / 1000.0;
        if (kt - self.bad_kt).abs() > 1e-15 { self.bad_tabelle.clear(); self.bad_kt = kt; }
        self.bad_tabelle.entry((z, n)).or_insert_with(|| bad_rate_berechnen(z, n, kt)).gamma
    }
    /// Ein Photon aus dem Bad erzeugen (Energie kommt aus dem Waermebad)
    fn bad_photon(&mut self, x: f64, y: f64, winkel: f64, e: f64, sichtbar: bool) -> u32 {
        let id = self.neuer_koerper(&Produkt::teil("gamma"), x, y, e * winkel.cos(), e * winkel.sin());
        let en = self.koerper.last().map(|k| k.energie()).unwrap_or(0.0);
        self.soll.e += en;
        self.waermebad += en;
        if sichtbar { self.bad_photonen.insert(id); }
        id
    }
    /// Photon geht ins Bad zurueck (die Wand nimmt es auf)
    fn bad_zurueck(&mut self, id: u32) {
        if let Some(i) = self.pos(id) {
            let e = self.koerper[i].energie();
            self.soll.e -= e;
            self.waermebad -= e;
            self.entferne_still(&[id]);
        }
        self.bad_photonen.remove(&id);
    }
    /// Neue Temperatur: alte Badphotonen zurueck ins Bad, Kammer mit Hohlraumstrahlung der neuen Temperatur fuellen
    fn bad_fuellen(&mut self) {
        let alte: Vec<u32> = self.bad_photonen.iter().copied().collect();
        for id in alte { self.bad_zurueck(id); }
        self.bad_photonen.clear();
        self.bad_tabelle.clear();
        self.bad_kt = self.temperatur_kev / 1000.0;
        if !self.thermisch { return; }
        let soll = self.bad_soll();
        let anzahl = soll.floor() as usize + if self.rng.gleich() < soll.fract() { 1 } else { 0 };
        let kt = self.temperatur_kev / 1000.0;
        for _ in 0..anzahl.min(BAD_PHOTONEN_MAX) {
            let (x, y, w) = (self.rng.gleich() * self.breite, self.rng.gleich() * self.hoehe, self.rng.winkel());
            let e = planck_energie(kt, &mut self.rng);
            self.bad_photon(x, y, w, e, true);
        }
    }
    /// Badphotonen, die die Wand erreichen, nimmt die Wand auf (schwarzer Koerper)
    fn bad_wand_nimmt_auf(&mut self) {
        let (w, h) = (self.breite, self.hoehe);
        let raus: Vec<u32> = self.koerper.iter().filter(|k| self.bad_photonen.contains(&k.id) && (k.x < 0.0 || k.x > w || k.y < 0.0 || k.y > h)).map(|k| k.id).collect();
        for id in raus { self.bad_zurueck(id); }
    }
    /// Je Schritt: Die Wand strahlt Photonen ein, und das Bad zerlegt Kerne (Photodesintegration als Ratengleichung)
    fn bad_schritt(&mut self) {
        let kt = self.temperatur_kev / 1000.0;
        if (kt - self.bad_kt).abs() > 1e-15 { self.bad_tabelle.clear(); self.bad_kt = kt; }
        // in Reaktionen verbrauchte Badphotonen austragen
        let da: BTreeSet<u32> = self.koerper.iter().map(|k| k.id).collect();
        self.bad_photonen.retain(|id| da.contains(id));
        // 1. Einstrahlung der Wand. Im Gleichgewicht verlassen je Zeit und Randlaenge n2 c / pi Photonen die Flaeche
        //    (2D, isotrop); genauso viele strahlt die Wand ein, mit Lambert-Verteilung (Dichte ~ cos) um die Normale.
        let (w, h) = (self.breite, self.hoehe);
        let umfang = 2.0 * (w + h);
        let rate = if w > 0.0 && h > 0.0 { self.bad_soll() * umfang / (std::f64::consts::PI * w * h) } else { 0.0 };
        if rate > 0.0 {
            let mut t = self.rng.expo(1.0 / rate);
            while t < self.dt && self.bad_photonen.len() < BAD_PHOTONEN_MAX {
                let s = self.rng.gleich() * umfang;
                let (x, y, normale) = if s < w { (s, 0.0, 0.5 * std::f64::consts::PI) } else if s < w + h { (w, s - w, std::f64::consts::PI) }
                    else if s < 2.0 * w + h { (s - w - h, h, -0.5 * std::f64::consts::PI) } else { (0.0, s - 2.0 * w - h, 0.0) };
                let th = normale + (2.0 * self.rng.gleich() - 1.0).asin();
                let flug = self.dt - t; // seit der Aussendung im Schritt zurueckgelegt
                let e = planck_energie(kt, &mut self.rng);
                self.bad_photon((x + flug * th.cos()).clamp(0.0, w), (y + flug * th.sin()).clamp(0.0, h), th, e, true);
                t += self.rng.expo(1.0 / rate);
            }
        }
        // 2. Paarplasma: gamma gamma <-> e+ e- (Breit-Wheeler und Dirac-Vernichtung im Bad)
        self.paar_bad_schritt();
        // 3. Photodesintegration: Rate c * Integral n(E) sigma(E) dE je Kern (mit Zeitraffer, Darstellungstrick)
        if !self.regelwerk.ist_an("photodesintegration") || self.koerper.len().saturating_sub(self.bad_photonen.len()) >= BAD_KOERPER_MAX { return; }
        let dauer = self.dt * BAD_ZEITRAFFER;
        let mut treffer: Vec<(u32, f64)> = Vec::new();
        for i in 0..self.koerper.len() {
            let k = &self.koerper[i];
            let (z, n) = match k.art { Art::Kern { z, n } if z + n >= 2 && k.anregung <= 0.0 && k.virt == 0.0 => (z, n), _ => continue };
            let r = self.bad_tabelle.entry((z, n)).or_insert_with(|| bad_rate_berechnen(z, n, kt));
            if r.gamma <= 0.0 { continue; }
            if self.rng.gleich() < -(-r.gamma * dauer).exp_m1() { treffer.push((k.id, r.ziehe(self.rng.gleich()))); }
        }
        for (id, e) in treffer {
            if self.koerper.len().saturating_sub(self.bad_photonen.len()) >= BAD_KOERPER_MAX { break; }
            let k = match self.pos(id) { Some(i) => self.koerper[i].clone(), None => continue };
            let wnk = self.rng.winkel();
            let ph = self.bad_photon(k.x, k.y, wnk, e, false);
            let phk = self.koerper.last().unwrap().clone();
            let ecm = self.ecm_paar(&phk, &k);
            let ctx = self.ctx();
            let kand = crate::prozesse::photo::Photodesintegration.paar(&phk, &k, ecm, &ctx, &mut self.rng);
            let ok = match kand.first() { Some(c) => self.wende_an(&[ph, id], c).is_some(), None => false };
            if !ok { self.bad_zurueck(ph); }
        }
    }
}

// ================= Paarplasma im Photonenbad: gamma gamma <-> e+ e- =================
// Bei kT ~ m_e c^2 ist das Photonenbad so energiereich, dass zwei Photonen ein Elektron-Positron-Paar bilden koennen
// (Breit-Wheeler), und Paare zerstrahlen wieder (Dirac). Im Gleichgewicht stellt sich die Paardichte der Fermi-Dirac-
// Statistik ein. Beides laeuft als Ratengleichung mit thermisch gemittelten Raten (wie die Photodesintegration):
//   Paarbildung je Volumen   R = 1/2 ∫∫ n(E1) n(E2) <sigma_BW(s) (1 - cos θ)> c · <(1 - f+)(1 - f-)>
//   Vernichtung je Volumen   K n+ n-,   K = R / n0²   (detailliertes Gleichgewicht, n0 = Fermi-Dirac-Dichte bei mu = 0)
// K ist damit das thermische Mittel von sigma_Dirac · v_Moeller samt Bose-Verstaerkung (1 + f_gamma)² der Endphotonen,
// so wie es das detaillierte Gleichgewicht verlangt; sigma_BW und sigma_Dirac haengen selbst ueber dasselbe Prinzip
// zusammen (photo::dirac_annihilation_fm2). Volumen: wie beim Photonenbad Kammerflaeche mal kleinere Kantenlaenge (Modell).
// Darstellungstricks: Zeitraffer `PAAR_ZEITRAFFER`; Paare entstehen aus dem Bad und zerstrahlen ins Bad (die beiden
// Vernichtungsphotonen gehen in die Waermestrahlung ueber); fuer jedes verbrauchte sichtbare Badphoton erscheint an einem
// zufaelligen Ort ein neues (im Gleichgewicht ersetzen die Vernichtungsphotonen genau die verbrauchten); ein Paar erscheint
// um PAAR_ABSTAND_FM getrennt. Die e+ und e- in der Kammer
// zaehlen mit ihrer Anzahl; ihre Bewegung ist die der 2D-Kammer (Wand thermisch, Modell), die Raten nehmen sie als thermisch an.
// Energie, Ladung und Leptonenzahl sind in jedem Ereignis streng erhalten (Waermebad-Buchung wie beim Photonenbad).

/// Zeitraffer fuer gamma gamma <-> e+ e- im Bad (Darstellungstrick, gleicher Wert wie BAD_ZEITRAFFER). Echt dauert es bei
/// kT = 2 MeV rund 3e-19 s, bis sich die Paardichte einstellt (ein Kammerschritt ist ~7e-24 s); im Zeitraffer etwa 25 Schritte.
pub const PAAR_ZEITRAFFER: f64 = BAD_ZEITRAFFER;
/// Abstand (fm), mit dem ein Paar aus dem Bad in der Kammer erscheint (Darstellungstrick, siehe `paar_bad_schritt`)
const PAAR_ABSTAND_FM: f64 = 60.0;
/// Groesster Breit-Wheeler-Querschnitt (fm^2), fuer das Verwerfungsverfahren
const SIGMA_BW_MAX: f64 = 17.01;

/// Thermische Raten fuer gamma gamma <-> e+ e- bei kT (MeV)
#[derive(Clone, Debug)]
pub struct PaarRate {
    pub kt: f64,
    /// Rate je fm/c eines Photons der Energie e[i] (MeV) gegen das Planck-Bad, ohne Pauli-Blockade
    pub e: Vec<f64>,
    pub gamma: Vec<f64>,
    /// Paarbildung je fm^3 und fm/c ohne Pauli-Blockade: 1/2 ∫ n(E) Gamma(E) dE
    pub r0: f64,
    /// mittlere Pauli-Blockade <(1 - f+)(1 - f-)> (Fermi-Dirac, mu = 0)
    pub blockade: f64,
    /// Fermi-Dirac-Dichte einer Sorte (e- oder e+, je 2 Spinzustaende) bei mu = 0 (fm^-3)
    pub n0: f64,
    /// Vernichtungskoeffizient (fm^3 je fm/c): Rate je Volumen = K n+ n-
    pub k_ann: f64,
}

/// Phi(smax) = ∫_{4 m²}^{smax} s sigma_BW(s) ds (fm^2 MeV^4), Stuetzstellen in ln(s / 4m²)
fn phi_tabelle() -> &'static Vec<(f64, f64)> {
    static T: std::sync::OnceLock<Vec<(f64, f64)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let s0 = 4.0 * M_E * M_E; let n = 4000; let tmax = 16.0;
        let mut v = Vec::with_capacity(n + 1); let (mut summe, mut f_alt) = (0.0, 0.0);
        for i in 0..=n {
            let t = tmax * (i as f64 / n as f64).powi(2); let s = s0 * t.exp();
            let f = s * s * crate::prozesse::photo::breit_wheeler_fm2(s); // s sigma ds = s² sigma dt
            if i > 0 { let t0 = tmax * ((i - 1) as f64 / n as f64).powi(2); summe += 0.5 * (f + f_alt) * (t - t0); }
            v.push((t, summe)); f_alt = f;
        }
        v
    })
}
fn phi(smax: f64) -> f64 {
    let s0 = 4.0 * M_E * M_E; if smax <= s0 { return 0.0; }
    let t = (smax / s0).ln(); let tab = phi_tabelle();
    let i = tab.partition_point(|a| a.0 < t).clamp(1, tab.len() - 1);
    let (a, b) = (tab[i - 1], tab[i]); let f = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
    a.1 + f * (b.1 - a.1)
}
/// Rate (je fm/c) eines Photons der Energie e (MeV) gegen das isotrope Planck-Bad bei kT, ohne Pauli-Blockade:
/// Gamma(E) = ∫ dE2 n(E2) · 1/2 ∫_{-1}^{1} d(cos θ) sigma(2 E E2 (1 - cos θ)) (1 - cos θ) c
///          = 1/(8 pi² (hbar c)³ E²) ∫ dE2 Phi(4 E E2) / (e^{E2/kT} - 1)
pub fn bw_rate_photon(e: f64, kt: f64) -> f64 {
    if e <= 0.0 || kt <= 0.0 { return 0.0; }
    let e2min = M_E * M_E / e; let n = 600; let wmax = 60.0 * kt;
    let mut summe = 0.0; let mut alt = (0.0, 0.0);
    for i in 0..=n {
        let w = wmax * (i as f64 / n as f64).powi(2); let e2 = e2min + w;
        let f = phi(4.0 * e * e2) / (e2 / kt).exp_m1();
        if i > 0 { summe += 0.5 * (f + alt.1) * (w - alt.0); }
        alt = (w, f);
    }
    summe / (8.0 * std::f64::consts::PI * std::f64::consts::PI * HBARC.powi(3) * e * e)
}
/// Fermi-Dirac-Dichte (fm^-3) einer Sorte mit 2 Spinzustaenden: 1/(pi² (hbar c)³) ∫ p² dp / (e^{(E - mu)/kT} + 1)
pub fn fermi_dichte(kt: f64, mu: f64) -> f64 {
    if kt <= 0.0 { return 0.0; }
    let n = 3000; let pmax = 60.0 * kt + mu.abs() + 10.0 * M_E; let dp = pmax / n as f64; let mut summe = 0.0;
    for i in 1..=n { let p = (i as f64 - 0.5) * dp; let e = (p * p + M_E * M_E).sqrt(); summe += p * p / (((e - mu) / kt).exp() + 1.0) * dp; }
    summe / (std::f64::consts::PI * std::f64::consts::PI * HBARC.powi(3))
}
/// Lab-Energien (MeV) des Paars aus zwei Photonen E1, E2 mit 1 - cos θ = x: im Schwerpunktsystem isotrop (Modell),
/// cos chi = u in [-1, 1]
fn paar_energien(e1: f64, e2: f64, x: f64, u: f64) -> (f64, f64) {
    let s = 2.0 * e1 * e2 * x; let w = e1 + e2; let p = (e1 * e1 + e2 * e2 + 2.0 * e1 * e2 * (1.0 - x)).max(0.0).sqrt();
    let rs = s.max(0.0).sqrt(); if rs <= 2.0 * M_E { return (w / 2.0, w / 2.0); }
    let (g, bc) = (w / rs, p / w); let be = (1.0 - 4.0 * M_E * M_E / s).sqrt();
    (g * rs / 2.0 * (1.0 + bc * be * u), g * rs / 2.0 * (1.0 - bc * be * u))
}
fn blockade(e_plus: f64, e_minus: f64, kt: f64) -> f64 { (1.0 - 1.0 / ((e_plus / kt).exp() + 1.0)) * (1.0 - 1.0 / ((e_minus / kt).exp() + 1.0)) }
/// Photonenpaar (E2, x = 1 - cos θ) zu einem Photon E1 aus dem Bad ziehen, verteilt wie n(E2) sigma(s) x (Verwerfungsverfahren)
fn ziehe_partner(e1: f64, kt: f64, rng: &mut Zufall) -> Option<(f64, f64)> {
    for _ in 0..200_000 {
        let e2 = planck_energie(kt, rng); let x = 2.0 * rng.gleich();
        let sg = crate::prozesse::photo::breit_wheeler_fm2(2.0 * e1 * e2 * x);
        if rng.gleich() * 2.0 * SIGMA_BW_MAX < sg * x { return Some((e2, x)); }
    }
    None
}
fn poisson(m: f64, rng: &mut Zufall) -> u64 {
    if m <= 0.0 { return 0; }
    if m > 40.0 { return (m + m.sqrt() * rng.normal()).round().max(0.0) as u64; }
    let (l, mut k, mut p) = ((-m).exp(), 0u64, 1.0);
    loop { p *= rng.gleich(); if p <= l { return k; } k += 1; }
}

impl PaarRate {
    pub fn berechnen(kt: f64) -> PaarRate {
        let n_e = 160; let (lo, hi) = ((0.002f64).ln(), (400.0f64).ln());
        let e: Vec<f64> = (0..n_e).map(|i| (lo + (hi - lo) * i as f64 / (n_e - 1) as f64).exp()).collect();
        let gamma: Vec<f64> = e.iter().map(|&x| bw_rate_photon(x, kt)).collect();
        // r0 = 1/2 ∫ n(E) Gamma(E) dE, n(E) = E²/(pi² (hbar c)³ (e^{E/kT} - 1)), Integration in ln E
        let vorf = 1.0 / (std::f64::consts::PI * std::f64::consts::PI * HBARC.powi(3));
        let mut r0 = 0.0;
        for i in 1..n_e {
            let f = |j: usize| vorf * e[j].powi(3) / (e[j] / kt).exp_m1() * gamma[j];
            r0 += 0.5 * (f(i) + f(i - 1)) * (e[i].ln() - e[i - 1].ln());
        }
        r0 *= 0.5;
        // mittlere Pauli-Blockade: Monte-Carlo mit eigenem Zufall (die Kammer bleibt reproduzierbar)
        let mut rng = Zufall::neu(0x5eed_0b1e);
        let (mut sw, mut swb) = (0.0, 0.0);
        for _ in 0..40_000 {
            let (e1, e2, x) = (planck_energie(kt, &mut rng), planck_energie(kt, &mut rng), 2.0 * rng.gleich());
            let w = crate::prozesse::photo::breit_wheeler_fm2(2.0 * e1 * e2 * x) * x; if w <= 0.0 { continue; }
            let (ep, em) = paar_energien(e1, e2, x, 2.0 * rng.gleich() - 1.0);
            sw += w; swb += w * blockade(ep, em, kt);
        }
        let blockade = if sw > 0.0 { swb / sw } else { 1.0 };
        let n0 = fermi_dichte(kt, 0.0);
        let k_ann = if n0 > 0.0 { r0 * blockade / (n0 * n0) } else { 0.0 };
        PaarRate { kt, e, gamma, r0, blockade, n0, k_ann }
    }
    /// Gamma(E) je fm/c (ohne Blockade), log-linear interpoliert
    pub fn gamma_bei(&self, e: f64) -> f64 {
        if e <= self.e[0] { return 0.0; }
        let i = self.e.partition_point(|&x| x < e).clamp(1, self.e.len() - 1);
        let f = ((e.ln() - self.e[i - 1].ln()) / (self.e[i].ln() - self.e[i - 1].ln())).clamp(0.0, 1.0);
        self.gamma[i - 1] + f * (self.gamma[i] - self.gamma[i - 1])
    }
}

impl Welt {
    /// Thermische Paarraten bei der aktuellen Temperatur (Zwischenspeicher)
    pub fn paar_rate(&mut self) -> Option<&PaarRate> {
        let kt = self.temperatur_kev / 1000.0;
        if kt <= 0.0 { return None; }
        if self.paar_rate.as_ref().map(|r| (r.kt - kt).abs() > 1e-12).unwrap_or(true) { self.paar_rate = Some(PaarRate::berechnen(kt)); }
        self.paar_rate.as_ref()
    }
    /// Kammervolumen des Bads (fm^3), wie in `bad_soll` (Modell: Wuerfel mit der kleineren Kantenlaenge als Tiefe)
    pub fn bad_volumen(&self) -> f64 { self.breite * self.hoehe * self.breite.min(self.hoehe) }
    /// Je Schritt: Paarbildung aus dem Bad und Vernichtung ins Bad (Ratengleichung mit Zeitraffer)
    fn paar_bad_schritt(&mut self) {
        let kt = self.temperatur_kev / 1000.0;
        // unter 30 keV ist die Paardichte winzig (n0 ~ e^{-m/kT}); spart die Rechnung
        if kt < 0.03 || !self.regelwerk.ist_an("breit_wheeler") { return; }
        let rate = match self.paar_rate() { Some(r) => r.clone(), None => return };
        let v = self.bad_volumen(); if v <= 0.0 { return; }
        let dauer = self.dt * PAAR_ZEITRAFFER;
        let (ep_art, em_art, g_art) = (Art::aus_key("e+"), Art::aus_key("e-"), Art::aus_key("gamma"));
        // 1. Vernichtung ins Bad: K n+ n- V, je Ereignis ein Positron (zufaellig) mit dem naechsten freien Elektron
        let (np, nm) = (self.koerper.iter().filter(|k| k.art == ep_art).count(), self.koerper.iter().filter(|k| k.art == em_art).count());
        if self.regelwerk.ist_an("annihilation") && np > 0 && nm > 0 {
            let erwartet = rate.k_ann * np as f64 * nm as f64 / v * dauer;
            let anzahl = poisson(erwartet, &mut self.rng);
            for _ in 0..anzahl {
                let pos: Vec<u32> = self.koerper.iter().filter(|k| k.art == ep_art).map(|k| k.id).collect();
                if pos.is_empty() { break; }
                let pid = pos[((self.rng.gleich() * pos.len() as f64) as usize).min(pos.len() - 1)];
                let p = self.koerper[self.pos(pid).unwrap()].clone();
                let eid = self.koerper.iter().filter(|k| k.art == em_art).min_by(|a, b| ((a.x - p.x).powi(2) + (a.y - p.y).powi(2)).partial_cmp(&((b.x - p.x).powi(2) + (b.y - p.y).powi(2))).unwrap()).map(|k| k.id);
                let Some(eid) = eid else { break };
                let mut c = Kandidat::neu("annihilation", "Vernichtung im Bad", 1.0, 2.0 * M_E, vec![Produkt::teil("gamma"), Produkt::teil("gamma")], Herkunft::Modell("Dirac-Vernichtung, thermische Rate aus dem detaillierten Gleichgewicht"));
                c.austausch = Some("Elektron (virtuell)".into());
                if let Some(neu) = self.wende_an(&[pid, eid], &c) {
                    // die beiden Photonen gehen in die Waermestrahlung des Bads ueber
                    for id in neu { self.bad_zurueck(id); }
                    self.bad_paare.1 += 1;
                }
            }
        }
        // 2. Paarbildung: R0 V Ereignisse, angenommen mit der Pauli-Blockade
        let erwartet = rate.r0 * v * dauer;
        let anzahl = poisson(erwartet, &mut self.rng);
        for _ in 0..anzahl {
            // Photon 1: ein sichtbares Badphoton, gewaehlt mit Gewicht Gamma(E); sonst eins aus dem unsichtbaren Bad
            let kand: Vec<(u32, f64)> = self.koerper.iter().filter(|k| self.bad_photonen.contains(&k.id) && k.art == g_art).map(|k| (k.id, rate.gamma_bei(k.energie()))).collect();
            let summe: f64 = kand.iter().map(|a| a.1).sum();
            let sichtbar = if summe > 0.0 { let gew: Vec<f64> = kand.iter().map(|a| a.1).collect(); Some(kand[self.rng.wahl(&gew)].0) } else { None };
            let (e1, x, e2) = match sichtbar {
                Some(id) => { let e1 = self.koerper[self.pos(id).unwrap()].energie(); match ziehe_partner(e1, kt, &mut self.rng) { Some((e2, x)) => (e1, x, e2), None => continue } }
                None => {
                    let mut z = None;
                    for _ in 0..200_000 { let (a, b, x) = (planck_energie(kt, &mut self.rng), planck_energie(kt, &mut self.rng), 2.0 * self.rng.gleich());
                        if self.rng.gleich() * 2.0 * SIGMA_BW_MAX < crate::prozesse::photo::breit_wheeler_fm2(2.0 * a * b * x) * x { z = Some((a, x, b)); break; } }
                    match z { Some(t) => t, None => continue }
                }
            };
            let u = 2.0 * self.rng.gleich() - 1.0;
            let (epl, emi) = paar_energien(e1, e2, x, u);
            if self.rng.gleich() >= blockade(epl, emi, kt) { continue; }
            // Photonen in der Ebene: Winkel phi mit cos phi = 1 - x (gleiche invariante Masse und gleicher Gesamtimpuls wie in 3D)
            let (ph1, x0, y0, w1) = match sichtbar {
                Some(id) => { let k = &self.koerper[self.pos(id).unwrap()]; (id, k.x, k.y, k.py.atan2(k.px)) }
                None => { let (x0, y0, w1) = (self.rng.gleich() * self.breite, self.rng.gleich() * self.hoehe, self.rng.winkel()); let id = self.bad_photon(x0, y0, w1, e1, false); (id, x0, y0, w1) }
            };
            let phi = (1.0 - x).clamp(-1.0, 1.0).acos() * if self.rng.gleich() < 0.5 { 1.0 } else { -1.0 };
            let ph2 = self.bad_photon(x0, y0, w1 + phi, e2, false);
            let c = {
                let (a, b) = (self.koerper[self.pos(ph1).unwrap()].clone(), self.koerper[self.pos(ph2).unwrap()].clone());
                let ecm = self.ecm_paar(&a, &b);
                let ctx = self.ctx();
                crate::prozesse::photo::BreitWheeler.paar(&a, &b, ecm, &ctx, &mut self.rng)
            };
            let neu = match c.first() { Some(c) => self.wende_an(&[ph1, ph2], c), None => None };
            if let Some(neu) = neu {
                // Darstellungstrick: Das Paar erscheint um PAAR_ABSTAND_FM getrennt (die Rate ist ein thermisches Mittel,
                // der Geburtsort in der Ebene nur ein Bild). Sonst erzwaenge die enge Coulomb-Begegnung bei jedem Paar
                // Hunderte winziger Teilschritte. Die Arbeit gegen die Anziehung kommt aus dem Waermebad (Soll).
                let wr = self.rng.winkel(); let (ux, uy) = (wr.cos(), wr.sin());
                for (j, id) in neu.iter().enumerate() {
                    let Some(i) = self.pos(*id) else { continue };
                    let vor = self.koerper[i].clone(); let u0 = self.u_voll(&vor, &[]);
                    let sg = if j == 0 { -0.5 } else { 0.5 };
                    self.koerper[i].x = (x0 + sg * PAAR_ABSTAND_FM * ux).clamp(0.0, self.breite);
                    self.koerper[i].y = (y0 + sg * PAAR_ABSTAND_FM * uy).clamp(0.0, self.hoehe);
                    let nach = self.koerper[i].clone(); let de = self.u_voll(&nach, &[]) - u0;
                    self.soll.e += de; self.waermebad += de;
                }
                self.bad_paare.0 += 1;
                if sichtbar.is_some() {
                    // das Bad ersetzt das verbrauchte sichtbare Photon an einem zufaelligen Ort (im Gleichgewicht liefern die
                    // Vernichtungsphotonen genau so viele nach; so bleibt die Zahl der sichtbaren Badphotonen beim Planck-Wert)
                    self.bad_photonen.remove(&ph1);
                    let (x, y, wk) = (self.rng.gleich() * self.breite, self.rng.gleich() * self.hoehe, self.rng.winkel());
                    let e = planck_energie(kt, &mut self.rng);
                    self.bad_photon(x, y, wk, e, true);
                }
            } else {
                self.bad_zurueck(ph2);
                if sichtbar.is_none() { self.bad_zurueck(ph1); }
            }
        }
    }
}
