//! Fassade: alles, was die Oberflaeche braucht, als einfache Funktionen mit Zahlen und JSON-Text.
//! Die C-ABI in `wasm/` (und spaeter eine native DLL) ruft nur diese Fassade auf.
use crate::atom;
use crate::koerper::*;
use crate::nuklide;
use crate::quark::QuarkSim;
use crate::reaktion;
use crate::szenen;
use crate::teilchen;
use crate::typen::*;
use crate::welt::{Ereignis, Welt};

/// Felder je Koerper im Int-Puffer
pub const INTS_JE_KOERPER: usize = 8;
/// Felder je Koerper im Float-Puffer
pub const FLOATS_JE_KOERPER: usize = 8;

pub struct Atomwerk {
    pub welt: Welt,
    pub quark: Option<QuarkSim>,
    pub szene: String,
    pub szene_typ: &'static str,
    pub ints: Vec<i32>,
    pub floats: Vec<f32>,
    puffer: Vec<Ereignis>,
    karte: Option<String>,
    katalog: Option<String>,
}

pub fn art_aus(typ: i32, a: i32, b: i32) -> Art {
    if typ == 0 { Art::Kern { z: a, n: b } } else { Art::aus_id(a.clamp(0, teilchen::katalog().len() as i32 - 1) as u16) }
}

impl Atomwerk {
    pub fn neu(seed: u64) -> Atomwerk {
        Atomwerk { welt: Welt::neu(seed), quark: None, szene: String::new(), szene_typ: "welt", ints: Vec::new(), floats: Vec::new(), puffer: Vec::new(), karte: None, katalog: None }
    }

    // ---------- Zustand fuer die Zeichnung ----------
    /// Fuellt die Puffer; Rueckgabe: Anzahl Koerper
    pub fn exportiere(&mut self) -> usize {
        let n = self.welt.koerper.len();
        self.ints.clear();
        self.floats.clear();
        for k in &self.welt.koerper {
            let (art, z, nn, tid) = match k.art { Art::Kern { z, n } => (1, z, n, -1), Art::Teilchen(i) => (0, 0, 0, i as i32) };
            let flags = (k.virt > 0.0) as i32 | ((k.anregung > 0.0) as i32) << 1 | (k.atom_n.clamp(0, 255) << 8);
            self.ints.extend_from_slice(&[k.id as i32, art, z, nn, tid, k.ladung3(), k.elektronen, flags]);
            let e = k.energie();
            self.floats.extend_from_slice(&[k.x as f32, k.y as f32, (k.px / e) as f32, (k.py / e) as f32, k.radius_anzeige() as f32, k.anregung as f32, k.masse() as f32, e as f32]);
        }
        n
    }

    // ---------- Schritte und Ereignisse ----------
    pub fn schritt(&mut self, anzahl: u32) {
        for _ in 0..anzahl {
            self.welt.schritt();
            let ev: Vec<Ereignis> = self.welt.ereignisse.drain(..).collect();
            for e in ev { if self.puffer.len() < 4000 { self.puffer.push(e); } }
        }
    }
    /// Photonen, die die Kammer seit dem letzten Abruf verlassen haben, als JSON-Liste; leert den Puffer
    pub fn detektor_json(&mut self) -> String {
        let s = jarr(&self.welt.detektor.iter().map(|d| d.json()).collect::<Vec<_>>());
        self.welt.detektor.clear();
        s
    }
    /// Atom in eine atomare Anregungsstufe setzen (0 = Grundzustand)
    pub fn atomstufe(&mut self, id: u32, stufe: i32) -> bool { self.welt.setze_atomstufe(id, stufe) }
    /// Ereignisse seit dem letzten Abruf als JSON-Liste; leert den Puffer
    pub fn ereignisse_json(&mut self) -> String {
        let s = jarr(&self.puffer.iter().map(|e| e.json()).collect::<Vec<_>>());
        self.puffer.clear();
        s
    }

