//! Radar (Stufe 3): monostatischer Rueckstreuquerschnitt (RCS, "Radarquerschnitt") von Koerpern aus Dreiecksfacetten.
//!
//! Zeitkonvention e^{+j w t}; einfallende Welle aus Richtung r (Radar -> Koerper laeuft in -r), Phase e^{+j k r·x}.
//! Alle Beitraege werden als komplexe Amplitude S (Einheit m²) kohaerent summiert, sigma = 4π/λ² · |S|².
//! Probe: ebene Platte senkrecht, S = A  ->  sigma = 4π A²/λ² (Lehrbuch).
//!
//! **Flaechen: Physikalische Optik (PO).** Strom J = 2 n × H_i auf beleuchteten Facetten (Modell: Tangentialebene,
//! gilt fuer Kruemmungsradien >> λ). Monostatisch: S = Γ · (n·r) · ∫ e^{j 2k r·x} dA. Das Integral ueber eine ebene
//! Facette wird **exakt** ausgewertet (Gordon 1975, Divergenzsatz -> Summe ueber die Facettenkanten mit sinc-Faktor).
//! Abschattung: Rueckseiten-Test (n·r > 0); bei nicht konvexen Koerpern zusaetzlich ein Strahltest vom
//! Facetten-Schwerpunkt zum Radar (Modell: eine Facette ist ganz oder gar nicht beleuchtet).
//! Gekruemmte Koerper (Kugel, Zylinder, Ellipsoid, Kegel) werden so fein facettiert, dass die Pfeilhoehe s
//! einer Facette 2k·s <= 0,2 rad Phasenfehler macht (Netz haengt deshalb von der Frequenz ab).
//!
//! **Kanten: Physikalische Beugungstheorie nach Ufimzew (PTD).** Zur PO kommt der "Randwellen"-Anteil
//! (fringe) jeder scharfen, konvexen Kante: f¹ = f_Keil − f⁰_PO(Flaeche 1) − f⁰_PO(Flaeche 2), mit den exakten
//! 2D-Beugungsfunktionen des ideal leitenden Keils (Sommerfeld/Ufimzew) fuer E parallel (weich) und H parallel
//! (hart) zur Kante. Der Anteil ist endlich auch in Spiegel- und Schattenrichtung (dort heben sich die
//! Pole von f und f⁰ auf). Normierung aus der PO selbst: der PO-Kantenterm einer Halbebene ist (jL/k)·tan(φ0)/2,
//! also ist der PTD-Kantenbeitrag (jL/k)·sinc(kL cosβ)·f¹.
//! **Modell:** Ausserhalb des Keller-Kegels (Radar nicht senkrecht zur Kante) werden die Winkel in der Ebene
//! senkrecht zur Kante genommen und der Beitrag nur ueber den Phasengang laengs der Kante (sinc) gedaempft
//! (aequivalente Kantenstroeme nach Ryan/Peters, ohne die Michaeli-Korrekturen). Innenkanten (konkav) bekommen
//! keinen Beugungsbeitrag; dort wirkt die Mehrfachreflexion.
//!
//! **Mehrfachreflexion: Strahlverfolgung (Shooting and Bouncing Rays, SBR).** Ein Gitter paralleler Strahlen
//! (Strahlroehren) wird auf den Koerper geschossen und nach geometrischer Optik gespiegelt, das Feld
//! (Polarisation) wird bei jeder Spiegelung mitgedreht. Roehren mit mindestens 2 Treffern strahlen beim
//! Austritt ueber ihre Querschnittsflaeche zurueck (Aperturintegral -> sinc·sinc, Neigungsfaktor (1+r·d)/2).
//! Einfachreflexion bleibt bei der PO (keine Doppelzaehlung). Modell: Roehren werden ueber ihren Mittelstrahl
//! entschieden (Abschneiden an Facettenraendern nur grob).
//!
//! **Material (Modell):** Metall = idealer Leiter (PEC). Radarabsorber = fester Reflexionsfaktor |Γ| (in dB) auf
//! PO-, PTD- und jede SBR-Spiegelung (echte Absorber haengen von Winkel und Frequenz ab). Dielektrikum =
//! Fresnel-Reflexion an einem Halbraum mit ε_r (lokal je Facette, s- und p-Anteil getrennt, Brewster-Winkel
//! enthalten); Kanten bekommen den Fresnel-Faktor bei senkrechtem Einfall. Kein Feld im Innern, keine
//! Kriechwellen, keine Wanderwellen.
//!
//! **Kugel exakt:** `mie_pec` liefert die Mie-Reihe der ideal leitenden Kugel als Referenz (Rayleigh-, Resonanz-
//! und optischer Bereich).
//!
//! Koordinaten: Koerper um den Ursprung (Mitte der Huellquader), x nach vorn, z nach oben.
//! Azimut 0 = Radar sieht von vorn (Radar auf der +x-Achse), Elevation > 0 = Radar von oben.
//! Polarisation HH: E horizontal (ẑ × r); VV: E in der Vertikalebene.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::ops::{Add, AddAssign, Mul};

/// Lichtgeschwindigkeit (m/s, exakt)
pub const C0: f64 = 299_792_458.0;
/// hoechstens so viele Rechenfacetten fuer gekruemmte Koerper (darueber wird das Netz groeber, `netz_begrenzt`)
pub const MAX_FACETTEN: usize = 24_000;

