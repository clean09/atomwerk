//! Innenleben eines Hadrons: Valenzquarks mit Farbe, Gluonenaustausch, Saitenmodell (Confinement).
use crate::teilchen;
use crate::typen::*;

#[derive(Clone, Debug)]
pub struct Q {
    /// Kleinbuchstabe = Quark, Grossbuchstabe = Antiquark
    pub flavor: char,
    /// Farbe (Quark) bzw. Antifarbe (Antiquark): 0 rot, 1 gruen, 2 blau
    pub farbe: u8,
    pub pos: f64,
}
#[derive(Clone, Debug)]
pub struct Fragment { pub name: String, pub inhalt: String, pub farbneutral: bool, pub masse: f64, pub ekin: f64 }

pub struct QuarkSim {
    pub hadron: u16,
    pub kern: Vec<Q>,
    pub gezogen: Option<Q>,
    pub fertig: Vec<Fragment>,
    pub log: Vec<String>,
    pub energie_saite: f64,
    pub rng: Zufall,
    /// Gesamtenergie der Anfangsmasse + hineingesteckte Arbeit (MeV)
    pub energie_gesamt: f64,
}

const FARBEN: [&str; 3] = ["rot", "gruen", "blau"];
fn konst_masse(f: char) -> f64 { match f.to_ascii_lowercase() { 'u' | 'd' => 330.0, 's' => 500.0, 'c' => 1500.0, 'b' => 4700.0, _ => 170000.0 } }

impl QuarkSim {
    pub fn neu(hadron_id: u16, seed: u64) -> QuarkSim {
        let t = teilchen::get(hadron_id);
        let mut rng = Zufall::neu(seed);
        let n = t.quarks.chars().count();
        let mut farben: Vec<u8> = vec![0, 1, 2];
        for i in (1..3).rev() { let j = (rng.gleich() * (i + 1) as f64) as usize; farben.swap(i, j.min(i)); }
        let c0 = (rng.gleich() * 3.0) as u8 % 3;
        let kern: Vec<Q> = t.quarks.chars().enumerate().map(|(i, f)| Q {
            flavor: f,
            farbe: if n == 3 { farben[i] } else { c0 },
            pos: if n == 3 { (i as f64 - 1.0) * 0.4 } else { (i as f64 - 0.5) * 0.6 },
        }).collect();
        QuarkSim { hadron: hadron_id, kern, gezogen: None, fertig: vec![], log: vec![format!("{} aus {} Valenzquarks: Farbladungen verteilt", t.symbol, n)], energie_saite: 0.0, rng, energie_gesamt: t.masse }
    }
    fn alle(&self) -> Vec<&Q> { self.kern.iter().chain(self.gezogen.iter()).collect() }
    /// Farbneutral? Meson: Farbe == Antifarbe, Baryon: alle drei verschieden
    pub fn farbneutral_haufen(q: &[&Q]) -> bool {
        let quarks: Vec<&&Q> = q.iter().filter(|x| x.flavor.is_ascii_lowercase()).collect();
        let anti: Vec<&&Q> = q.iter().filter(|x| x.flavor.is_ascii_uppercase()).collect();
        match (quarks.len(), anti.len()) {
            (1, 1) => quarks[0].farbe == anti[0].farbe,
            (3, 0) | (0, 3) => { let mut f: Vec<u8> = q.iter().map(|x| x.farbe).collect(); f.sort(); f == vec![0, 1, 2] }
            _ => false,
        }
    }
    pub fn farbneutral(&self) -> bool {
        // gezogenes Quark mit dem Rest zusammen betrachten (Gesamtfarbe der Saite bleibt neutral)
        Self::farbneutral_haufen(&self.alle())
    }
    /// Gluonenaustausch: zwei Quarks tauschen ihre Farbe (Gluon traegt Farbe und Antifarbe)
    pub fn gluon(&mut self) {
        let n = self.kern.len() + self.gezogen.is_some() as usize;
        if n < 2 { return; }
        let i = (self.rng.gleich() * n as f64) as usize % n;
        let mut j = (self.rng.gleich() * (n - 1) as f64) as usize % (n - 1);
        if j >= i { j += 1; }
        let (fi, fj) = (self.farbe_von(i), self.farbe_von(j));
        if fi == fj && n == 3 { return; }
        // Meson: beide Teilchen bekommen dieselbe neue Farbe, Baryon: Farben tauschen
        if n == 2 {
            let neu = (fi + 1 + (self.rng.gleich() * 2.0) as u8) % 3;
            self.setze_farbe(i, neu); self.setze_farbe(j, neu);
            self.log.push(format!("Gluon ({} {}-quer) getauscht: beide jetzt {}", FARBEN[fi as usize], FARBEN[fi as usize], FARBEN[neu as usize]));
        } else {
            self.setze_farbe(i, fj); self.setze_farbe(j, fi);
            self.log.push(format!("Gluon ({} / anti-{}) getauscht: Farben von Quark {} und {} vertauscht", FARBEN[fi as usize], FARBEN[fj as usize], i, j));
        }
    }
    fn farbe_von(&self, i: usize) -> u8 { if i < self.kern.len() { self.kern[i].farbe } else { self.gezogen.as_ref().unwrap().farbe } }
    fn setze_farbe(&mut self, i: usize, f: u8) { if i < self.kern.len() { self.kern[i].farbe = f } else { self.gezogen.as_mut().unwrap().farbe = f } }

