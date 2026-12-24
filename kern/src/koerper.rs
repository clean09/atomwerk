//! Art eines Koerpers (Kern oder Teilchen), Produkte von Prozessen, Posten fuer die Erhaltungspruefung.
use crate::atom;
use crate::niveaus;
use crate::nuklide;
use crate::teilchen;
use crate::typen::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Art {
    /// Atomkern (auch p = (1,0), n = (0,1)), eventuell mit Elektronen als Ion/Atom
    Kern { z: i32, n: i32 },
    /// Elementarteilchen oder Hadron aus dem Katalog (ohne p, n)
    Teilchen(u16),
}
impl Art {
    /// Katalogteilchen -> Koerperart (Proton/Neutron werden zu Kernen)
    pub fn aus_id(id: u16) -> Art {
        let t = teilchen::get(id);
        match t.key.as_str() {
            "p" => Art::Kern { z: 1, n: 0 },
            "n" => Art::Kern { z: 0, n: 1 },
            _ => Art::Teilchen(id),
        }
    }
    pub fn aus_key(k: &str) -> Art { Art::aus_id(teilchen::id(k)) }
    pub fn name(&self) -> String {
        match self {
            Art::Kern { z, n } => nuklide::kurzname(*z, *n),
            Art::Teilchen(i) => teilchen::get(*i).symbol.clone(),
        }
    }
    pub fn ist_photon(&self) -> bool { *self == Art::aus_key("gamma") }
    pub fn ist_neutrino(&self) -> bool {
        matches!(self, Art::Teilchen(i) if { let t = teilchen::get(*i); t.klasse == teilchen::Klasse::Lepton && t.ladung3 == 0 })
    }
    pub fn ist_kern(&self) -> bool { matches!(self, Art::Kern { .. }) }
}

/// Ein erzeugter Koerper (noch ohne Ort und Impuls)
#[derive(Clone, Copy, Debug)]
pub struct Produkt {
    pub art: Art,
    pub anregung: f64,
    pub elektronen: i32,
    /// atomare Anregungsstufe (0 = Grundzustand, siehe `niveaus`)
    pub atom_n: i32,
}
impl Produkt {
    pub fn neu(art: Art) -> Produkt { Produkt { art, anregung: 0.0, elektronen: 0, atom_n: 0 } }
    pub fn kern(z: i32, n: i32) -> Produkt { Produkt::neu(Art::Kern { z, n }) }
    pub fn kern_e(z: i32, n: i32, ne: i32) -> Produkt { Produkt { art: Art::Kern { z, n }, anregung: 0.0, elektronen: ne, atom_n: 0 } }
    pub fn teil(key: &str) -> Produkt { Produkt::neu(Art::aus_key(key)) }
    pub fn mit_anregung(mut self, e: f64) -> Produkt { self.anregung = e; self }
    pub fn mit_atom(mut self, stufe: i32) -> Produkt { self.atom_n = stufe; self }
    pub fn masse(&self) -> f64 { masse_von_a(self.art, self.anregung, self.elektronen, self.atom_n) }
    pub fn ladung3(&self) -> i32 { ladung3_von(self.art, self.elektronen) }
    pub fn baryon3(&self) -> i32 { baryon3_von(self.art) }
    pub fn lepton(&self) -> [i32; 3] { lepton_von(self.art, self.elektronen) }
    pub fn posten(&self, v: V3) -> Posten {
        Posten { ladung3: self.ladung3(), baryon3: self.baryon3(), lepton: self.lepton(), v }
    }
    pub fn name(&self) -> String { name_von(self.art, self.anregung, self.elektronen, self.atom_n) }
}

/// Anzeigename: Kernname, `*` bei Kernanregung, Zusatz bei atomarer Anregung; H-Atome mit Elektron heissen ¹H (nicht p)
pub fn name_von(art: Art, anregung: f64, ne: i32, atom_n: i32) -> String {
    let mut s = match art {
        Art::Kern { z: 1, n: 0 } if ne >= 1 => "¹H".to_string(),
        _ => art.name(),
    };
    if anregung > 0.0 { s.push('*'); }
    if let Art::Kern { z, n } = art { s.push_str(&niveaus::namenszusatz(z, n, ne, atom_n)); }
    s
}