pub type V = [f64; 3];
#[inline] fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline] fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline] fn mul(a: V, s: f64) -> V { [a[0] * s, a[1] * s, a[2] * s] }
#[inline] fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline] fn kreuz(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
#[inline] fn betrag(a: V) -> f64 { dot(a, a).sqrt() }
#[inline] fn einheit(a: V) -> V { let l = betrag(a); if l > 0.0 { mul(a, 1.0 / l) } else { a } }
#[inline] fn sinc(x: f64) -> f64 { if x.abs() < 1e-8 { 1.0 - x * x / 6.0 } else { x.sin() / x } }

/// komplexe Zahl (klein, nur was hier gebraucht wird)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kz { pub re: f64, pub im: f64 }
impl Kz {
    pub fn neu(re: f64, im: f64) -> Kz { Kz { re, im } }
    #[inline] pub fn cis(p: f64) -> Kz { let (s, c) = p.sin_cos(); Kz { re: c, im: s } }
    #[inline] pub fn abs2(self) -> f64 { self.re * self.re + self.im * self.im }
    fn div(self, b: Kz) -> Kz { let d = b.abs2(); Kz { re: (self.re * b.re + self.im * b.im) / d, im: (self.im * b.re - self.re * b.im) / d } }
}
impl Add for Kz { type Output = Kz; #[inline] fn add(self, b: Kz) -> Kz { Kz { re: self.re + b.re, im: self.im + b.im } } }
impl AddAssign for Kz { #[inline] fn add_assign(&mut self, b: Kz) { self.re += b.re; self.im += b.im; } }
impl Mul for Kz { type Output = Kz; #[inline] fn mul(self, b: Kz) -> Kz { Kz { re: self.re * b.re - self.im * b.im, im: self.re * b.im + self.im * b.re } } }
impl Mul<f64> for Kz { type Output = Kz; #[inline] fn mul(self, s: f64) -> Kz { Kz { re: self.re * s, im: self.im * s } } }

/// ebene Dreiecksfacette (Ecken gegen den Uhrzeigersinn um die Aussennormale n)
#[derive(Clone, Debug)]
pub struct Facette { pub p: [V; 3], pub n: V, pub flaeche: f64, pub mitte: V, pub dmax: f64, e1: V, e2: V }
impl Facette {
    fn neu(p: [V; 3]) -> Option<Facette> {
        let e1 = sub(p[1], p[0]);
        let e2 = sub(p[2], p[0]);
        let nn = kreuz(e1, e2);
        let l = betrag(nn);
        let dmax = betrag(e1).max(betrag(e2)).max(betrag(sub(p[2], p[1])));
        if l <= 1e-12 * dmax * dmax || dmax <= 0.0 { return None; }
        Some(Facette { p, n: mul(nn, 1.0 / l), flaeche: 0.5 * l, mitte: mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0), dmax, e1, e2 })
    }
    /// Strahl o + t·d (Moeller-Trumbore); Rueckgabe t
    #[inline]
    fn treffer(&self, o: V, d: V) -> Option<f64> {
        let h = kreuz(d, self.e2);
        let a = dot(self.e1, h);
        if a.abs() < 1e-20 { return None; }
        let fi = 1.0 / a;
        let s = sub(o, self.p[0]);
        let u = fi * dot(s, h);
        if !(0.0..=1.0).contains(&u) { return None; }
        let q = kreuz(s, self.e1);
        let v = fi * dot(d, q);
        if v < 0.0 || u + v > 1.0 { return None; }
        Some(fi * dot(self.e2, q))
    }
}

/// gerade Kante zwischen zwei Facetten (Keil). Winkel φ in der Ebene senkrecht zur Kante: 0 = laengs Flaeche 1
/// (Richtung d1), gedreht zur Aussennormalen n1 hin; Flaeche 2 liegt bei φ = keil·π (Aussenwinkel).
#[derive(Clone, Debug)]
pub struct Kante { pub a: V, pub b: V, pub t: V, pub l: f64, pub mitte: V, pub d1: V, pub n1: V, pub keil: f64, pub konkav: bool }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Material {
    /// idealer elektrischer Leiter
    Metall,
    /// Reflexionsfaktor in dB (z. B. -20), Modell: winkel- und frequenzunabhaengig
    Absorber(f64),
    /// Halbraum mit relativer Permittivitaet ε_r (Fresnel, Modell)
    Dielektrikum(f64),
}

/// Namen der Vorlagen (Reihenfolge = Nummer)
pub const VORLAGEN: [&str; 8] = ["Platte", "Kugel", "Zylinder", "Winkelreflektor (Dieder)", "Tripelspiegel", "Facetten-Tarnkörper", "Rundkörper (Ellipsoid)", "Kegel"];

pub struct Radar {
    pub vorlage: u32,
    pub groesse: f64,
    pub ghz: f64,
    /// 0 HH, 1 VV
    pub pol: u32,
    pub material: Material,
    pub facetten: Vec<Facette>,
    pub kanten: Vec<Kante>,
    /// Darstellungsnetz (bei gekruemmten Koerpern grober als das Rechennetz)
    anzeige: Vec<[V; 3]>,
    /// Kanten zum Zeichnen (Anfang, Ende)
    anzeige_kanten: Vec<[V; 2]>,
    /// kein Teil kann einen anderen verdecken -> ohne Strahltest und ohne Mehrfachreflexion
    pub konvex: bool,
    /// Strahlen je Seite des SBR-Gitters
    pub strahlen: usize,
    /// Radius der Huellkugel um den Ursprung
    pub radius: f64,
    /// Rechennetz wurde wegen MAX_FACETTEN groeber als die Phasenvorgabe
    pub netz_begrenzt: bool,
    pub polar_db: Vec<f64>,
    pub facetten_f32: Vec<f32>,
    pub kanten_f32: Vec<f32>,
    /// zuletzt gerechnete Anteile in m²: Flaechen, Kanten, Mehrfach, gesamt
    pub anteile: [f64; 4],
}

impl Default for Radar { fn default() -> Self { Radar::neu() } }

impl Radar {
    /// Platte 0,5 m, 10 GHz, HH, Metall
    pub fn neu() -> Radar {
        let mut r = Radar {
            vorlage: 0, groesse: 0.5, ghz: 10.0, pol: 0, material: Material::Metall,
            facetten: vec![], kanten: vec![], anzeige: vec![], anzeige_kanten: vec![], konvex: true, strahlen: 100,
            radius: 1.0, netz_begrenzt: false, polar_db: vec![], facetten_f32: vec![], kanten_f32: vec![], anteile: [0.0; 4],
        };
        r.bauen();
        r
    }
    pub fn lambda(&self) -> f64 { C0 / (self.ghz * 1e9) }
    pub fn k(&self) -> f64 { 2.0 * PI / self.lambda() }
    fn gekruemmt(&self) -> bool { matches!(self.vorlage, 1 | 2 | 6 | 7) }

