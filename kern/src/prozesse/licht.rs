//! Licht und Atomniveaus: Absorption, spontane Emission, Stossanregung (siehe `niveaus`).
use crate::koerper::*;
use crate::niveaus;
use crate::regelwerk::*;
use crate::typen::*;
use crate::zerfall::Kin;
use std::f64::consts::PI;

fn atom_von<'a>(a: &'a Koerper, b: &'a Koerper, gast: Art) -> Option<(&'a Koerper, i32, i32)> {
    let k = if b.art == gast { a } else if a.art == gast { b } else { return None };
    match k.art {
        Art::Kern { z, n } if k.anregung <= 0.0 && niveaus::hat_niveaus(z, k.elektronen) => Some((k, z, n)),
        _ => None,
    }
}

/// gamma + Atom -> angeregtes Atom (Resonanz mit verbreitertem Fenster)
pub struct Absorption;
impl Prozess for Absorption {
    fn name(&self) -> &'static str { "absorption" }
    fn beschreibung(&self) -> &'static str { "Photon wird von einem Atom verschluckt, wenn seine Energie im Schwerpunktsystem zu einem Uebergang nach oben passt (Fenster ±0,03 eV, Wirkradius 30 fm)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Niveaus: Bohr (H-artig, n<=6) bzw. Messwert NIST; Linienbreite und Wirkradius sind Darstellungstricks") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let (k, z, n) = match atom_von(a, b, Art::aus_key("gamma")) { Some(x) => x, None => return vec![] };
        let ne = k.elektronen;
        let e_ev = ecm * 1e6;
        let mut v = Vec::new();
        for ziel in niveaus::obere_stufen(z, ne, k.atom_n) {
            if !niveaus::linie_erlaubt(z, ne, k.atom_n, ziel) { continue; }
            let de = niveaus::uebergang_ev(z, n, ne, k.atom_n, ziel);
            if (e_ev - de).abs() <= niveaus::LINIENBREITE_EV {
                let sigma = PI * niveaus::WIRKRADIUS_FM * niveaus::WIRKRADIUS_FM;
                let mut c = Kandidat::neu("absorption", "Absorption", sigma, 0.0, vec![k.produkt().mit_atom(ziel)], niveaus::herkunft(z, ne));
                c.austausch = Some("Photon".into());
                c.hinweis = format!("Uebergang {} eV", dez(de, 3));
                v.push(c);
            }
        }
        v
    }
}

/// angeregtes Atom -> Atom (tiefer) + gamma, exponentiell mit Zerfallsuhr
pub struct Emission;
impl Prozess for Emission {
    fn name(&self) -> &'static str { "emission" }
    fn beschreibung(&self) -> &'static str { "angeregtes Atom sendet ein Photon der Differenzenergie aus; Lebensdauer und Verzweigung aus Einstein-A (NIST ASD) fuer Wasserstoff, Helium, Neon, Argon und Quecksilber (auch die sichtbaren Hg-Linien 404,66 bis 579,07 nm) bzw. gemessener Lebensdauer (Natrium)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Einstein-A ueber l gemittelt (statistische Besetzung), ohne Feinstruktur; metastabiles 2s vernachlaessigt") }
    fn einzeln(&self, k: &Koerper, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let (z, n) = match k.art { Art::Kern { z, n } if k.anregung <= 0.0 && k.atom_n > 0 && niveaus::hat_niveaus(z, k.elektronen) => (z, n), _ => return vec![] };
        let ne = k.elektronen;
        niveaus::aeste(z, ne, k.atom_n).into_iter().map(|(ziel, rate)| {
            let de = niveaus::uebergang_ev(z, n, ne, ziel, k.atom_n); // frei werdende Energie (positiv)
            let mut c = Kandidat::neu("emission", "Emission", rate, de * 1e-6, vec![k.produkt().mit_atom(ziel), Produkt::teil("gamma")], niveaus::herkunft(z, ne));
            c.austausch = Some("Photon".into());
            c.hinweis = format!("Uebergang {} eV", dez(de, 3));
            c
        }).collect()
    }
}