    /// Zieht Quark `index` (aus dem Kern) um `dx` fm weiter heraus. Die Saite (lineares Potential)
    /// speichert sigma*Laenge; reisst sie, entsteht ein Quark-Antiquark-Paar.
    pub fn ziehe(&mut self, index: usize, dx: f64) {
        if self.gezogen.is_none() {
            if index >= self.kern.len() || self.kern.len() < 2 { return; }
            let q = self.kern.remove(index);
            self.log.push(format!("Quark {} wird herausgezogen", q.flavor));
            self.gezogen = Some(q);
        }
        let schwerpunkt: f64 = self.kern.iter().map(|q| q.pos).sum::<f64>() / self.kern.len() as f64;
        let g = self.gezogen.as_mut().unwrap();
        g.pos += if g.pos >= schwerpunkt { dx.abs() } else { -dx.abs() };
        let laenge = (g.pos - schwerpunkt).abs();
        self.energie_saite = SIGMA_SAITE * laenge;
        // Bruchbedingung: gespeicherte Energie reicht fuer ein Paar (2 * Konstituentenmasse)
        loop {
            let schwelle = 2.0 * 330.0;
            if self.energie_saite < schwelle { break; }
            let p_bruch = 1.0 - (-(self.energie_saite - schwelle) / 150.0).exp();
            if self.rng.gleich() > p_bruch.max(0.3) { break; }
            if !self.bruch() { break; }
        }
    }
    fn bruch(&mut self) -> bool {
        let g = match self.gezogen.clone() { Some(g) => g, None => return false };
        for _ in 0..20 {
            let fl = ['u', 'd', 's'][self.rng.wahl(&[0.45, 0.45, 0.10])];
            // Meson aus gezogenem Quark und neuem Antiquark (und umgekehrt fuer Antiquarks)
            let (neu_anti, neu_q) = if g.flavor.is_ascii_lowercase() {
                (Q { flavor: fl.to_ascii_uppercase(), farbe: g.farbe, pos: g.pos }, Q { flavor: fl, farbe: g.farbe, pos: g.pos })
            } else {
                (Q { flavor: fl, farbe: g.farbe, pos: g.pos }, Q { flavor: fl.to_ascii_uppercase(), farbe: g.farbe, pos: g.pos })
            };
            let meson_inh: String = [g.flavor, neu_anti.flavor].iter().collect();
            let rest_inh: String = self.kern.iter().map(|q| q.flavor).chain(std::iter::once(neu_q.flavor)).collect();
            let (m1, m2) = (teilchen::hadron_nach_inhalt(&meson_inh), teilchen::hadron_nach_inhalt(&rest_inh));
            let (h1, h2) = match (m1, m2) { (Some(a), Some(b)) => (a, b), _ => continue };
            let ekin = self.energie_gesamt + self.energie_saite - h1.masse - h2.masse;
            if ekin < 0.0 { continue; }
            // Pro Fragment die Haelfte (Impulsbilanz im Ruhesystem vereinfacht)
            self.fertig.push(Fragment { name: h1.symbol.clone(), inhalt: meson_inh.clone(), farbneutral: Self::farbneutral_haufen(&[&g, &neu_anti]), masse: h1.masse, ekin: ekin / 2.0 });
            self.log.push(format!("Saite reisst bei {:.0} MeV gespeicherter Energie: Paar {}{} entsteht -> Meson {} fliegt weg", self.energie_saite, neu_q.flavor, neu_anti.flavor, h1.symbol));
            self.energie_gesamt = h2.masse + ekin / 2.0; // verbleibender Haufen samt Rueckstoss
            let mut neu_kern = self.kern.clone();
            neu_kern.push(Q { pos: neu_kern.iter().map(|q| q.pos).sum::<f64>() / neu_kern.len() as f64, ..neu_q });
            self.kern = neu_kern;
            self.gezogen = None;
            self.hadron = h2.id;
            self.energie_saite = 0.0;
            let n = self.kern.len();
            for (i, q) in self.kern.iter_mut().enumerate() { q.pos = (i as f64 - (n as f64 - 1.0) / 2.0) * if n == 3 { 0.4 } else { 0.6 }; }
            self.energie_gesamt = h2.masse;
            return true;
        }
        false
    }
    pub fn json(&self) -> String {
        let q = |x: &Q, i: i32| format!("{{\"index\":{},\"flavor\":{},\"antiquark\":{},\"farbe\":{},\"pos_fm\":{}}}", i, jstr(&x.flavor.to_ascii_lowercase().to_string()), x.flavor.is_ascii_uppercase(), jstr(FARBEN[x.farbe as usize % 3]), jnum(x.pos));
        let mut qs: Vec<String> = self.kern.iter().enumerate().map(|(i, x)| q(x, i as i32)).collect();
        if let Some(g) = &self.gezogen { qs.push(q(g, -1)); }
        let fr: Vec<String> = self.fertig.iter().map(|f| format!("{{\"name\":{},\"quarkinhalt\":{},\"farbneutral\":{},\"masse\":{},\"ekin\":{}}}", jstr(&f.name), jstr(&f.inhalt), f.farbneutral, jnum(f.masse), jnum(f.ekin))).collect();
        let (mut q3, mut b3) = (0i32, 0i32);
        for x in self.alle().iter().chain(self.fertig.iter().map(|_| &&Q { flavor: 'x', farbe: 0, pos: 0.0 }).take(0)) { q3 += quark_q3(x.flavor); b3 += if x.flavor.is_ascii_lowercase() { 1 } else { -1 }; }
        for f in &self.fertig { for c in f.inhalt.chars() { q3 += quark_q3(c); b3 += if c.is_ascii_lowercase() { 1 } else { -1 }; } }
        let h = teilchen::get(self.hadron);
        let log: Vec<String> = self.log.iter().map(|s| jstr(s)).collect();
        format!("{{\"hadron\":{},\"quarks\":{},\"saite_energie_mev\":{},\"sigma_mev_pro_fm\":{},\"farbneutral\":{},\"fragmente\":{},\"ladung_gesamt\":{},\"baryonenzahl_gesamt\":{},\"herkunft\":{},\"protokoll\":{}}}",
            jstr(&h.symbol), jarr(&qs), jnum(self.energie_saite), jnum(SIGMA_SAITE), self.farbneutral(), jarr(&fr), jnum(q3 as f64 / 3.0), jnum(b3 as f64 / 3.0),
            Herkunft::Modell("lineares Saitenpotential sigma = 0,9 GeV/fm, Lund-artiger Bruch").json(), jarr(&log))
    }
}
fn quark_q3(c: char) -> i32 {
    let q = match c.to_ascii_lowercase() { 'u' | 'c' | 't' => 2, 'x' => 0, _ => -1 };
    if c.is_ascii_uppercase() { -q } else { q }
}