    /// Koerper waehlen; Rueckgabe Zahl der Rechenfacetten
    pub fn koerper(&mut self, vorlage: u32, groesse: f64) -> usize {
        self.vorlage = vorlage.min(7);
        self.groesse = if groesse.is_finite() { groesse.clamp(0.01, 100.0) } else { 1.0 };
        self.bauen();
        self.facetten.len()
    }
    pub fn frequenz(&mut self, ghz: f64) {
        let g = if ghz.is_finite() { ghz.clamp(0.1, 100.0) } else { 10.0 };
        if (g - self.ghz).abs() > 1e-12 { self.ghz = g; if self.gekruemmt() { self.bauen(); } }
    }
    pub fn polarisation(&mut self, p: u32) { self.pol = p.min(1); }
    /// 0 Metall, 1 Absorber (wert = Reflexionsfaktor in dB), 2 Dielektrikum (wert = ε_r)
    pub fn material_setzen(&mut self, typ: u32, wert: f64) {
        self.material = match typ {
            1 => Material::Absorber(if wert.is_finite() { wert.clamp(-60.0, 0.0) } else { -20.0 }),
            2 => Material::Dielektrikum(if wert.is_finite() { wert.clamp(1.0, 200.0) } else { 4.0 }),
            _ => Material::Metall,
        };
    }