/// e- + Atom -> e- + angeregtes Atom (Stossanregung, Franck-Hertz)
pub struct Stossanregung;
impl Prozess for Stossanregung {
    fn name(&self) -> &'static str { "stossanregung" }
    fn beschreibung(&self) -> &'static str { "Elektron regt ein Atom an und verliert genau die Uebergangsenergie, sobald seine Schwerpunktsenergie die Schwelle erreicht (konstanter Querschnitt, Wirkradius 30 fm; zwischen angeregten Niveaus dipolerlaubter Uebergaenge 6-fach groesser)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("konstanter Querschnitt ueber der Schwelle (0,4 pi r^2, Darstellungstrick; Stufenanregung dipolerlaubt 6-fach, Modell), Schwellen aus den Niveaus") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let (k, z, n) = match atom_von(a, b, Art::aus_key("e-")) { Some(x) => x, None => return vec![] };
        let (el_ok, ne) = (a.art == Art::aus_key("e-") || b.art == Art::aus_key("e-"), k.elektronen);
        if !el_ok { return vec![]; }
        let e_ev = ecm * 1e6;
        let mut v = Vec::new();
        for ziel in niveaus::obere_stufen(z, ne, k.atom_n) {
            let de = niveaus::uebergang_ev(z, n, ne, k.atom_n, ziel);
            if e_ev >= de {
                // Stufenanregung zwischen angeregten Niveaus einer Tabelle: dipolerlaubt = grosser Querschnitt (Modell, siehe STUFEN_FAKTOR)
                let stufe = if k.atom_n > 0 && !niveaus::ist_h_artig(z, ne) && niveaus::linie_erlaubt(z, ne, k.atom_n, ziel) { niveaus::STUFEN_FAKTOR } else { 1.0 };
                let sigma = stufe * niveaus::STOSS_FAKTOR * PI * niveaus::WIRKRADIUS_FM * niveaus::WIRKRADIUS_FM * niveaus::stoss_gewicht(z, ne, k.atom_n, ziel);
                if sigma <= 0.0 { continue; }
                let mut c = Kandidat::neu("stossanregung", "Stossanregung", sigma, -de * 1e-6, vec![k.produkt().mit_atom(ziel), Produkt::teil("e-")], niveaus::herkunft(z, ne));
                c.austausch = Some("Photon (virtuell)".into());
                c.hinweis = format!("Schwelle {} eV", dez(de, 3));
                v.push(c);
            }
        }
        v
    }
}

/// e- + Atom -> Ion + e- + e- (Stossionisation). Schwelle = Ionisierungsenergie des Atoms in seinem Zustand, aus den
/// Ruhemassen berechnet (Energie exakt). Die Energie ueber der Schwelle verteilt sich nach Phasenraum auf Ion und beide Elektronen.
pub struct Stossionisation;
impl Prozess for Stossionisation {
    fn name(&self) -> &'static str { "stossionisation" }
    fn beschreibung(&self) -> &'static str { "Elektron schlaegt ein Huellenelektron heraus: e- + Atom -> Ion + 2 e-, ab der Ionisierungsenergie (Querschnitt Lotz-Form, Spitze 0,5 pi r^2 bei etwa e mal Schwelle)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Ionisierungsenergien Messwert (NIST); Querschnitt ~ ln(E/I)/E (Lotz-Form) auf Spitzenwert 0,5 pi (30 fm)^2 normiert (Darstellungstrick)") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let (k, z, n) = match atom_von(a, b, Art::aus_key("e-")) { Some(x) => x, None => return vec![] };
        let ne = k.elektronen;
        if ne < 1 { return vec![]; }
        let aus = Produkt::kern_e(z, n, ne - 1);
        let schwelle = (aus.masse() + M_E - k.masse()) * 1e6; // eV, aus den Massen
        let e_ev = ecm * 1e6;
        if schwelle <= 0.0 || e_ev <= schwelle * (1.0 + 1e-9) { return vec![]; }
        let sigma = niveaus::IONISATION_FAKTOR * PI * niveaus::WIRKRADIUS_FM * niveaus::WIRKRADIUS_FM * std::f64::consts::E * (schwelle / e_ev) * (e_ev / schwelle).ln();
        let mut c = Kandidat::neu("stossionisation", "Stossionisation", sigma, -schwelle * 1e-6, vec![aus, Produkt::teil("e-"), Produkt::teil("e-")], niveaus::herkunft(z, ne));
        c.austausch = Some("Photon (virtuell)".into());
        c.hinweis = format!("Schwelle {} eV", dez(schwelle, 3));
        vec![c]
    }
}