    // ---------- Befehle ----------
    pub fn hinzu(&mut self, art: Art, x: f64, y: f64, px: f64, py: f64, anregung: f64, ne: i32) -> u32 { self.welt.fuege_hinzu(art, x, y, px, py, anregung, ne) }
    pub fn schiesse(&mut self, art: Art, x: f64, y: f64, winkel: f64, ekin: f64, ne: i32) -> u32 { self.welt.schiesse(art, x, y, winkel, ekin, ne) }
    pub fn entferne(&mut self, id: u32) -> bool { self.welt.entferne(id) }
    pub fn bewege(&mut self, id: u32, x: f64, y: f64) -> bool { self.welt.bewege_zu(id, x, y) }
    pub fn temperatur(&mut self, kev: f64) { self.welt.setze_temperatur(kev); }
    pub fn magnetfeld(&mut self, b: f64) { self.welt.b_feld = b; }
    /// Roehrenspannung in Volt (Anode rechts positiv). Ein Wert ungleich null schaltet die Elektroden ein.
    pub fn feld(&mut self, volt: f64) {
        self.welt.spannung = if volt.is_finite() { volt.clamp(-1e6, 1e6) } else { 0.0 };
        if self.welt.spannung != 0.0 { self.welt.setze_roehre(true); }
    }
    /// Elektroden der Roehre ein- oder ausschalten
    pub fn roehre(&mut self, an: bool) { self.welt.setze_roehre(an); }
    /// Soll-Zahl freier Elektronen im Stromkreis (schaltet die Elektroden ein, falls noetig): fehlende Elektronen kommen mit 0,5 eV aus der
    /// Kathode, ueberzaehlige werden an der Anode abgefuehrt. Mehr Elektronen = mehr Strom und mehr Licht. Rueckgabe: neu eingespeiste Elektronen.
    pub fn roehre_elektronen(&mut self, n: u32) -> u32 {
        if !self.welt.roehre { self.welt.setze_roehre(true); }
        self.welt.setze_elektronen_soll(n.min(2000) as usize) as u32
    }
    pub fn zeitfaktoren(&mut self, dt_fm: f64, zerfall_s_pro_schritt: f64) {
        self.welt.dt = dt_fm.clamp(1e-6, 20.0);
        self.welt.zerfall_s_pro_schritt = zerfall_s_pro_schritt.clamp(0.0, 1e18);
    }
    pub fn kammer(&mut self, breite: f64, hoehe: f64) { self.welt.breite = breite.max(1.0); self.welt.hoehe = hoehe.max(1.0); }
    pub fn leeren(&mut self) { self.welt.leeren(); self.puffer.clear(); self.quark = None; }
    pub fn startwert(&mut self, s: u64) { self.welt.setze_startwert(s); }
    pub fn schalte(&mut self, name: &str, an: bool) -> bool { self.welt.regelwerk.schalte(name, an) }
    pub fn szene_laden(&mut self, id: &str) -> String {
        self.puffer.clear();
        self.quark = None;
        match szenen::lade(&mut self.welt, id) {
            Ok(typ) => {
                self.szene = id.to_string();
                self.szene_typ = typ;
                if typ == "quark" { self.quark = Some(QuarkSim::neu(teilchen::id("p"), self.welt.start)); }
                self.exportiere();
                format!("{{\"ok\":true,\"typ\":{},\"koerper\":{},\"kammer\":[{},{}],\"dt\":{},\"zerfall_s_pro_schritt\":{},\"b_feld\":{},\"temperatur_kev\":{},\"verstaerkung\":{},\"spannung\":{}}}",
                    jstr(typ), self.welt.koerper.len(), jnum(self.welt.breite), jnum(self.welt.hoehe), jnum(self.welt.dt), jnum(self.welt.zerfall_s_pro_schritt), jnum(self.welt.b_feld), jnum(self.welt.temperatur_kev), jnum(self.welt.verstaerkung), jnum(self.welt.spannung))
            }
            Err(e) => format!("{{\"ok\":false,\"fehler\":{}}}", jstr(&e)),
        }
    }

    // ---------- Abfragen ----------
    pub fn katalog_json(&mut self) -> String { self.katalog.get_or_insert_with(teilchen::katalog_json).clone() }
    pub fn nuklid_json(&self, z: i32, n: i32) -> String { nuklide::steckbrief_json(z, n) }
    pub fn karte_json(&mut self) -> String { self.karte.get_or_insert_with(nuklide::karte_json).clone() }
    pub fn vorschau_json(&self, a: Art, b: Art, ecm: f64) -> String { reaktion::vorschau_json(a, b, ecm) }
    pub fn huelle_json(&self, z: i32, n: i32, ne: i32) -> String { atom::huelle_json(z, n, ne) }
    pub fn orbital_json(&self, z: i32, n: i32, l: i32, m: i32, anzahl: usize, seed: u64) -> String { atom::orbitale_json(z, n, l, m, anzahl, seed) }
    pub fn bilanz_json(&self) -> String { self.welt.bilanz_json() }
    /// Einstellungen der Kammer (damit die Oberflaeche ihre Regler nach einer Szene angleichen kann)
    pub fn zustand_json(&self) -> String {
        let w = &self.welt;
        format!("{{\"breite\":{},\"hoehe\":{},\"dt_fm\":{},\"zerfall_s_pro_schritt\":{},\"temperatur_kev\":{},\"thermisch\":{},\"b_feld\":{},\"verstaerkung\":{},\"w_sichtbar\":{},\"kraefte\":{},\"wand\":{},\"reflektor\":{},\"spannung\":{},\"roehre\":{},\"strom\":{},\"strom_a\":{},\"neutralisiert\":{},\"elektronen_soll\":{}}}",
            jnum(w.breite), jnum(w.hoehe), jnum(w.dt), jnum(w.zerfall_s_pro_schritt), jnum(w.temperatur_kev), w.thermisch, jnum(w.b_feld), jnum(w.verstaerkung), w.w_sichtbar, w.kraefte, w.wand_fest, w.reflektor, jnum(w.spannung), w.roehre, w.strom_zaehler, jnum(w.strom_ampere()), w.neutralisiert, w.elektronen_soll)
    }
    pub fn szenen_json(&self) -> String { szenen::liste_json() }
    pub fn fuehrung_json(&self, id: &str) -> String { szenen::fuehrung_json(id) }
    pub fn bindungskurve_json(&self) -> String { szenen::bindungskurve_json() }
    pub fn kettenreaktion_json(&self) -> String { self.welt.kettenreaktion_json() }
    pub fn prozesse_json(&self) -> String { self.welt.regelwerk.json() }
    pub fn element_json(&self, z: i32) -> String {
        format!("{{\"z\":{},\"symbol\":{},\"name\":{}}}", z, jstr(nuklide::symbol(z)), jstr(nuklide::elementname(z)))
    }

    // ---------- Quark-Innenleben ----------
    pub fn quark_neu(&mut self, hadron_id: u16) -> String {
        self.quark = Some(QuarkSim::neu(hadron_id, self.welt.start));
        self.quark_json()
    }
    pub fn quark_gluon(&mut self) -> String { if let Some(q) = self.quark.as_mut() { q.gluon(); } self.quark_json() }
    pub fn quark_ziehe(&mut self, index: usize, dx: f64) -> String { if let Some(q) = self.quark.as_mut() { q.ziehe(index, dx); } self.quark_json() }
    pub fn quark_json(&self) -> String { match &self.quark { Some(q) => q.json(), None => "{\"fehler\":\"kein Hadron geladen\"}".to_string() } }
}