    // ---------------------------------------------------------------- Geometrie
    fn bauen(&mut self) {
        let g = self.groesse;
        let k = self.k();
        let s_max = 0.1 / k; // Pfeilhoehe fuer 2k·s = 0,2 rad
        // Winkelschritte fuer Pfeilhoehe s bei groesstem Kruemmungsradius rmax: dθ = sqrt(8 s / rmax)
        let schritte = |rmax: f64, umfang: f64, min: usize| -> usize { ((umfang / (8.0 * s_max / rmax).sqrt()).ceil() as usize).max(min) };
        let mut tri: Vec<[V; 3]> = vec![];
        let mut anz: Option<Vec<[V; 3]>> = None;
        let mut schwelle_grad: f64 = 2.0;
        let mut konvex = true;
        self.netz_begrenzt = false;
        let null = [0.0; 3];
        match self.vorlage {
            0 => {
                let h = g / 2.0;
                platte(&[[0.0, -h, -h], [0.0, h, -h], [0.0, h, h], [0.0, -h, h]], [1.0, 0.0, 0.0], &mut tri);
            }
            1 => {
                let r = g / 2.0;
                let mut nt = schritte(r, PI, 12);
                if 4 * nt * nt > MAX_FACETTEN { nt = ((MAX_FACETTEN / 4) as f64).sqrt() as usize; self.netz_begrenzt = true; }
                kugel(r, r, r, nt, 2 * nt, &mut tri);
                let mut a = vec![]; kugel(r, r, r, 16, 32, &mut a); anz = Some(a);
                schwelle_grad = 25.0;
            }
            2 => {
                let (l, r) = (g, g / 8.0);
                let mut np = schritte(r, 2.0 * PI, 24);
                if 4 * np > MAX_FACETTEN { np = MAX_FACETTEN / 4; self.netz_begrenzt = true; }
                zylinder(l, r, np, &mut tri);
                let mut a = vec![]; zylinder(l, r, 40, &mut a); anz = Some(a);
                schwelle_grad = 25.0;
            }
            3 => {
                let s = g / 2f64.sqrt();
                let h = g / 2.0;
                platte(&[[0.0, 0.0, -h], [s, s, -h], [s, s, h], [0.0, 0.0, h]], einheit([1.0, -1.0, 0.0]), &mut tri);
                platte(&[[0.0, 0.0, -h], [s, -s, -h], [s, -s, h], [0.0, 0.0, h]], einheit([1.0, 1.0, 0.0]), &mut tri);
                konvex = false;
            }
            4 => {
                let (a3, a2, a6) = (1.0 / 3f64.sqrt(), 1.0 / 2f64.sqrt(), 1.0 / 6f64.sqrt());
                let e = [[a3, a2, -a6], [a3, -a2, -a6], [a3, 0.0, 2.0 * a6]];
                for i in 0..3 {
                    let (u, v, w) = (e[i], e[(i + 1) % 3], e[(i + 2) % 3]);
                    platte(&[null, mul(u, g), mul(v, g)], w, &mut tri);
                }
                konvex = false;
            }
            5 => {
                tri = tarnkoerper(g);
                konvex = ist_konvex(&tri);
            }
            6 => {
                let (a, b, c) = tarn_masse(g);
                let mut nt = schritte(a, PI, 16);
                if 4 * nt * nt > MAX_FACETTEN { nt = ((MAX_FACETTEN / 4) as f64).sqrt() as usize; self.netz_begrenzt = true; }
                kugel(a, b, c, nt, 2 * nt, &mut tri);
                let mut an = vec![]; kugel(a, b, c, 18, 36, &mut an); anz = Some(an);
                schwelle_grad = 25.0;
            }
            _ => {
                let (l, r) = (g, 0.2 * g);
                let mut np = schritte(r, 2.0 * PI, 24);
                if 2 * np > MAX_FACETTEN { np = MAX_FACETTEN / 2; self.netz_begrenzt = true; }
                kegel(l, r, np, &mut tri);
                let mut a = vec![]; kegel(l, r, 40, &mut a); anz = Some(a);
                schwelle_grad = 25.0;
            }
        }
        // in die Mitte des Huellquaders schieben
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for t in &tri { for p in t { for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } } }
        let m = mul(add(lo, hi), 0.5);
        let schieb = |t: &[V; 3]| -> [V; 3] { [sub(t[0], m), sub(t[1], m), sub(t[2], m)] };
        let tri: Vec<[V; 3]> = tri.iter().map(schieb).collect();
        self.facetten = tri.iter().filter_map(|t| Facette::neu(*t)).collect();
        self.radius = tri.iter().flat_map(|t| t.iter()).map(|p| betrag(*p)).fold(0.0, f64::max).max(1e-9);
        self.konvex = konvex;
        self.kanten = kanten_finden(&self.facetten, schwelle_grad.to_radians().cos(), self.radius);
        // Darstellung: duenne Platten nur einmal, Kanten ohne Doppel
        let anzeige: Vec<[V; 3]> = match anz { Some(a) => a.iter().map(schieb).collect(), None => einseitig(&tri) };
        self.anzeige = anzeige;
        let mut gesehen: HashMap<[i64; 6], ()> = HashMap::new();
        let q = |p: V| -> [i64; 3] { let s = 1e6 / self.radius; [(p[0] * s).round() as i64, (p[1] * s).round() as i64, (p[2] * s).round() as i64] };
        self.anzeige_kanten.clear();
        for e in &self.kanten {
            let (qa, qb) = (q(e.a), q(e.b));
            let key = if qa <= qb { [qa[0], qa[1], qa[2], qb[0], qb[1], qb[2]] } else { [qb[0], qb[1], qb[2], qa[0], qa[1], qa[2]] };
            if gesehen.insert(key, ()).is_none() { self.anzeige_kanten.push([e.a, e.b]); }
        }
        self.facetten_f32 = self.anzeige.iter().flat_map(|t| t.iter().flat_map(|p| p.iter().map(|x| *x as f32))).collect();
        self.kanten_f32 = self.anzeige_kanten.iter().flat_map(|t| t.iter().flat_map(|p| p.iter().map(|x| *x as f32))).collect();
    }

    // ---------------------------------------------------------------- Streuung
    /// Reflexionsfaktoren (Γ_s, Γ_p) so normiert, dass Metall (1, 1) gibt; cos_t = Kosinus des Einfallswinkels
    fn reflexion(&self, cos_t: f64) -> (f64, f64) {
        match self.material {
            Material::Metall => (1.0, 1.0),
            Material::Absorber(db) => { let g = 10f64.powf(db / 20.0); (g, g) }
            Material::Dielektrikum(eps) => {
                let c = cos_t.clamp(0.0, 1.0);
                let w = (eps - (1.0 - c * c)).max(0.0).sqrt();
                ((w - c) / (w + c), (eps * c - w) / (eps * c + w))
            }
        }
    }
    fn verdeckt(&self, o: V, r: V, eps: f64) -> bool {
        self.facetten.iter().any(|f| matches!(f.treffer(o, r), Some(t) if t > eps))
    }