/// e- + metastabiles Atom -> Atom (Grundzustand) + e- (superelastischer Stoss): das Elektron nimmt die Anregungsenergie auf
pub struct Stossabregung;
impl Prozess for Stossabregung {
    fn name(&self) -> &'static str { "stossabregung" }
    fn beschreibung(&self) -> &'static str { "Metastable Niveaus (Ne 1s5/1s3, He 2 3S/2 1S, Ar 1s5/1s3) zerfallen nicht strahlend; ein Elektron kann sie im Stoss abregen und bekommt die Anregungsenergie (superelastischer Stoss, konstanter Querschnitt)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("konstanter Querschnitt 0,2 pi r^2 (Darstellungstrick); Abregung nur in den Grundzustand") }
    fn paar(&self, a: &Koerper, b: &Koerper, _ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let (k, z, n) = match atom_von(a, b, Art::aus_key("e-")) { Some(x) => x, None => return vec![] };
        let ne = k.elektronen;
        if !niveaus::ist_metastabil(z, ne, k.atom_n) { return vec![]; }
        let de = niveaus::uebergang_ev(z, n, ne, 0, k.atom_n);
        let sigma = niveaus::ABREGUNG_FAKTOR * PI * niveaus::WIRKRADIUS_FM * niveaus::WIRKRADIUS_FM;
        let mut c = Kandidat::neu("stossabregung", "Stossabregung", sigma, de * 1e-6, vec![k.produkt().mit_atom(0), Produkt::teil("e-")], niveaus::herkunft(z, ne));
        c.austausch = Some("Photon (virtuell)".into());
        c.hinweis = format!("Energie frei {} eV", dez(de, 3));
        vec![c]
    }
}

/// Metastables Atom (Ne 1s5/1s3, He 2 3S/2 1S, ...) + neutrales Atom im Grundzustand -> Atom (Grundzustand) + Ion + e- (Penning-Ionisation).
/// Moeglich, wenn die Anregungsenergie des Metastabilen groesser ist als die Ionisierungsenergie des Partners (z. B. Ne 1s5 16,62 eV >
/// Ar 15,76 eV). Die Energie bleibt exakt: der Ueberschuss steckt in den Ruhemassen und geht als kinetische Energie an das Elektron;
/// Atom und Ion fliegen mit gleicher Geschwindigkeit davon (Rueckstoss ohne Relativimpuls, Modell, siehe `Kin::Penning`).
pub struct Penning;
impl Prozess for Penning {
    fn name(&self) -> &'static str { "penning" }
    fn beschreibung(&self) -> &'static str { "Metastables Atom + Atom im Grundzustand -> Atom + Ion + e-, wenn die Anregungsenergie die Ionisierungsenergie des Partners uebersteigt (Ne 1s5/1s3 + Ar, He 2 3S/2 1S + Ar); der Ueberschuss geht als kinetische Energie an das Elektron (Kontaktradius = Wirkradius 30 fm, Querschnitt 1,0 pi r^2)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Energien: Messwerte (NIST ASD); Querschnitt konstant (1,0 pi r^2) und Kontaktradius 30 fm sind Darstellungstricks; Rueckstoss gemeinsam fuer Atom und Ion") }
    fn paar(&self, a: &Koerper, b: &Koerper, _ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let mut v = Vec::new();
        for (d, p) in [(a, b), (b, a)] {
            let (dz, pz, pn) = match (d.art, p.art) { (Art::Kern { z: dz, .. }, Art::Kern { z: pz, n: pn }) => (dz, pz, pn), _ => continue };
            if d.anregung > 0.0 || p.anregung > 0.0 || d.elektronen != dz || p.elektronen != pz || pz < 1 || p.atom_n != 0 { continue; }
            if !niveaus::hat_niveaus(dz, d.elektronen) || !niveaus::ist_metastabil(dz, d.elektronen, d.atom_n) { continue; }
            let (grund, ion) = (d.produkt().mit_atom(0), Produkt::kern_e(pz, pn, pz - 1));
            let q = d.masse() + p.masse() - grund.masse() - ion.masse() - M_E; // MeV
            if q <= 1e-15 { continue; } // Anregungsenergie reicht nicht zur Ionisation des Partners
            let sigma = niveaus::PENNING_FAKTOR * PI * niveaus::WIRKRADIUS_FM * niveaus::WIRKRADIUS_FM;
            let mut c = Kandidat::neu("penning", "Penning-Ionisation", sigma, q, vec![grund, ion, Produkt::teil("e-")], niveaus::herkunft(dz, d.elektronen));
            c.kin = Kin::Penning;
            c.austausch = Some("Elektronenaustausch".into());
            c.hinweis = format!("Elektron bekommt {} eV", dez(q * 1e6, 2));
            v.push(c);
        }
        v
    }
}