pub fn masse_von(art: Art, anregung: f64, ne: i32) -> f64 { masse_von_a(art, anregung, ne, 0) }
/// Ruhemasse mit atomarer Anregungsstufe (Anregungsenergie in die Masse gerechnet)
pub fn masse_von_a(art: Art, anregung: f64, ne: i32, atom_n: i32) -> f64 {
    match art {
        Art::Kern { z, n } => nuklide::masse_k(z, n) + anregung + ne as f64 * M_E - atom::huellenbindung(z, ne) + niveaus::anregung_ev(z, n, ne, atom_n) * 1e-6,
        Art::Teilchen(i) => teilchen::get(i).masse,
    }
}
pub fn ladung3_von(art: Art, ne: i32) -> i32 {
    match art {
        Art::Kern { z, .. } => 3 * (z - ne),
        Art::Teilchen(i) => teilchen::get(i).ladung3,
    }
}
pub fn baryon3_von(art: Art) -> i32 {
    match art {
        Art::Kern { z, n } => 3 * (z + n),
        Art::Teilchen(i) => teilchen::get(i).baryon3,
    }
}
/// Gebundene Elektronen zaehlen als Leptonen (L_e = Anzahl)
pub fn lepton_von(art: Art, ne: i32) -> [i32; 3] {
    match art {
        Art::Kern { .. } => [ne, 0, 0],
        Art::Teilchen(i) => teilchen::get(i).lepton,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Posten {
    pub ladung3: i32,
    pub baryon3: i32,
    pub lepton: [i32; 3],
    pub v: V3,
}

/// Ein Koerper in der Kammer
#[derive(Clone, Debug)]
pub struct Koerper {
    pub id: u32,
    pub art: Art,
    pub x: f64,
    pub y: f64,
    pub px: f64,
    pub py: f64,
    pub anregung: f64,
    pub elektronen: i32,
    /// atomare Anregungsstufe: 0 = Grundzustand; H-artig: Hauptquantenzahl n (2..6); Na/Hg: Index in der Niveau-Tabelle
    pub atom_n: i32,
    /// verbleibende Zerfallszeit in s (INFINITY = kein Zerfall)
    pub uhr: f64,
    /// > 0: virtuelles Teilchen mit dieser Masse (z. B. W im Betazerfall)
    pub virt: f64,
    /// Neutronengeneration (fuer die Kettenreaktions-Kennzahl)
    pub gen: u32,
    /// Ruhemasse (zwischengespeichert, MeV)
    pub m: f64,
    /// stammt aus einer Spaltung
    pub spalt: bool,
}
impl Koerper {
    pub fn masse(&self) -> f64 {
        if self.virt > 0.0 { self.virt } else { self.m }
    }
    pub fn energie(&self) -> f64 { (self.masse().powi(2) + self.px * self.px + self.py * self.py).sqrt() }
    pub fn v3(&self) -> V3 { V3 { e: self.energie(), x: self.px, y: self.py } }
    pub fn ladung3(&self) -> i32 { ladung3_von(self.art, self.elektronen) }
    pub fn ladung(&self) -> f64 { self.ladung3() as f64 / 3.0 }
    pub fn posten(&self) -> Posten {
        let mut p = Posten { ladung3: self.ladung3(), baryon3: baryon3_von(self.art), lepton: lepton_von(self.art, self.elektronen), v: self.v3() };
        if self.virt > 0.0 { p.lepton = [0; 3]; }
        p
    }
    pub fn vx(&self) -> f64 { self.px / self.energie() }
    pub fn vy(&self) -> f64 { self.py / self.energie() }
    pub fn radius_anzeige(&self) -> f64 {
        match self.art {
            Art::Kern { z, n } => nuklide::radius(z, n).0,
            Art::Teilchen(i) => match teilchen::get(i).klasse {
                teilchen::Klasse::Hadron => 0.85,
                _ => 0.3,
            },
        }
    }
    pub fn produkt(&self) -> Produkt { Produkt { art: self.art, anregung: self.anregung, elektronen: self.elektronen, atom_n: self.atom_n } }
    pub fn name(&self) -> String {
        let mut s = name_von(self.art, self.anregung, self.elektronen, self.atom_n);
        if self.virt > 0.0 { s.push_str("*(virtuell)"); }
        s
    }
}

/// Elektronen auf Kernprodukte verteilen: Tochter zuerst (bis Z), Rest an emittierte Kerne (bis jeweils Z)
pub fn verteile_elektronen(prod: &mut [Produkt], ne: i32) {
    let mut rest = ne;
    for p in prod.iter_mut() {
        if let Art::Kern { z, .. } = p.art {
            let k = rest.min(z).max(0);
            p.elektronen = k;
            rest -= k;
        }
    }
    // Uebrige Elektronen bleiben beim ersten Kern (negatives Ion)
    if rest > 0 { if let Some(p) = prod.iter_mut().find(|p| p.art.ist_kern()) { p.elektronen += rest; } }
}