    /// komplexe Amplituden [Flaechen (PO), Kanten (PTD), Mehrfach (SBR)] in m²; sigma_i = 4π/λ² |S_i|²
    pub fn amplituden(&self, az_grad: f64, el_grad: f64) -> [Kz; 3] {
        let (az, el) = (az_grad.to_radians(), el_grad.to_radians());
        let r = [el.cos() * az.cos(), el.cos() * az.sin(), el.sin()];
        let eh = [-az.sin(), az.cos(), 0.0];
        let ep = if self.pol == 0 { eh } else { kreuz(eh, r) };
        let k = self.k();
        let w = mul(r, 2.0 * k);
        let eps = 1e-7 * self.radius;
        // --- PO
        let mut s_po = Kz::default();
        for f in &self.facetten {
            let c = dot(f.n, r);
            if c <= 0.0 { continue; }
            if !self.konvex && self.verdeckt(add(f.mitte, mul(f.n, eps)), r, eps) { continue; }
            let (gs, gp) = self.reflexion(c);
            let gam = if gs == gp { gs } else {
                let s = kreuz(r, f.n);
                let ls = betrag(s);
                if ls < 1e-9 { gs } else { let cs = dot(ep, s) / ls; gs * cs * cs + gp * (1.0 - cs * cs) }
            };
            s_po += po_integral(f, w) * (c * gam);
        }
        // --- PTD (Randwellen der scharfen konvexen Kanten)
        let mut s_ptd = Kz::default();
        let gk = self.reflexion(1.0).0;
        for e in &self.kanten {
            if e.konkav || (e.keil - 1.0).abs() < 1e-3 { continue; }
            let cb = dot(r, e.t);
            let sb2 = 1.0 - cb * cb;
            if sb2 < 1e-8 { continue; }
            let rp = sub(r, mul(e.t, cb));
            let mut p = dot(rp, e.n1).atan2(dot(rp, e.d1));
            if p < 0.0 { p += 2.0 * PI; }
            if p > e.keil * PI + 1e-9 { continue; }
            if !self.konvex && self.verdeckt(add(e.mitte, mul(einheit(rp), 10.0 * eps)), r, eps) { continue; }
            let (fs, fh) = ufimzew_randwelle(p.min(e.keil * PI), e.keil);
            let es = dot(ep, e.t);
            let ehk = dot(kreuz(r, ep), e.t);
            let fw = (es * es * fs + ehk * ehk * fh) / sb2;
            let amp = e.l / k * sinc(k * e.l * cb) * fw * gk;
            s_ptd += Kz::cis(dot(w, e.mitte)) * Kz::neu(0.0, amp);
        }
        // --- SBR (nur nicht konvexe Koerper)
        let s_sbr = if self.konvex { Kz::default() } else { self.sbr(r, ep, k) };
        [s_po, s_ptd, s_sbr]
    }

    fn sbr(&self, r: V, ep: V, k: f64) -> Kz {
        let n = self.strahlen.max(8);
        let rb = self.radius;
        let delta = 2.0 * rb / n as f64;
        let da = delta * delta;
        let u0 = if r[2].abs() > 0.999_999 { [0.0, 1.0, 0.0] } else { einheit(kreuz([0.0, 0.0, 1.0], r)) };
        let v0 = kreuz(r, u0);
        let start = mul(r, 2.0 * rb);
        let eps = 1e-7 * rb;
        let mut s = Kz::default();
        for i in 0..n {
            for j in 0..n {
                let (a, b) = (-rb + (i as f64 + 0.5) * delta, -rb + (j as f64 + 0.5) * delta);
                if a * a + b * b > rb * rb * 1.0001 { continue; }
                let p0 = add(start, add(mul(u0, a), mul(v0, b)));
                let (mut o, mut d, mut e, mut t1, mut t2) = (p0, mul(r, -1.0), ep, u0, v0);
                let mut weg = 0.0;
                let mut stoesse = 0;
                while stoesse < 8 {
                    let mut best: Option<(f64, &Facette)> = None;
                    for f in &self.facetten {
                        if dot(f.n, d) >= 0.0 { continue; }
                        if let Some(t) = f.treffer(o, d) { if t > eps && best.map_or(true, |(bt, _)| t < bt) { best = Some((t, f)); } }
                    }
                    let Some((t, f)) = best else { break };
                    o = add(o, mul(d, t));
                    weg += t;
                    stoesse += 1;
                    let nn = f.n;
                    let cos_t = -dot(d, nn);
                    let (gs, gp) = self.reflexion(cos_t);
                    let spiegel = |x: V| -> V { sub(mul(nn, 2.0 * dot(nn, x)), x) }; // PEC: -x + 2(n·x)n
                    let ss = kreuz(d, nn);
                    let ls = betrag(ss);
                    e = if ls < 1e-9 || gs == gp { mul(spiegel(e), gs) } else {
                        let sh = mul(ss, 1.0 / ls);
                        let es = mul(sh, dot(e, sh));
                        add(mul(spiegel(es), gs), mul(spiegel(sub(e, es)), gp))
                    };
                    d = sub(d, mul(nn, 2.0 * dot(d, nn)));
                    t1 = sub(t1, mul(nn, 2.0 * dot(t1, nn)));
                    t2 = sub(t2, mul(nn, 2.0 * dot(t2, nn)));
                }
                if stoesse < 2 { continue; }
                let rd = sub(r, d);
                let obl = 0.5 * (1.0 + dot(r, d));
                if obl <= 0.0 { continue; }
                let amp = -dot(e, ep) * da * obl * sinc(0.5 * k * delta * dot(rd, t1)) * sinc(0.5 * k * delta * dot(rd, t2));
                let phase = k * (dot(r, p0) - weg + dot(r, o));
                s += Kz::cis(phase) * amp;
            }
        }
        s
    }