/// Metastables Atom + Atom eines anderen Elements im Grundzustand -> Atom (Grundzustand) + angeregtes Atom (resonanter
/// Energieuebertrag, Prinzip des Helium-Neon-Lasers): He 2 3S (19,820 eV) -> Ne 2s2 (19,780 eV), He 2 1S (20,616 eV) -> Ne 3s2
/// (20,663 eV). Zielniveaus nur im Fenster `UEBERTRAG_FENSTER_EV` um die Spenderenergie. Energie exakt: die Energieluecke steckt in den
/// Ruhemassen; ist sie positiv, geht der Rest als Bewegungsenergie an beide Atome, ist sie negativ (He 2 1S -> Ne 3s2: 0,047 eV fehlen),
/// muss die Bewegungsenergie im Schwerpunktsystem sie aufbringen, sonst findet der Uebertrag nicht statt.
pub struct Stossuebertrag;
impl Prozess for Stossuebertrag {
    fn name(&self) -> &'static str { "stossuebertrag" }
    fn beschreibung(&self) -> &'static str { "Metastables Atom + anderes Atom im Grundzustand -> Atom + angeregtes Atom, wenn ein Niveau des Partners fast gleich hoch liegt (Fenster ±0,1 eV): He 2 3S -> Ne 2s2, He 2 1S -> Ne 3s2 (Pumpprozess des Helium-Neon-Lasers). Ueberschuss wird Bewegungsenergie, ein Fehlbetrag muss aus der Bewegungsenergie kommen (Kontaktradius 80 fm, Querschnitt 1,0 pi r^2)" }
    fn herkunft(&self) -> Herkunft { Herkunft::Modell("Energien: Messwerte (NIST ASD, He I und Ne I); Querschnitt konstant (1,0 pi r^2), Resonanzfenster 0,1 eV und Kontaktradius 80 fm (die echten Metastabilen wandern Mikrosekunden lang zum Partner, im Bild ruhen sie) sind Darstellungstricks; Austausch zwischen gleichen Atomen weggelassen") }
    fn paar(&self, a: &Koerper, b: &Koerper, ecm: f64, _c: &Kontext, _r: &mut Zufall) -> Vec<Kandidat> {
        let mut v = Vec::new();
        for (d, p) in [(a, b), (b, a)] {
            let (dz, pz) = match (d.art, p.art) { (Art::Kern { z: dz, .. }, Art::Kern { z: pz, .. }) => (dz, pz), _ => continue };
            if d.anregung > 0.0 || p.anregung > 0.0 || p.atom_n != 0 { continue; }
            let grund = d.produkt().mit_atom(0);
            for (ziel, _) in niveaus::uebertrag_ziele(dz, d.elektronen, d.atom_n, pz, p.elektronen) {
                let neu = p.produkt().mit_atom(ziel);
                let q = d.masse() + p.masse() - grund.masse() - neu.masse(); // MeV, Energieluecke (exakt aus den Ruhemassen)
                if q < 0.0 && ecm + q <= 1e-15 { continue; } // Fehlbetrag: Bewegungsenergie reicht nicht
                let sigma = niveaus::UEBERTRAG_FAKTOR * PI * niveaus::UEBERTRAG_RADIUS_FM * niveaus::UEBERTRAG_RADIUS_FM;
                let mut c = Kandidat::neu("stossuebertrag", "Energieuebertrag", sigma, q, vec![grund, neu], niveaus::herkunft(dz, d.elektronen));
                c.austausch = Some("Photon (virtuell)".into());
                c.hinweis = if q >= 0.0 { format!("Energieluecke {} eV wird Bewegungsenergie", dez(q * 1e6, 3)) } else { format!("Fehlbetrag {} eV aus der Bewegungsenergie", dez(-q * 1e6, 3)) };
                v.push(c);
            }
        }
        v
    }
}
