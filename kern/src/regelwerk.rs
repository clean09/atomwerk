//! Regelwerk: Prozesse sind Eintraege hinter einem Trait. Neuer Prozess = neue Datei in
//! `prozesse/` plus eine Zeile in `Regelwerk::standard()`.
use crate::koerper::*;
use crate::typen::*;
use crate::zerfall::Kin;

/// Ein moeglicher Ausgang eines Prozesses
#[derive(Clone, Debug)]
pub struct Kandidat {
    pub prozess: &'static str,
    /// Ereignisart fuer die Anzeige, z. B. "Zerfall", "Fusion"
    pub art: &'static str,
    /// einzeln: relative Verzweigung; Paar: Wirkungsquerschnitt in fm^2
    pub gewicht: f64,
    /// freigesetzte Energie nach Massendifferenz (Grundzustaende), MeV
    pub q: f64,
    pub produkte: Vec<Produkt>,
    pub kin: Kin,
    pub austausch: Option<String>,
    pub herkunft: Herkunft,
    /// elastische Streuung: gleiche Koerper, nur neue Richtung
    pub elastisch: bool,
    /// Hinweis fuer die Vorschau
    pub hinweis: String,
}
impl Kandidat {
    pub fn neu(prozess: &'static str, art: &'static str, gewicht: f64, q: f64, produkte: Vec<Produkt>, herkunft: Herkunft) -> Kandidat {
        Kandidat { prozess, art, gewicht, q, produkte, kin: Kin::Phase, austausch: None, herkunft, elastisch: false, hinweis: String::new() }
    }
}

pub struct Kontext {
    pub verstaerkung: f64,
    /// Gasentladungsroehre: Elektroden aktiv (Volumenrekombination wird unterdrueckt)
    pub roehre: bool,
}

pub trait Prozess {
    fn name(&self) -> &'static str;
    fn beschreibung(&self) -> &'static str;
    fn herkunft(&self) -> Herkunft;
    /// Spontaner Ausgang fuer einen einzelnen Koerper (Zerfallsuhr abgelaufen)
    fn einzeln(&self, _k: &Koerper, _ctx: &Kontext, _rng: &mut Zufall) -> Vec<Kandidat> { Vec::new() }
    /// Ausgaenge beim Zusammentreffen zweier Koerper; `ecm` = kinetische Energie im Schwerpunktsystem
    /// plus Coulomb-Energie (Energie ab Unendlich), Gewichte als Wirkungsquerschnitt in fm^2
    fn paar(&self, _a: &Koerper, _b: &Koerper, _ecm: f64, _ctx: &Kontext, _rng: &mut Zufall) -> Vec<Kandidat> { Vec::new() }
}

pub struct Regelwerk {
    pub liste: Vec<(Box<dyn Prozess>, bool)>,
}
impl Regelwerk {
    pub fn leer() -> Regelwerk { Regelwerk { liste: Vec::new() } }
    pub fn registriere(&mut self, p: Box<dyn Prozess>) { self.liste.push((p, true)); }
    /// Hier steht die Registrierung aller Prozesse: eine Zeile je Prozess.
    pub fn standard() -> Regelwerk {
        use crate::prozesse::*;
        let mut r = Regelwerk::leer();
        r.registriere(Box::new(kernzerfall::Kernzerfall));
        r.registriere(Box::new(abregung::Abregung));
        r.registriere(Box::new(teilchenzerfall::Teilchenzerfall));
        r.registriere(Box::new(fusion::Fusion));
        r.registriere(Box::new(photo::Photodesintegration));
        r.registriere(Box::new(photo::Paarbildung));
        r.registriere(Box::new(photo::BreitWheeler));
        r.registriere(Box::new(photo::Compton));
        r.registriere(Box::new(photo::Photoeffekt));
        r.registriere(Box::new(annihilation::Annihilation));
        r.registriere(Box::new(rekombination::Rekombination));
        r.registriere(Box::new(licht::Absorption));
        r.registriere(Box::new(licht::Emission));
        r.registriere(Box::new(licht::Stossanregung));
        r.registriere(Box::new(licht::Stossionisation));
        r.registriere(Box::new(licht::Stossabregung));
        r.registriere(Box::new(licht::Penning));
        r.registriere(Box::new(licht::Stossuebertrag));
        r.registriere(Box::new(elastisch::Elastisch));
        r
    }
    pub fn schalte(&mut self, name: &str, an: bool) -> bool {
        for (p, a) in self.liste.iter_mut() {
            if p.name() == name { *a = an; return true; }
        }
        false
    }
    pub fn ist_an(&self, name: &str) -> bool { self.liste.iter().any(|(p, a)| *a && p.name() == name) }
    pub fn einzeln(&self, k: &Koerper, ctx: &Kontext, rng: &mut Zufall) -> Vec<Kandidat> {
        let mut v = Vec::new();
        for (p, an) in &self.liste { if *an { v.extend(p.einzeln(k, ctx, rng)); } }
        v
    }
    pub fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, ctx: &Kontext, rng: &mut Zufall) -> Vec<Kandidat> {
        let mut v = Vec::new();
        for (p, an) in &self.liste { if *an { v.extend(p.paar(a, b, ecm, ctx, rng)); } }
        v
    }
    pub fn json(&self) -> String {
        let t: Vec<String> = self.liste.iter().map(|(p, a)| format!("{{\"name\":{},\"beschreibung\":{},\"herkunft\":{},\"an\":{}}}", jstr(p.name()), jstr(p.beschreibung()), p.herkunft().json(), a)).collect();
        jarr(&t)
    }
}