    /// RCS in m² (monostatisch, kopolar); merkt sich die Anteile
    pub fn rcs(&mut self, az_grad: f64, el_grad: f64) -> f64 {
        let a = self.amplituden(az_grad, el_grad);
        let c = 4.0 * PI / (self.lambda() * self.lambda());
        let g = c * (a[0] + a[1] + a[2]).abs2();
        self.anteile = [c * a[0].abs2(), c * a[1].abs2(), c * a[2].abs2(), g];
        g
    }
    /// RCS in dBsm fuer Azimut 0..360° (Schritt 360/n) bei fester Elevation
    pub fn polar(&mut self, el_grad: f64, n: usize) -> &[f64] {
        let n = n.clamp(1, 7200);
        let mut v = Vec::with_capacity(n);
        for i in 0..n { let s = self.rcs(i as f64 * 360.0 / n as f64, el_grad); v.push(dbsm(s)); }
        self.polar_db = v;
        &self.polar_db
    }
    pub fn anzeige_facetten(&self) -> &[[V; 3]] { &self.anzeige }
    pub fn anzeige_kanten(&self) -> &[[V; 2]] { &self.anzeige_kanten }
}

/// 10·log10(σ / 1 m²), unten bei -150 dBsm abgeschnitten
pub fn dbsm(s: f64) -> f64 { 10.0 * s.max(1e-15).log10() }

/// Radargleichung (monostatisch, gleiche Antenne fuer Senden und Empfangen):
/// P_r = P_t G² λ² σ / ((4π)³ R⁴), Rueckgabe in dBm. pt in W, gewinn in dBi, r in m, sigma in m².
pub fn empfang_dbm(pt_w: f64, gewinn_db: f64, ghz: f64, r_m: f64, sigma_m2: f64) -> f64 {
    let g = 10f64.powf(gewinn_db / 10.0);
    let l = C0 / (ghz * 1e9);
    let pr = pt_w * g * g * l * l * sigma_m2 / ((4.0 * PI).powi(3) * r_m.powi(4));
    10.0 * (pr.max(1e-300) * 1000.0).log10()
}

/// exaktes 2D-Integral ∫_Facette e^{j w·x} dA (Gordon): Summe ueber die Kanten
fn po_integral(f: &Facette, w: V) -> Kz {
    let wn = dot(w, f.n);
    let q = sub(w, mul(f.n, wn));
    let q2 = dot(q, q);
    if q2 * f.dmax * f.dmax < 1e-6 { return Kz::cis(dot(w, f.mitte)) * f.flaeche; }
    let mut s = Kz::default();
    for m in 0..3 {
        let (p, pn) = (f.p[m], f.p[(m + 1) % 3]);
        let a = sub(pn, p);
        let c = dot(w, kreuz(a, f.n)) * sinc(0.5 * dot(w, a)) / q2;
        s += Kz::cis(dot(w, mul(add(p, pn), 0.5))) * c;
    }
    s * Kz::neu(0.0, -1.0)
}

/// Ufimzews Randwellen-Funktionen eines ideal leitenden Keils (Aussenwinkel n·π), monostatisch (φ = φ0):
/// Rueckgabe (weich: E ∥ Kante, hart: H ∥ Kante), so normiert, dass der PO-Kantenterm tan(φ0)/2 ist.
/// f = sin(π/n)/n · [1/(cos(π/n) − 1) − 1/(cos(π/n) − cos(2φ0/n))], g wie f mit "+",
/// f⁰ = tan(φ0)/2 je beleuchteter Flaeche, g⁰ = −tan(φ0)/2; Rueckgabe (f − Σf⁰, −(g − Σg⁰)).
pub fn ufimzew_randwelle(phi0: f64, n: f64) -> (f64, f64) {
    let cn = (PI / n).cos();
    let mut p = phi0;
    for _ in 0..3 { if (cn - (2.0 * p / n).cos()).abs() < 1e-7 { p += 1e-5; } }
    let s = (PI / n).sin() / n;
    let t1 = 1.0 / (cn - 1.0);
    let t2 = 1.0 / (cn - (2.0 * p / n).cos());
    let f = s * (t1 - t2);
    let g = s * (t1 + t2);
    let mut po = 0.0;
    if p < PI { po += 0.5 * p.tan(); }
    let p2 = n * PI - p;
    if p2 < PI { po += 0.5 * p2.tan(); }
    (f - po, -g - po)
}

/// Mie-Reihe der ideal leitenden Kugel, monostatisch: σ / (π a²) bei ka = x
pub fn mie_pec(x: f64) -> f64 {
    if !(x > 0.0) { return 0.0; }
    let nmax = (x + 4.0 * x.cbrt() + 3.0).ceil() as usize;
    // j_n abwaerts (Miller), y_n aufwaerts
    let nstart = nmax + 20 + (x as usize) / 2 + 20;
    let mut j = vec![0.0f64; nstart + 2];
    j[nstart + 1] = 0.0;
    j[nstart] = 1e-300;
    for n in (1..=nstart).rev() { j[n - 1] = (2 * n + 1) as f64 / x * j[n] - j[n + 1]; if j[n - 1].abs() > 1e250 { for v in j.iter_mut().skip(n - 1) { *v *= 1e-250; } } }
    let j0 = x.sin() / x;
    let skal = j0 / j[0];
    for v in j.iter_mut() { *v *= skal; }
    let mut y = vec![0.0f64; nmax + 2];
    y[0] = -x.cos() / x;
    y[1] = -x.cos() / (x * x) - x.sin() / x;
    for n in 1..=nmax { y[n + 1] = (2 * n + 1) as f64 / x * y[n] - y[n - 1]; }
    let mut sum = Kz::default();
    for n in 1..=nmax {
        let h = Kz::neu(j[n], y[n]);
        let hm = Kz::neu(j[n - 1], y[n - 1]);
        let a = Kz::neu(j[n], 0.0).div(h);
        // [x z_n]' = x z_{n-1} − n z_n
        let dj = x * j[n - 1] - n as f64 * j[n];
        let dh = Kz::neu(x * hm.re - n as f64 * h.re, x * hm.im - n as f64 * h.im);
        let b = Kz::neu(dj, 0.0).div(dh);
        let fak = if n % 2 == 0 { 1.0 } else { -1.0 } * (2 * n + 1) as f64;
        sum += Kz::neu(a.re - b.re, a.im - b.im) * fak;
    }
    sum.abs2() / (x * x)
}

// ---------------------------------------------------------------- Netzbau

/// duenne Platte: konvexes Vieleck, Vorderseite mit Normale `soll`, dazu die Rueckseite (gleiche Punkte, umgekehrt)
fn platte(poly: &[V], soll: V, aus: &mut Vec<[V; 3]>) {
    for i in 1..poly.len() - 1 {
        let t = richte([poly[0], poly[i], poly[i + 1]], soll);
        aus.push(t);
        aus.push([t[0], t[2], t[1]]);
    }
}
fn richte(t: [V; 3], soll: V) -> [V; 3] {
    let n = kreuz(sub(t[1], t[0]), sub(t[2], t[0]));
    if dot(n, soll) < 0.0 { [t[0], t[2], t[1]] } else { t }
}
/// Dreieck so drehen, dass die Normale vom Punkt `innen` weg zeigt
fn aussen(t: [V; 3], innen: V) -> [V; 3] { let m = mul(add(add(t[0], t[1]), t[2]), 1.0 / 3.0); richte(t, sub(m, innen)) }

/// Ellipsoid mit Halbachsen a (x), b (y), c (z); Pol auf der z-Achse, nt Breiten-, np Laengenschritte
fn kugel(a: f64, b: f64, c: f64, nt: usize, np: usize, aus: &mut Vec<[V; 3]>) {
    let pt = |i: usize, j: usize| -> V {
        let th = PI * i as f64 / nt as f64;
        let ph = 2.0 * PI * j as f64 / np as f64;
        [a * th.sin() * ph.cos(), b * th.sin() * ph.sin(), c * th.cos()]
    };
    for i in 0..nt {
        for j in 0..np {
            let (p00, p10, p11, p01) = (pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1));
            if i > 0 { aus.push(aussen([p00, p10, p01], [0.0; 3])); }
            if i + 1 < nt { aus.push(aussen([p10, p11, p01], [0.0; 3])); }
        }
    }
}
/// Zylinder, Achse y, Laenge l, Radius r, mit ebenen Deckeln
fn zylinder(l: f64, r: f64, np: usize, aus: &mut Vec<[V; 3]>) {
    let h = l / 2.0;
    let pt = |j: usize, y: f64| -> V { let ph = 2.0 * PI * j as f64 / np as f64; [r * ph.cos(), y, r * ph.sin()] };
    for j in 0..np {
        let (a, b, c, d) = (pt(j, -h), pt(j + 1, -h), pt(j + 1, h), pt(j, h));
        aus.push(aussen([a, b, c], [0.0; 3]));
        aus.push(aussen([a, c, d], [0.0; 3]));
        aus.push(aussen([[0.0, h, 0.0], d, c], [0.0; 3]));
        aus.push(aussen([[0.0, -h, 0.0], a, b], [0.0; 3]));
    }
}
/// Kegel, Spitze bei x = +l/2, Grundkreis (Radius r) bei x = −l/2
fn kegel(l: f64, r: f64, np: usize, aus: &mut Vec<[V; 3]>) {
    let h = l / 2.0;
    let pt = |j: usize| -> V { let ph = 2.0 * PI * j as f64 / np as f64; [-h, r * ph.cos(), r * ph.sin()] };
    for j in 0..np {
        aus.push(aussen([[h, 0.0, 0.0], pt(j), pt(j + 1)], [0.0; 3]));
        aus.push(aussen([[-h, 0.0, 0.0], pt(j + 1), pt(j)], [0.0; 3]));
    }
}
/// Abmessungen des Tarnkoerpers (halbe Laenge, halbe Spannweite, halbe Hoehe) – auch fuer den Vergleichskoerper
fn tarn_masse(l: f64) -> (f64, f64, f64) { (0.5 * l, 0.3 * l, 0.5 * (0.09 + 0.04) * l) }
/// Facetten-Tarnkoerper: Raute in der Draufsicht (Nase +x, Pfeilung der Vorderkanten 63°), flaches Dach aus
/// schraegen Facetten mit First, Boden als flache Pyramide. Vorbild: die fruehen facettierten Tarnentwuerfe
/// (Rauten-Grundform), keine Nachbildung eines echten Flugzeugs.
fn tarnkoerper(l: f64) -> Vec<[V; 3]> {
    let nase = [0.5 * l, 0.0, 0.0];
    let heck = [-0.5 * l, 0.0, 0.0];
    let fl = [-0.1 * l, 0.3 * l, 0.0];
    let fr = [-0.1 * l, -0.3 * l, 0.0];
    let r1 = [0.05 * l, 0.0, 0.09 * l];
    let r2 = [-0.15 * l, 0.0, 0.09 * l];
    let bo = [-0.05 * l, 0.0, -0.04 * l];
    let innen = [0.0, 0.0, 0.02 * l];
    let roh = [
        [nase, fl, r1], [nase, r1, fr], [fl, r2, r1], [fr, r1, r2], [fl, heck, r2], [fr, r2, heck],
        [nase, bo, fl], [nase, fr, bo], [heck, fl, bo], [heck, bo, fr],
    ];
    roh.iter().map(|t| aussen(*t, innen)).collect()
}
fn ist_konvex(tri: &[[V; 3]]) -> bool {
    let d = tri.iter().flat_map(|t| t.iter()).map(|p| betrag(*p)).fold(0.0, f64::max);
    tri.iter().all(|t| {
        let n = einheit(kreuz(sub(t[1], t[0]), sub(t[2], t[0])));
        tri.iter().flat_map(|s| s.iter()).all(|p| dot(n, sub(*p, t[0])) <= 1e-9 * d)
    })
}
/// fuer die Darstellung: von zwei deckungsgleichen, entgegengesetzten Dreiecken nur eines
fn einseitig(tri: &[[V; 3]]) -> Vec<[V; 3]> {
    let mut aus: Vec<[V; 3]> = vec![];
    for t in tri {
        let doppelt = aus.iter().any(|s| (0..3).all(|i| (0..3).any(|j| betrag(sub(s[i], t[j])) < 1e-12)));
        if !doppelt { aus.push(*t); }
    }
    aus
}

/// scharfe Kanten suchen: Halbkanten (i -> j) mit Gegenstueck (j -> i); bei mehreren Partnern (duenne Platten)
/// den mit der aehnlichsten Normale. Kanten mit Knick unter der Schwelle (cos > schwelle_cos) entfallen.
fn kanten_finden(f: &[Facette], schwelle_cos: f64, d: f64) -> Vec<Kante> {
    let s = 1e7 / d;
    let mut ids: HashMap<[i64; 3], usize> = HashMap::new();
    let mut pos: Vec<V> = vec![];
    let mut id = |p: V| -> usize {
        let key = [(p[0] * s).round() as i64, (p[1] * s).round() as i64, (p[2] * s).round() as i64];
        *ids.entry(key).or_insert_with(|| { pos.push(p); pos.len() - 1 })
    };
    let tv: Vec<[usize; 3]> = f.iter().map(|x| [id(x.p[0]), id(x.p[1]), id(x.p[2])]).collect();
    let mut halb: Vec<(usize, usize, usize, usize)> = vec![]; // (i, j, facette, dritte Ecke)
    let mut karte: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (fi, t) in tv.iter().enumerate() {
        for m in 0..3 {
            let (i, j) = (t[m], t[(m + 1) % 3]);
            karte.entry((i, j)).or_default().push(halb.len());
            halb.push((i, j, fi, (m + 2) % 3));
        }
    }
    let mut benutzt = vec![false; halb.len()];
    let mut kanten = vec![];
    for h in 0..halb.len() {
        if benutzt[h] { continue; }
        let (i, j, fi, dritte) = halb[h];
        benutzt[h] = true;
        let n1 = f[fi].n;
        let partner = karte.get(&(j, i)).and_then(|v| {
            v.iter().copied().filter(|&g| !benutzt[g]).max_by(|&a, &b| dot(n1, f[halb[a].2].n).total_cmp(&dot(n1, f[halb[b].2].n)))
        });
        let n2 = match partner { Some(g) => { benutzt[g] = true; f[halb[g].2].n } None => mul(n1, -1.0) };
        let c12 = dot(n1, n2).clamp(-1.0, 1.0);
        if c12 > schwelle_cos { continue; }
        let a = f[fi].p[(dritte + 1) % 3];
        let b = f[fi].p[(dritte + 2) % 3];
        let t = einheit(sub(b, a));
        let v3 = sub(f[fi].p[dritte], a);
        let d1 = einheit(sub(v3, mul(t, dot(v3, t))));
        let psi = c12.acos();
        let halbebene = c12 < -1.0 + 1e-9;
        let konkav = !halbebene && dot(n2, d1) > 1e-9;
        let keil = if halbebene { 2.0 } else if konkav { 1.0 - psi / PI } else { 1.0 + psi / PI };
        kanten.push(Kante { a, b, t, l: betrag(sub(b, a)), mitte: mul(add(a, b), 0.5), d1, n1, keil, konkav });
    }
    kanten
}
