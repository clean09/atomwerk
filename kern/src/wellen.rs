//! Wellenmodus des Optik-Tisches: Licht als Welle, gerechnet mit den Maxwell-Gleichungen selbst.
//! Verfahren: FDTD (finite Differenzen im Zeitbereich) nach K. S. Yee, IEEE Trans. Antennas Propag. 14, 302 (1966),
//! in 2D im TM-Fall: nur Ez (senkrecht zum Tisch), Hx, Hy. Beugung, Interferenz, Brechung, Totalreflexion und
//! Tunneleffekt sind nirgends als Formel eingesetzt, sie entstehen aus den Gleichungen.
//!
//! Einheiten (normiert): eps0 = mu0 = c = 1, Gitterabstand 1 Zelle, Zeitschritt dt = S * Zelle / c mit der
//! Courant-Zahl S = 0,5 (Stabilitaetsgrenze in 2D: 1/sqrt(2) = 0,707; Taflove & Hagness, "Computational
//! Electrodynamics", 3. Aufl. 2005, Kap. 4.7). Gitter: Index k = j * nx + i (Zeile j = y nach unten).
//! Ez(i,j) liegt bei (i, j), Hx(i,j) bei (i, j + 1/2), Hy(i,j) bei (i + 1/2, j).
//!
//! Rand: PML nach J.-P. Berenger, J. Comput. Phys. 114, 185 (1994) mit aufgespaltenem Ez = Ezx + Ezy,
//! polynomial gradiert (m = 3), Soll-Reflexion R0 = 1e-6 bei senkrechtem Einfall (Taflove & Hagness Kap. 7.3).
//! Hinter der PML: Ez = 0 (Metall).
//!
//! Materialien: Glas (eps = n^2, n aus optik/glas.rs bei der Wellenlaenge der ersten Quelle, also mit Dispersion),
//! Metall (perfekter Leiter, Ez = 0), Schlucker (**Modell**: angepasster Absorber mit gleicher elektrischer und
//! magnetischer Leitfaehigkeit, dadurch ohne Impedanzsprung, wie Radar-Absorbermaterial), duenne Teilerschicht.
//! Glasraender werden ueber 4 x 4 Teilproben je Zelle gemittelt (weniger Treppenstufen).
//!
//! **Darstellungstrick**: Die Wellenlaenge wird vergroessert: lambda_Tisch = lambda_echt * mm_pro_nm
//! (Standard 0,075 mm je nm, also 75 000-fach: 632,8 nm -> 47,5 mm = 15,8 Zellen zu 3 mm). Mikrostrukturen
//! (Spaltbreite in Mikrometer) werden mit demselben Faktor vergroessert, sonst passt das Verhaeltnis b/lambda nicht.
//! Der Tisch ist dadurch nur rund 25 Wellenlaengen breit. Rechnet nur eine Polarisation (E senkrecht zum Tisch, s).
use crate::optik::{glas, kristall, spektrum, Element};
use std::f64::consts::PI;

/// Courant-Zahl c dt / dx
pub const S: f64 = 0.5;
/// Stuetzstellen je Schirmprofil
pub const BINS: usize = 160;
/// Standard-Vergroesserung: Tisch-mm je echtem nm (75 000-fach)
pub const MM_PRO_NM: f64 = 0.075;
/// Materialart je Zelle (fuer die Zeichnung)
pub const LEER: u8 = 0;
pub const GLAS: u8 = 1;
pub const METALL: u8 = 2;
pub const SCHLUCKER: u8 = 3;
pub const SCHIRM: u8 = 4;
pub const TEILER: u8 = 5;

type P2 = [f64; 2];

#[derive(Clone, Debug)]
pub struct Quelle {
    pub id: i64,
    pub nm: f64,
    /// Wellenlaenge in Zellen
    pub lambda: f64,
    /// Kreisfrequenz je normierter Zeiteinheit (Zelle / c)
    pub omega: f64,
    /// Schritt, ab dem die Quelle sanft einschaltet
    pub start: u64,
    /// Laufzeit ueber eine Zelle am Quellort (n_lokal / c), fuer die Rueckwaerts-Ausloeschung
    verz: f64,
    vorne: Vec<(u32, f32)>,
    hinten: Vec<(u32, f32)>,
    schluessel: [f64; 6],
}

#[derive(Clone, Debug)]
pub struct Schirm { pub id: i64, proben: Vec<[u32; 2]>, pub laenge_mm: f64 }

pub struct Wellen {
    pub nx: usize,
    pub ny: usize,
    /// PML-Dicke in Zellen (0 = geschlossener Metallkasten)
    pub rand: usize,
    pub zelle_mm: f64,
    pub mm_pro_nm: f64,
    pub ez: Vec<f32>,
    ezx: Vec<f32>,
    ezy: Vec<f32>,
    pub hx: Vec<f32>,
    pub hy: Vec<f32>,
    /// zeitlich gemitteltes Ez^2 (gleitender Mittelwert)
    pub iq: Vec<f32>,
    pub alpha: f32,
    // Koeffizienten
    cxa: Vec<f32>, cxb: Vec<f32>, cya: Vec<f32>, cyb: Vec<f32>,
    hxa: Vec<f32>, hxb: Vec<f32>, hya: Vec<f32>, hyb: Vec<f32>,
    // Material
    pub eps: Vec<f32>,
    /// Leitfaehigkeit (elektrisch = magnetisch, angepasster Absorber), je Zeiteinheit
    pub sig: Vec<f32>,
    pub metall: Vec<u8>,
    pub art: Vec<u8>,
    pub quellen: Vec<Quelle>,
    pub schirme: Vec<Schirm>,
    pub profile: Vec<f32>,
    pub schritte: u64,
    /// Pulsbetrieb: Startschritt des Pulses (None = Dauerlicht)
    pub puls: Option<u64>,
    /// Wellenlaenge (nm) fuer Brechzahlen und Farbe
    pub nm_ref: f64,
    /// Elemente des letzten Aufbaus, die nicht gemalt werden konnten
    pub verworfen: u32,
    // ---- zweite Polarisation (TE: Hz, Ex, Ey), nur angelegt, solange ein Dipol auf dem Tisch liegt (sonst leer)
    /// TE-Rechnung aktiv
    pub te: bool,
    /// Hz bei (i + 1/2, j + 1/2), Ex bei (i + 1/2, j), Ey bei (i, j + 1/2)
    pub hz: Vec<f32>,
    hzx: Vec<f32>,
    hzy: Vec<f32>,
    pub ex: Vec<f32>,
    pub ey: Vec<f32>,
    /// zeitlich gemitteltes Hz^2 (B-Feld-Intensitaet; im Fernfeld gleich |E|^2, weil E = c B)
    pub ib: Vec<f32>,
    /// Stromfunktion der E-Feldlinien: psi = Integral Hz dt (bei Hz). E = rot(psi z): E-Feldlinien sind Hoehenlinien von psi
    pub psi: Vec<f32>,
    pub dipole: Vec<Dipol>,
    /// Welcher-Weg-Modell: nur diese Oeffnung eines markierten Spalts ist offen (None = alle)
    pub nur_spalt: Option<usize>,
    /// Puffer fuer die Abstrahlcharakteristik
    pub kennlinie: Vec<f32>,
}

/// Hertzscher Dipol: Punkt-Stromquelle in der Tischebene (TE-Polarisation). **Modell**: Im 2D-Gitter ist jede Zelle in
/// z-Richtung unendlich lang, der "Punkt" ist also eine Reihe gleich schwingender Dipole senkrecht zum Tisch. Ihre Strahlung
/// in der Tischebene hat genau die Winkelverteilung des einzelnen Hertzschen Dipols (Hz ~ cos(phi) H1(kr), also |B|^2 ~ sin^2 theta,
/// theta = Winkel zur Dipolachse), nimmt aber wie eine Zylinderwelle mit 1/r statt mit 1/r^2 ab.
#[derive(Clone, Debug)]
pub struct Dipol {
    pub id: i64,
    pub nm: f64,
    pub lambda: f64,
    pub omega: f64,
    pub start: u64,
    /// Ort (Zellen, auf einen Gitterknoten gerundet)
    pub i: usize,
    pub j: usize,
    /// Richtung der Dipolachse (Einheitsvektor)
    pub achse: P2,
    /// Dipolmoment im letzten Schritt (normiert, -1..1)
    pub p: f64,
    amp: f64,
}

fn sub(a: P2, b: P2) -> P2 { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: P2, b: P2) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn endlich(v: &[f64]) -> bool { v.iter().all(|x| x.is_finite() && x.abs() < 1e7) }
fn positiv(x: f64) -> bool { x.is_finite() && x > 0.0 && x < 1e6 }

impl Wellen {
    /// Gitter mit nx * ny Zellen im Inneren plus `rand` PML-Zellen ringsum
    pub fn neu(nx_innen: usize, ny_innen: usize, rand: usize, zelle_mm: f64, mm_pro_nm: f64) -> Wellen {
        let nx = (nx_innen + 2 * rand).clamp(8, 4000);
        let ny = (ny_innen + 2 * rand).clamp(8, 4000);
        let n = nx * ny;
        let z = |v: f32| vec![v; n];
        let mut w = Wellen {
            nx, ny, rand, zelle_mm: if positiv(zelle_mm) { zelle_mm } else { 3.0 }, mm_pro_nm: if positiv(mm_pro_nm) { mm_pro_nm } else { MM_PRO_NM },
            ez: z(0.0), ezx: z(0.0), ezy: z(0.0), hx: z(0.0), hy: z(0.0), iq: z(0.0), alpha: 1.0 / 64.0,
            cxa: z(1.0), cxb: z(0.0), cya: z(1.0), cyb: z(0.0), hxa: z(1.0), hxb: z(0.0), hya: z(1.0), hyb: z(0.0),
            eps: z(1.0), sig: z(0.0), metall: vec![0; n], art: vec![0; n],
            quellen: Vec::new(), schirme: Vec::new(), profile: Vec::new(), schritte: 0, puls: None, nm_ref: 550.0, verworfen: 0,
            te: false, hz: Vec::new(), hzx: Vec::new(), hzy: Vec::new(), ex: Vec::new(), ey: Vec::new(), ib: Vec::new(), psi: Vec::new(),
            dipole: Vec::new(), nur_spalt: None, kennlinie: Vec::new(),
        };
        w.koeffizienten();
        w
    }
    /// Gitter fuer einen Tisch (mm); Zellmitte (i, j) liegt bei x = (i - rand) * zelle_mm
    pub fn fuer_tisch(tisch_b: f64, tisch_h: f64, zelle_mm: f64, mm_pro_nm: f64, rand: usize) -> Wellen {
        let z = if positiv(zelle_mm) { zelle_mm } else { 3.0 };
        let nx = if positiv(tisch_b) { (tisch_b / z).round() as usize + 1 } else { 400 };
        let ny = if positiv(tisch_h) { (tisch_h / z).round() as usize + 1 } else { 240 };
        Wellen::neu(nx.min(3000), ny.min(3000), rand, z, mm_pro_nm)
    }
    #[inline] pub fn idx(&self, i: usize, j: usize) -> usize { j * self.nx + i }
    /// Tisch-mm -> Zellkoordinaten
    pub fn zelle(&self, p: P2) -> P2 { [self.rand as f64 + p[0] / self.zelle_mm, self.rand as f64 + p[1] / self.zelle_mm] }
    /// Wellenlaenge in Zellen fuer eine echte Wellenlaenge in nm (hoechstens 5 Zellen kurz: Darstellungsgrenze)
    pub fn lambda_zellen(&self, nm: f64) -> f64 { (nm * self.mm_pro_nm / self.zelle_mm).max(5.0) }
    /// Vergroesserungsfaktor des Darstellungstricks (Tisch-Wellenlaenge / echte Wellenlaenge)
    pub fn faktor(&self) -> f64 { self.mm_pro_nm * 1e6 }

    fn pml_sigma(&self, p: f64, n: usize) -> f64 {
        if self.rand == 0 { return 0.0; }
        let d = self.rand as f64;
        let tiefe = if p < d { d - p } else if p > (n - 1) as f64 - d { p - ((n - 1) as f64 - d) } else { 0.0 };
        if tiefe <= 0.0 { return 0.0; }
        let smax = -(3.0 + 1.0) * (1e-6f64).ln() / (2.0 * d);
        smax * (tiefe / d).min(1.0).powi(3)
    }

    /// Update-Koeffizienten aus Material und PML berechnen (nach jeder Materialaenderung)
    pub fn koeffizienten(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let sx: Vec<f64> = (0..nx).map(|i| self.pml_sigma(i as f64, nx)).collect();
        let sxh: Vec<f64> = (0..nx).map(|i| self.pml_sigma(i as f64 + 0.5, nx)).collect();
        let sy: Vec<f64> = (0..ny).map(|j| self.pml_sigma(j as f64, ny)).collect();
        let syh: Vec<f64> = (0..ny).map(|j| self.pml_sigma(j as f64 + 0.5, ny)).collect();
        for j in 0..ny {
            for i in 0..nx {
                let k = j * nx + i;
                let e = self.eps[k].max(1.0) as f64;
                let s = self.sig[k] as f64;
                // E: Verlustrate sigma_e/eps + sigma_pml; angepasst heisst sigma_m/mu = sigma_e/eps
                let se = s / e;
                let q = (se + sx[i]) * S / 2.0;
                self.cxa[k] = ((1.0 - q) / (1.0 + q)) as f32; self.cxb[k] = (S / e / (1.0 + q)) as f32;
                let q = (se + sy[j]) * S / 2.0;
                self.cya[k] = ((1.0 - q) / (1.0 + q)) as f32; self.cyb[k] = (S / e / (1.0 + q)) as f32;
                let q = (se + syh[j]) * S / 2.0;
                self.hxa[k] = ((1.0 - q) / (1.0 + q)) as f32; self.hxb[k] = (S / (1.0 + q)) as f32;
                let q = (se + sxh[i]) * S / 2.0;
                self.hya[k] = ((1.0 - q) / (1.0 + q)) as f32; self.hyb[k] = (S / (1.0 + q)) as f32;
                if self.metall[k] != 0 || i == 0 || j == 0 || i == nx - 1 || j == ny - 1 {
                    self.cxa[k] = 0.0; self.cxb[k] = 0.0; self.cya[k] = 0.0; self.cyb[k] = 0.0;
                    self.ez[k] = 0.0; self.ezx[k] = 0.0; self.ezy[k] = 0.0;
                }
            }
        }
        self.alpha = 1.0 / 64.0;
        if let Some(q) = self.quellen.first() { self.alpha = (S / (2.0 * q.lambda)).clamp(0.002, 0.2) as f32; }
    }

    /// Alle Felder auf null (Material bleibt)
    pub fn felder_leeren(&mut self) {
        for v in [&mut self.ez, &mut self.ezx, &mut self.ezy, &mut self.hx, &mut self.hy, &mut self.iq] { v.iter_mut().for_each(|x| *x = 0.0); }
        for v in [&mut self.hz, &mut self.hzx, &mut self.hzy, &mut self.ex, &mut self.ey, &mut self.ib, &mut self.psi] { v.iter_mut().for_each(|x| *x = 0.0); }
        for d in self.dipole.iter_mut() { d.p = 0.0; }
    }
    /// TE-Polarisation (Hz, Ex, Ey) einschalten bzw. ausschalten (Speicher frei). Ohne TE rechnet das Gitter genau wie vorher.
    pub fn te_setzen(&mut self, an: bool) {
        if an == self.te { return; }
        self.te = an;
        let n = if an { self.nx * self.ny } else { 0 };
        for v in [&mut self.hz, &mut self.hzx, &mut self.hzy, &mut self.ex, &mut self.ey, &mut self.ib, &mut self.psi] { *v = vec![0.0; n]; }
        // iq enthaelt jetzt <Ez^2 + Ex^2 + Ey^2>: neu einschwingen
        self.iq.iter_mut().for_each(|x| *x = 0.0);
    }
    /// Ein Zeitschritt der TE-Polarisation (Leapfrog: erst Hz, dann Ex, Ey, dann Dipole). Gleiche PML-Koeffizienten wie TM:
    /// Ex (Ableitung nach y) daempft mit sigma_y (cya/cyb), Ey mit sigma_x (cxa/cxb), Hz = Hzx + Hzy mit sigma_x bzw. sigma_y
    /// auf Halbzellen (hya/hyb bzw. hxa/hxb). **Modell**: Brechzahl und Metall gelten zellweise (Ex, Ey liegen eine halbe Zelle daneben).
    fn te_schritt(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        // Hz(i+1/2, j+1/2): dHz/dt = dEx/dy - dEy/dx
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let k = j * nx + i;
                let a = self.hya[k] * self.hzx[k] - self.hyb[k] * (self.ey[k + 1] - self.ey[k]);
                let b = self.hxa[k] * self.hzy[k] + self.hxb[k] * (self.ex[k + nx] - self.ex[k]);
                self.hzx[k] = a; self.hzy[k] = b; self.hz[k] = a + b;
            }
        }
        // Ex(i+1/2, j): dEx/dt = dHz/dy ; Ey(i, j+1/2): dEy/dt = -dHz/dx ; Rand bleibt null (Metall)
        for j in 1..ny - 1 {
            for i in 0..nx - 1 {
                let k = j * nx + i;
                self.ex[k] = self.cya[k] * self.ex[k] + self.cyb[k] * (self.hz[k] - self.hz[k - nx]);
            }
        }
        for j in 0..ny - 1 {
            for i in 1..nx - 1 {
                let k = j * nx + i;
                self.ey[k] = self.cxa[k] * self.ey[k] - self.cxb[k] * (self.hz[k] - self.hz[k - 1]);
            }
        }
        // Dipole: Strom J = dp/dt, also Delta E = -Delta p (eps = 1 am Dipol); die Ladung p schwingt um null, darum bleibt kein
        // statisches Restfeld. Je Komponente auf die zwei Gitterpunkte beiderseits des Knotens verteilt (Mitte genau auf dem Knoten).
        let n = self.schritte + 1;
        let puls = self.puls;
        for d in self.dipole.iter_mut() {
            let per = d.lambda;
            let t0 = match puls { Some(p) => p, None => d.start };
            let t = (n.saturating_sub(t0)) as f64 * S;
            let p = if t <= 0.0 { 0.0 } else {
                match puls {
                    Some(_) => { let tau = 1.2 * per; let x = (t - 4.0 * tau) / tau; if x.abs() > 6.0 { 0.0 } else { (-x * x).exp() * (d.omega * t).sin() } }
                    None => { let ton = 3.0 * per; let env = if t < ton { 0.5 * (1.0 - (PI * t / ton).cos()) } else { 1.0 }; env * (d.omega * t).sin() }
                }
            };
            let dp = ((p - d.p) * d.amp) as f32;
            d.p = p;
            let (i, j) = (d.i, d.j);
            if i < 2 || j < 2 || i >= nx - 2 || j >= ny - 2 { continue; }
            let k = j * nx + i;
            let (ax, ay) = (d.achse[0] as f32, d.achse[1] as f32);
            if self.metall[k] != 0 { continue; }
            self.ex[k] -= 0.5 * dp * ax; self.ex[k - 1] -= 0.5 * dp * ax;
            self.ey[k] -= 0.5 * dp * ay; self.ey[k - nx] -= 0.5 * dp * ay;
        }
        // Feldlinien-Stromfunktion
        for (q, h) in self.psi.iter_mut().zip(self.hz.iter()) { *q += S as f32 * h; }
    }
    /// Stromfunktion psi nullen (z. B. nach dem Einschwingen); E-Feldlinien bleiben Hoehenlinien
    pub fn psi_leeren(&mut self) { self.psi.iter_mut().for_each(|x| *x = 0.0); }
    pub fn material_leeren(&mut self) {
        self.eps.iter_mut().for_each(|x| *x = 1.0);
        self.sig.iter_mut().for_each(|x| *x = 0.0);
        self.metall.iter_mut().for_each(|x| *x = 0);
        self.art.iter_mut().for_each(|x| *x = LEER);
    }

    /// Ein Zeitschritt (Leapfrog: erst H, dann E, dann Quellen)
    pub fn schritt(&mut self) {
        let nx = self.nx;
        let ny = self.ny;
        // H-Felder
        for j in 0..ny - 1 {
            let r = j * nx;
            let (ez0, ez1) = (&self.ez[r..r + nx], &self.ez[r + nx..r + 2 * nx]);
            let hx = &mut self.hx[r..r + nx];
            let (a, b) = (&self.hxa[r..r + nx], &self.hxb[r..r + nx]);
            for i in 0..nx { hx[i] = a[i] * hx[i] - b[i] * (ez1[i] - ez0[i]); }
        }
        for j in 0..ny {
            let r = j * nx;
            let ez = &self.ez[r..r + nx];
            let hy = &mut self.hy[r..r + nx];
            let (a, b) = (&self.hya[r..r + nx], &self.hyb[r..r + nx]);
            for i in 0..nx - 1 { hy[i] = a[i] * hy[i] + b[i] * (ez[i + 1] - ez[i]); }
        }
        // E-Feld (aufgespalten), Rand bleibt null
        for j in 1..ny - 1 {
            let r = j * nx;
            let hy = &self.hy[r..r + nx];
            let hx0 = &self.hx[r - nx..r];
            let hx1 = &self.hx[r..r + nx];
            let (xa, xb, ya, yb) = (&self.cxa[r..r + nx], &self.cxb[r..r + nx], &self.cya[r..r + nx], &self.cyb[r..r + nx]);
            let ezx = &mut self.ezx[r..r + nx];
            let ezy = &mut self.ezy[r..r + nx];
            let ez = &mut self.ez[r..r + nx];
            for i in 1..nx - 1 {
                let a = xa[i] * ezx[i] + xb[i] * (hy[i] - hy[i - 1]);
                let b = ya[i] * ezy[i] - yb[i] * (hx1[i] - hx0[i]);
                ezx[i] = a; ezy[i] = b; ez[i] = a + b;
            }
        }
        self.quellen_einspeisen();
        // zeitlich gemittelte Intensitaet
        let al = self.alpha;
        if !self.te {
            for (q, e) in self.iq.iter_mut().zip(self.ez.iter()) { *q += al * (e * e - *q); }
        } else {
            self.te_schritt();
            // |E|^2 = Ez^2 + Ex^2 + Ey^2 und Hz^2 in der Zellmitte (Mittel der Nachbarn auf dem versetzten Gitter)
            for j in 1..ny {
                for i in 1..nx {
                    let k = j * nx + i;
                    let (exm, eym) = (0.5 * (self.ex[k] + self.ex[k - 1]), 0.5 * (self.ey[k] + self.ey[k - nx]));
                    let hm = 0.25 * (self.hz[k] + self.hz[k - 1] + self.hz[k - nx] + self.hz[k - nx - 1]);
                    let e2 = self.ez[k] * self.ez[k] + exm * exm + eym * eym;
                    self.iq[k] += al * (e2 - self.iq[k]);
                    self.ib[k] += al * (hm * hm - self.ib[k]);
                }
            }
        }
        self.schritte += 1;
    }
    pub fn schritte_n(&mut self, n: u32) { for _ in 0..n.min(100000) { self.schritt(); } }

    fn quellen_einspeisen(&mut self) {
        let n = self.schritte + 1;
        for q in &self.quellen {
            let per = q.lambda; // Periode in Zeiteinheiten (c = 1)
            let f = |t: f64| -> f64 {
                if t < 0.0 { return 0.0; }
                match self.puls {
                    Some(_) => { let tau = 1.2 * per; let x = (t - 4.0 * tau) / tau; if x.abs() > 6.0 { 0.0 } else { (-x * x).exp() * (q.omega * t).sin() } }
                    None => { let ton = 3.0 * per; let env = if t < ton { 0.5 * (1.0 - (PI * t / ton).cos()) } else { 1.0 }; env * (q.omega * t).sin() }
                }
            };
            let t0 = match self.puls { Some(p) => p, None => q.start };
            let t = (n.saturating_sub(t0)) as f64 * S;
            let v = f(t) as f32;
            // Rueckwaertige Zwillingsquelle eine Zelle dahinter, eine Laufzeit spaeter und mit Gegenzeichen: loescht die Welle nach hinten
            let vh = -(f(t - q.verz)) as f32;
            for &(k, g) in &q.vorne { let k = k as usize; let d = v * g; self.ez[k] += d; self.ezx[k] += d * 0.5; self.ezy[k] += d * 0.5; }
            if vh != 0.0 { for &(k, g) in &q.hinten { let k = k as usize; let d = vh * g; self.ez[k] += d; self.ezx[k] += d * 0.5; self.ezy[k] += d * 0.5; } }
        }
    }

    /// Feldenergie (diskret): 1/2 Summe eps Ez^2 + Hx^2 + Hy^2
    pub fn energie(&self) -> f64 {
        let mut w = 0.0;
        for k in 0..self.ez.len() { w += self.eps[k] as f64 * (self.ez[k] as f64).powi(2) + (self.hx[k] as f64).powi(2) + (self.hy[k] as f64).powi(2); }
        if self.te { for k in 0..self.hz.len() { w += self.eps[k] as f64 * ((self.ex[k] as f64).powi(2) + (self.ey[k] as f64).powi(2)) + (self.hz[k] as f64).powi(2); } }
        0.5 * w
    }

    /// Hertzscher Dipol bei p (Zellen) mit Achse unter dem Winkel `winkel` (rad); schaltet die TE-Rechnung ein
    pub fn quelle_dipol(&mut self, id: i64, p: P2, winkel: f64, nm: f64) {
        let lambda = self.lambda_zellen(nm);
        let omega = 2.0 * PI / lambda;
        let i = p[0].round().clamp(2.0, (self.nx - 3) as f64) as usize;
        let j = p[1].round().clamp(2.0, (self.ny - 3) as f64) as usize;
        // Amplitude so, dass je Schritt hoechstens rund 1 eingespeist wird (wie bei den anderen weichen Quellen)
        let amp = 1.0 / (omega * S);
        self.dipole.push(Dipol { id, nm, lambda, omega, start: self.schritte, i, j, achse: [winkel.cos(), winkel.sin()], p: 0.0, amp });
        self.te_setzen(true);
    }
    /// Abstrahlcharakteristik des ersten Dipols: zeitlich gemitteltes Hz^2 (~ Strahlungsintensitaet, im Fernfeld S = E x H mit
    /// |E| = |Hz|) auf einem Kreis mit Radius r (Zellen), n Winkel theta = 2 pi k / n, gemessen von der Dipolachse aus. Bilinear interpoliert.
    pub fn dipol_kennlinie(&mut self, n: usize, r: f64) -> usize {
        self.kennlinie.clear();
        let d = match self.dipole.first() { Some(d) => d.clone(), None => return 0 };
        if !self.te || !(r.is_finite() && r > 0.0) { return 0; }
        let w0 = d.achse[1].atan2(d.achse[0]);
        for k in 0..n.min(4096) {
            let th = 2.0 * PI * k as f64 / n as f64 + w0;
            let (x, y) = (d.i as f64 + r * th.cos(), d.j as f64 + r * th.sin());
            if x < 1.0 || y < 1.0 || x >= (self.nx - 2) as f64 || y >= (self.ny - 2) as f64 { self.kennlinie.push(f32::NAN); continue; }
            let (i, j) = (x.floor() as usize, y.floor() as usize); let (fx, fy) = (x - i as f64, y - j as f64);
            let g = |i: usize, j: usize| self.ib[j * self.nx + i] as f64;
            let v = g(i, j) * (1.0 - fx) * (1.0 - fy) + g(i + 1, j) * fx * (1.0 - fy) + g(i, j + 1) * (1.0 - fx) * fy + g(i + 1, j + 1) * fx * fy;
            self.kennlinie.push(v as f32);
        }
        self.kennlinie.len()
    }

    // ------------------------------------------------------------ Malen (Zellkoordinaten)
    fn bbox(&self, pts: &[P2], rand: f64) -> (usize, usize, usize, usize) {
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in pts { x0 = x0.min(p[0]); x1 = x1.max(p[0]); y0 = y0.min(p[1]); y1 = y1.max(p[1]); }
        let c = |v: f64, n: usize| -> usize { if !v.is_finite() { 0 } else { v.max(1.0).min((n - 2) as f64) as usize } };
        (c((x0 - rand).floor(), self.nx), c((x1 + rand).ceil(), self.nx), c((y0 - rand).floor(), self.ny), c((y1 + rand).ceil(), self.ny))
    }
    /// Bedeckter Anteil der Zelle (4 x 4 Teilproben)
    fn anteil(i: usize, j: usize, innen: &dyn Fn(P2) -> bool) -> f64 {
        let mut z = 0;
        for a in 0..4 { for b in 0..4 {
            if innen([i as f64 + (a as f64 + 0.5) / 4.0 - 0.5, j as f64 + (b as f64 + 0.5) / 4.0 - 0.5]) { z += 1; }
        } }
        z as f64 / 16.0
    }
    /// Glas malen: eps der Zelle wird anteilig gemischt
    pub fn glas_form(&mut self, pts: &[P2], n: f64, innen: &dyn Fn(P2) -> bool, art: u8) {
        if !(n.is_finite() && n >= 1.0 && n < 10.0) { return; }
        let (i0, i1, j0, j1) = self.bbox(pts, 1.0);
        let e = n * n;
        for j in j0..=j1 { for i in i0..=i1 {
            let f = Self::anteil(i, j, innen);
            if f <= 0.0 { continue; }
            let k = self.idx(i, j);
            self.eps[k] = (self.eps[k] as f64 * (1.0 - f) + e * f) as f32;
            if self.art[k] == LEER || f > 0.5 { self.art[k] = art; }
        } }
    }
    pub fn glas_polygon(&mut self, ecken: &[P2], n: f64) {
        let e = ecken.to_vec();
        let innen = move |p: P2| -> bool {
            let m = e.len(); let (mut pos, mut neg) = (false, false);
            for a in 0..m { let b = (a + 1) % m; let c = (e[b][0] - e[a][0]) * (p[1] - e[a][1]) - (e[b][1] - e[a][1]) * (p[0] - e[a][0]); if c > 0.0 { pos = true } else if c < 0.0 { neg = true } }
            !(pos && neg)
        };
        self.glas_form(ecken, n, &innen, GLAS);
    }
    pub fn glas_kreis(&mut self, c: P2, r: f64, n: f64) {
        let innen = move |p: P2| -> bool { let d = sub(p, c); dot(d, d) <= r * r };
        self.glas_form(&[[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]], n, &innen, GLAS);
    }
    /// Band um die Strecke a-b mit halber Dicke `halb`
    fn band(a: P2, b: P2, halb: f64) -> (impl Fn(P2) -> bool, Vec<P2>) {
        let d = sub(b, a); let l = dot(d, d).sqrt().max(1e-9); let t = [d[0] / l, d[1] / l];
        let f = move |p: P2| -> bool { let q = sub(p, a); let u = dot(q, t); let v = -q[0] * t[1] + q[1] * t[0]; u >= 0.0 && u <= l && v.abs() <= halb };
        (f, vec![a, b])
    }
    /// Metall (perfekter Leiter) auf allen Zellen, deren Mitte in der Form liegt
    pub fn metall_form(&mut self, pts: &[P2], innen: &dyn Fn(P2) -> bool) {
        let (i0, i1, j0, j1) = self.bbox(pts, 2.0);
        for j in j0..=j1 { for i in i0..=i1 {
            if innen([i as f64, j as f64]) { let k = self.idx(i, j); self.metall[k] = 1; self.art[k] = METALL; }
        } }
    }
    pub fn metall_band(&mut self, a: P2, b: P2, halb: f64) { let (f, p) = Self::band(a, b, halb); self.metall_form(&p, &f); }
    /// Schlucker (angepasster Absorber) mit Rate sigma; anteilig ueber die Zellflaeche
    pub fn schlucker_form(&mut self, pts: &[P2], sigma: f64, innen: &dyn Fn(P2) -> bool, art: u8) {
        if !(sigma.is_finite() && sigma > 0.0) { return; }
        let (i0, i1, j0, j1) = self.bbox(pts, 1.0);
        for j in j0..=j1 { for i in i0..=i1 {
            let f = Self::anteil(i, j, innen);
            if f <= 0.0 { continue; }
            let k = self.idx(i, j);
            self.sig[k] += (sigma * f) as f32;
            if f > 0.4 && self.art[k] != METALL { self.art[k] = art; }
        } }
    }
    pub fn schlucker_band(&mut self, a: P2, b: P2, halb: f64, sigma: f64, art: u8) { let (f, p) = Self::band(a, b, halb); self.schlucker_form(&p, sigma, &f, art); }

    /// Strahlquelle: weiche Linienquelle quer zur Richtung, Gauss-Profil exp(-s^2/w0^2) (w0 = Radius bei 1/e^2 der Intensitaet).
    /// Mitte und Masse in Zellen, Richtung in rad.
    pub fn quelle_strahl(&mut self, id: i64, mitte: P2, richtung: f64, nm: f64, w0: f64) {
        let lambda = self.lambda_zellen(nm);
        let d = [richtung.cos(), richtung.sin()];
        let nrm = [-d[1], d[0]];
        let w0 = w0.max(0.5);
        let smax = (2.3 * w0).min(4.0 * (self.nx + self.ny) as f64);
        let mut vorne = Vec::new(); let mut hinten = Vec::new();
        let mut s = -smax;
        while s <= smax {
            let g = (-(s * s) / (w0 * w0)).exp() * 0.5;
            let p = [mitte[0] + nrm[0] * s, mitte[1] + nrm[1] * s];
            self.ablage(&mut vorne, p, g);
            self.ablage(&mut hinten, [p[0] - d[0], p[1] - d[1]], g);
            s += 0.5;
        }
        let verz = { let i = mitte[0].round().clamp(0.0, (self.nx - 1) as f64) as usize; let j = mitte[1].round().clamp(0.0, (self.ny - 1) as f64) as usize; (self.eps[self.idx(i, j)].max(1.0) as f64).sqrt() };
        self.quellen.push(Quelle { id, nm, lambda, omega: 2.0 * PI / lambda, start: self.schritte, verz, vorne, hinten, schluessel: [mitte[0], mitte[1], richtung, nm, w0, verz] });
    }
    /// Punktquelle (Zylinderwelle) bei p (Zellen)
    pub fn quelle_punkt(&mut self, id: i64, p: P2, nm: f64) {
        let lambda = self.lambda_zellen(nm);
        let mut vorne = Vec::new();
        self.ablage(&mut vorne, p, 1.0);
        self.quellen.push(Quelle { id, nm, lambda, omega: 2.0 * PI / lambda, start: self.schritte, verz: 1.0, vorne, hinten: Vec::new(), schluessel: [p[0], p[1], 0.0, nm, 0.0, 2.0] });
    }
    /// bilinear auf vier Nachbarzellen verteilen (nur im Inneren, nicht auf Metall)
    fn ablage(&self, v: &mut Vec<(u32, f32)>, p: P2, g: f64) {
        if !(p[0].is_finite() && p[1].is_finite()) { return; }
        let (i0, j0) = (p[0].floor(), p[1].floor());
        if i0 < 1.0 || j0 < 1.0 || i0 >= (self.nx - 2) as f64 || j0 >= (self.ny - 2) as f64 { return; }
        let (fx, fy) = (p[0] - i0, p[1] - j0);
        let (i0, j0) = (i0 as usize, j0 as usize);
        for (di, dj, w) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            if w * g < 1e-7 { continue; }
            v.push(((self.idx(i0 + di, j0 + dj)) as u32, (w * g) as f32));
        }
    }

    /// Schirm: angepasster Schlucker als Band; gemessen wird knapp vor beiden Seiten (das Groessere zaehlt)
    pub fn schirm(&mut self, id: i64, a: P2, b: P2, laenge_mm: f64) {
        let halb = 2.5;
        self.schlucker_band(a, b, halb, 0.6, SCHIRM);
        let d = sub(b, a); let l = dot(d, d).sqrt().max(1e-9); let t = [d[0] / l, d[1] / l]; let nrm = [-t[1], t[0]];
        let mut proben = Vec::with_capacity(BINS);
        let off = halb + 1.5;
        for k in 0..BINS {
            let u = (k as f64 + 0.5) / BINS as f64 * l;
            let p = [a[0] + t[0] * u, a[1] + t[1] * u];
            let z = |p: P2| -> u32 { let i = p[0].round().clamp(0.0, (self.nx - 1) as f64) as usize; let j = p[1].round().clamp(0.0, (self.ny - 1) as f64) as usize; self.idx(i, j) as u32 };
            proben.push([z([p[0] + nrm[0] * off, p[1] + nrm[1] * off]), z([p[0] - nrm[0] * off, p[1] - nrm[1] * off])]);
        }
        self.schirme.push(Schirm { id, proben, laenge_mm });
    }
    /// Profile aller Schirme neu fuellen: je Schirm [id, BINS Werte <Ez^2>]
    pub fn profile_fuellen(&mut self) -> usize {
        self.profile.clear();
        for s in &self.schirme {
            self.profile.push(s.id as f32);
            for p in &s.proben { self.profile.push(self.iq[p[0] as usize].max(self.iq[p[1] as usize])); }
        }
        self.schirme.len()
    }

    // ------------------------------------------------------------ Aufbau aus den Optik-Datensaetzen (mm, rad)
    /// Bauteile des Optik-Tisches als Materialien und Quellen auf das Gitter malen. Felder laufen weiter;
    /// unveraenderte Quellen behalten ihre Phase.
    pub fn aufbau(&mut self, elemente: &[Element]) {
        // Referenzwellenlaenge: erste Quelle; jede Quelle leuchtet in ihrer staerksten Linie
        let nm = elemente.iter().find_map(|e| quell_nm(e)).unwrap_or(550.0);
        self.aufbau_farbe(elemente, nm, &|e: &Element| quell_nm(e).map(|n| Some((n, 1.0))).ok_or(()));
    }
    /// Aufbau fuer einen Farbkanal: Brechzahlen, Filter usw. bei `nm`; `quelle` sagt je Quell-Element,
    /// ob und mit welcher Wellenlaenge und Amplitude es in diesem Kanal leuchtet (Err = ungueltig, Ok(None) = nicht in diesem Kanal).
    pub fn aufbau_farbe(&mut self, elemente: &[Element], nm: f64, quelle: &dyn Fn(&Element) -> Result<Option<(f64, f64)>, ()>) {
        let alte = std::mem::take(&mut self.quellen);
        let alte_d = std::mem::take(&mut self.dipole);
        self.schirme.clear();
        self.material_leeren();
        self.verworfen = 0;
        self.nm_ref = if nm.is_finite() && nm > 0.0 { nm.clamp(200.0, 2500.0) } else { 550.0 };
        let nm = self.nm_ref;
        let z = self.zelle_mm;
        // Glas mit ausgeglichener Gitter-Dispersion (siehe n_ausgleich); die Form (Linsenradius) rechnet mit dem echten n
        let lam0 = self.lambda_zellen(nm);
        let ng = move |n: f64| n_ausgleich(n, lam0);
        // erst Glas, dann Schlucker, dann Metall, zuletzt Quellen (die Metall meiden)
        for stufe in 0..4 {
            for el in elemente {
                if !endlich(&[el.x, el.y, el.w]) { if stufe == 0 { self.verworfen += 1; } continue; }
                let m = self.zelle([el.x, el.y]);
                let t = [el.w.cos(), el.w.sin()];
                let nrm = [-t[1], t[0]];
                let at = |u: f64, v: f64| -> P2 { [m[0] + t[0] * u + nrm[0] * v, m[1] + t[1] * u + nrm[1] * v] };
                let ok = match (stufe, el.typ) {
                    // ---- Glas
                    (0, 5) => {
                        let n = glas::brechzahl(el.c.round() as i32, nm);
                        if !(positiv(el.a) && el.b.is_finite() && el.b.abs() > 1e-6 && n > 1.0) { false } else {
                            // Form nach der Linsenmacherformel fuer duenne Linsen: 1/f = (n-1) * 2/R (bikonvex/bikonkav, **Modell**)
                            let h = el.a / 2.0 / z;
                            let r = (2.0 * el.b.abs() * (n - 1.0) / z).max(h * 1.02);
                            let sag = |v: f64| r - (r * r - v * v).max(0.0).sqrt();
                            let konvex = el.b > 0.0;
                            let innen = move |p: P2| -> bool {
                                let q = sub(p, m); let v = dot(q, t); let u = dot(q, nrm);
                                if v.abs() > h { return false; }
                                let hd = if konvex { 0.5 + sag(h) - sag(v) } else { 1.0 + sag(v) };
                                u.abs() <= hd
                            };
                            let dick = 1.0 + sag(h);
                            self.glas_form(&[at(-h, -dick), at(h, dick), at(-h, dick), at(h, -dick)], ng(n), &innen, GLAS); true
                        }
                    }
                    (0, 6) => {
                        let n = glas::brechzahl(el.c.round() as i32, nm);
                        if !(positiv(el.a) && n > 1.0) { false } else {
                            let r = el.a / 3f64.sqrt() / z;
                            let e: Vec<P2> = (0..3).map(|k| { let w = el.w + k as f64 * 2.0 * PI / 3.0; [m[0] + r * w.cos(), m[1] + r * w.sin()] }).collect();
                            self.glas_polygon(&e, ng(n)); true
                        }
                    }
                    (0, 7) | (0, 19) => {
                        let n = if el.typ == 19 { kristall::calcit(nm).0 } else { glas::brechzahl(el.c.round() as i32, nm) };
                        if !(positiv(el.a) && positiv(el.b) && n > 1.0) { false } else {
                            let (ha, hb) = (el.a / 2.0 / z, el.b / 2.0 / z);
                            self.glas_polygon(&[at(-ha, -hb), at(ha, -hb), at(ha, hb), at(-ha, hb)], ng(n)); true
                        }
                    }
                    (0, 15) => {
                        let g = if el.c.is_finite() { el.c.round() as i32 } else { 3 };
                        let n = glas::brechzahl(g, nm);
                        if !(positiv(el.a) && n > 1.0) { false } else { self.glas_kreis(m, el.a / z, ng(n)); true }
                    }
                    (0, 16) => {
                        // Luft/Nebel: **Darstellungstrick** zufaellig verteilte kleine Glaskoerner (n = 1,5, eine Zelle), Dichte ~ Streustaerke;
                        // Streuung entsteht daraus von selbst. Feste Zufallsfolge aus der id, damit nichts flackert.
                        if !(positiv(el.a) && positiv(el.b) && el.c.is_finite() && el.c >= 0.0) { false } else {
                            let (ha, hb) = (el.a / 2.0 / z, el.b / 2.0 / z);
                            let anzahl = ((4.0 * ha * hb) * (el.c * 0.004).min(0.2)) as usize;
                            let mut s = (el.id as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03;
                            let mut zufall = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
                            for _ in 0..anzahl.min(20000) {
                                let p = at((zufall() * 2.0 - 1.0) * ha, (zufall() * 2.0 - 1.0) * hb);
                                let (i, j) = (p[0].round(), p[1].round());
                                if i >= 1.0 && j >= 1.0 && i < (self.nx - 1) as f64 && j < (self.ny - 1) as f64 { let k = self.idx(i as usize, j as usize); self.eps[k] = 2.25; self.art[k] = GLAS; }
                            }
                            true
                        }
                    }
                    (0, 14) => {
                        // Strahlteiler: **Modell** duenne Schicht (1 Zelle) mit so hoher Brechzahl, dass senkrecht der Reflexionsgrad R entsteht.
                        // Duenne Schicht (Dicke d, Phase delta = 2 pi n d / lambda): R = (n^2-1)^2 sin^2 delta / (4 n^2 + (n^2-1)^2 sin^2 delta).
                        let r_soll = if el.b.is_finite() { el.b.clamp(0.0, 1.0) } else { 0.5 };
                        if !positiv(el.a) { false } else {
                            let h = el.a / 2.0 / z;
                            let lam = self.lambda_zellen(nm);
                            let n = teiler_n(r_soll, lam);
                            match n {
                                Some(n) => { if n > 1.0001 { let (f, _) = Self::band(at(-h, 0.0), at(h, 0.0), 0.5); self.glas_form(&[at(-h, -1.0), at(h, 1.0)], n, &f, TEILER); } }
                                None => { self.metall_band(at(-h, 0.0), at(h, 0.0), 1.0); }
                            }
                            true
                        }
                    }
                    // ---- Schlucker
                    (1, 8) => {
                        // Farbfilter: Durchlass Gauss um b mit Halbwertsbreite c -> Intensitaets-Transmission T, Schicht 4 Zellen dick
                        if !(positiv(el.a) && el.b.is_finite() && positiv(el.c)) { false } else {
                            let sg = el.c / 2.354820045;
                            let tr = (-(nm - el.b).powi(2) / (2.0 * sg * sg)).exp();
                            let h = el.a / 2.0 / z;
                            self.schlucker_band(at(-h, 0.0), at(h, 0.0), 2.0, sigma_fuer(tr, 4.0), SCHLUCKER); true
                        }
                    }
                    (1, 9) => {
                        // Polfilter: gerechnet wird nur E senkrecht zum Tisch (Winkel 90 Grad zur Tischebene): T = sin^2(Achse)
                        if !(positiv(el.a) && el.b.is_finite()) { false } else {
                            let tr = el.b.sin().powi(2);
                            let h = el.a / 2.0 / z;
                            self.schlucker_band(at(-h, 0.0), at(h, 0.0), 2.0, sigma_fuer(tr, 4.0), SCHLUCKER); true
                        }
                    }
                    (1, 13) | (1, 18) => {
                        if !positiv(el.a) { false } else { let h = el.a / 2.0 / z; self.schlucker_band(at(-h, 0.0), at(h, 0.0), 2.0, 1.0, SCHLUCKER); true }
                    }
                    (1, 17) => {
                        // Leuchtstoff: schluckt unterhalb der Kante (das Leuchten in neuer Farbe rechnet der Wellenmodus nicht)
                        if !(positiv(el.a) && positiv(el.b)) { false } else {
                            let h = el.a / 2.0 / z;
                            if nm < el.b { self.schlucker_band(at(-h, 0.0), at(h, 0.0), 2.0, 1.0, SCHLUCKER); }
                            else { let (f, _) = Self::band(at(-h, 0.0), at(h, 0.0), 2.0); self.glas_form(&[at(-h, -2.0), at(h, 2.0)], 1.0, &f, SCHLUCKER); }
                            true
                        }
                    }
                    (1, 12) => {
                        if !positiv(el.a) { false } else {
                            let r = el.a / z;
                            let innen = move |p: P2| -> bool { let d = sub(p, m); dot(d, d) <= r * r };
                            self.schlucker_form(&[[m[0] - r, m[1] - r], [m[0] + r, m[1] + r]], 1.0, &innen, SCHLUCKER); true
                        }
                    }
                    (1, 11) => {
                        if !positiv(el.a) { false } else { let h = el.a / 2.0 / z; self.schirm(el.id, at(-h, 0.0), at(h, 0.0), el.a); true }
                    }
                    // ---- Metall
                    (2, 3) => { if !positiv(el.a) { false } else { let h = el.a / 2.0 / z; self.metall_band(at(-h, 0.0), at(h, 0.0), 1.0); true } }
                    (2, 4) => {
                        // Hohlspiegel: Kreisbogen mit Radius 2f (Scheitel in der Mitte, Mittelpunkt auf der Seite +Normale bei f > 0)
                        if !(positiv(el.a) && el.b.is_finite() && el.b.abs() > 1e-6) { false } else {
                            let h = el.a / 2.0 / z;
                            let rc = (2.0 * el.b.abs() / z).max(h * 1.01);
                            let sgn = el.b.signum();
                            let c = [m[0] + nrm[0] * rc * sgn, m[1] + nrm[1] * rc * sgn];
                            let innen = move |p: P2| -> bool {
                                let q = sub(p, m); let v = dot(q, t);
                                if v.abs() > h { return false; }
                                let d = sub(p, c); let r = dot(d, d).sqrt();
                                (r - rc).abs() <= 1.0 && dot(d, sub(m, c)) > 0.0
                            };
                            let sag = rc - (rc * rc - h * h).max(0.0).sqrt() + 2.0;
                            self.metall_form(&[at(-h, -sag * sgn), at(h, sag * sgn), at(-h, sag), at(h, -sag)], &innen); true
                        }
                    }
                    (2, 10) => {
                        // Spalt/Gitter: Metallblende der Laenge a mit n Oeffnungen der Breite b (um), Abstand g (um), mit dem Faktor vergroessert
                        if !(positiv(el.a) && el.b.is_finite() && positiv(el.c) && positiv(el.d)) { false } else {
                            let h = el.a / 2.0 / z;
                            let nsp = el.b.round().clamp(1.0, 2000.0) as usize;
                            let um = self.mm_pro_nm * 1000.0 / z; // Zellen je Mikrometer
                            let (b, g) = (el.c * um, el.d * um);
                            // Welcher-Weg-Modell (el.e = 1): in diesem Gitter ist nur die Oeffnung nur_spalt offen
                            let nur = if el.e.is_finite() && el.e > 0.5 { self.nur_spalt } else { None };
                            let innen = move |p: P2| -> bool {
                                let q = sub(p, m); let v = dot(q, t); let u = dot(q, nrm);
                                if v.abs() > h || u.abs() > 1.0 { return false; }
                                for k in 0..nsp { if nur.map_or(false, |s| s != k) { continue; } let vk = (k as f64 - (nsp - 1) as f64 / 2.0) * g; if (v - vk).abs() < b / 2.0 { return false; } }
                                true
                            };
                            self.metall_form(&[at(-h, -2.0), at(h, 2.0)], &innen); true
                        }
                    }
                    // ---- Quellen
                    (3, 1) | (3, 2) | (3, 20) | (3, 21) => {
                        match quelle(el) {
                            Err(()) => false,
                            Ok(None) => true,
                            Ok(Some((qnm, amp))) => {
                                let qnm = qnm.clamp(200.0, 2500.0);
                                let lam = self.lambda_zellen(qnm);
                                let vorher = self.quellen.len();
                                match el.typ {
                                    1 => { let w0 = if el.c.is_finite() && el.c > 0.0 { (el.c / 2.0 / z).max(1.5 * lam) } else { 2.0 * lam }; self.quelle_strahl(el.id, m, el.w, qnm, w0); }
                                    2 => { let w0 = if el.b.is_finite() && el.b > 0.0 { (el.b / 2.0 / z).max(2.0 * lam) } else { 2.0 * lam }; self.quelle_strahl(el.id, m, el.w, qnm, w0); }
                                    _ => { let p = if el.typ == 20 && el.a.is_finite() { at(0.0, el.a / z) } else { m }; self.quelle_punkt(el.id, p, qnm); }
                                }
                                if amp.is_finite() && (amp - 1.0).abs() > 1e-12 {
                                    let a = amp.clamp(0.0, 100.0) as f32;
                                    for q in self.quellen[vorher..].iter_mut() { for v in q.vorne.iter_mut().chain(q.hinten.iter_mut()) { v.1 *= a; } q.schluessel[5] += amp * 1e3; }
                                }
                                true
                            }
                        }
                    }
                    (3, 22) => {
                        // Hertzscher Dipol (Achse = Richtung des Bauteils), nur im Wellenmodus
                        match quelle(el) {
                            Err(()) => false,
                            Ok(None) => true,
                            Ok(Some((qnm, _))) => { self.quelle_dipol(el.id, m, el.w, qnm.clamp(200.0, 2500.0)); true }
                        }
                    }
                    (s, typ) => {
                        // Elemente der anderen Stufen hier still uebergehen; unbekannte Typen einmal zaehlen
                        let bekannt = matches!(typ, 1..=22);
                        if s == 0 && !bekannt { self.verworfen += 1; }
                        true
                    }
                };
                if !ok { self.verworfen += 1; }
            }
        }
        // Quellen, die sich nicht geaendert haben, behalten ihre Startzeit (keine neue Einschaltrampe)
        for q in self.quellen.iter_mut() {
            if let Some(a) = alte.iter().find(|a| a.id == q.id && a.schluessel.iter().zip(q.schluessel.iter()).all(|(x, y)| (x - y).abs() < 1e-6)) { q.start = a.start; }
        }
        for d in self.dipole.iter_mut() {
            if let Some(a) = alte_d.iter().find(|a| a.id == d.id && a.i == d.i && a.j == d.j && (a.nm - d.nm).abs() < 1e-9 && (a.achse[0] - d.achse[0]).abs() < 1e-9 && (a.achse[1] - d.achse[1]).abs() < 1e-9) { d.start = a.start; d.p = a.p; }
        }
        if self.dipole.is_empty() { self.te_setzen(false); }
        // Quellanteile auf Metall entfernen
        let met = &self.metall;
        for q in self.quellen.iter_mut() { q.vorne.retain(|&(k, _)| met[k as usize] == 0); q.hinten.retain(|&(k, _)| met[k as usize] == 0); }
        self.koeffizienten();
    }
}

/// Wellenlaenge (nm) einer Quelle im Datensatz: Laser a; Lampe/Gegenstand staerkste Linie; Punktquelle (21) a
pub fn quell_nm(el: &Element) -> Option<f64> {
    let aus_spektrum = |a: f64| -> Option<f64> {
        if !a.is_finite() { return None; }
        let sp = spektrum::spektrum(a.round() as i32)?;
        sp.iter().filter(|p| p.0 >= 380.0 && p.0 <= 750.0).fold(None, |m: Option<(f64, f64)>, p| match m { Some(q) if q.1 >= p.1 => Some(q), _ => Some(*p) }).map(|p| p.0)
    };
    match el.typ {
        1 | 21 | 22 => if el.a.is_finite() && el.a > 0.0 { Some(el.a.clamp(200.0, 2500.0)) } else { None },
        2 => aus_spektrum(el.a),
        20 => aus_spektrum(if el.b.is_finite() { el.b } else { 0.0 }),
        _ => None,
    }
}

/// Ausgleich der Gitter-Dispersion fuer Glas. Im Yee-Gitter laeuft eine Welle langsamer als c, und zwar umso mehr, je weniger
/// Zellen auf eine Wellenlaenge kommen (Dispersionsrelation in einer Dimension: sin(w dt/2) = (c dt / (n dx)) sin(k dx/2),
/// Taflove & Hagness Kap. 4.3). Im Glas ist die Wellenlaenge um n kuerzer, der Fehler dort also groesser: Ohne Ausgleich
/// waere das Glas fuer Blau (450 nm, 11 Zellen) scheinbar staerker brechend als in Wirklichkeit, die Dispersion eines SF11-Prismas
/// fast doppelt so gross. **Modell-Korrektur**: Wir setzen im Gitter die Brechzahl n_gitter so, dass das Verhaeltnis der Gitter-
/// Wellenzahlen k_Glas / k_Luft genau das echte n ist (exakt fuer achsenparallele Ausbreitung, schraeg bleibt ein kleiner Rest).
/// lam = Vakuum-Wellenlaenge in Zellen.
pub fn n_ausgleich(n: f64, lam: f64) -> f64 {
    if !(n.is_finite() && n > 1.0 && lam.is_finite() && lam > 2.0) { return n; }
    let w = 2.0 * PI / lam;
    let s = (w * S / 2.0).sin();
    let k_luft = 2.0 * (s / S).clamp(-1.0, 1.0).asin();
    let halb = (n * k_luft / 2.0).min(0.47 * PI);
    let ng = S * halb.sin() / s;
    if ng.is_finite() && ng >= 1.0 { ng } else { n }
}

/// Rate eines angepassten Schluckers, damit eine Schicht der Dicke d (Zellen) die Intensitaet auf T daempft:
/// Amplitude ~ exp(-sigma x) (angepasst: k = omega - i sigma bei c = 1), also T = exp(-2 sigma d). Hoechstens 1,2 (sonst Gitterreflexe).
pub fn sigma_fuer(t: f64, d: f64) -> f64 {
    if !(t.is_finite()) || t >= 0.999 { return 0.0; }
    (-(t.max(1e-12)).ln() / (2.0 * d)).min(1.2)
}

/// Brechzahl einer 1 Zelle dicken Schicht mit Reflexionsgrad r bei Wellenlaenge lam (Zellen); None = mehr als moeglich (dann Metall)
pub fn teiler_n(r: f64, lam: f64) -> Option<f64> {
    let rf = |n: f64| { let d = 2.0 * PI * n / lam; let a = (n * n - 1.0).powi(2) * d.sin().powi(2); a / (4.0 * n * n + a) };
    if r <= 1e-4 { return Some(1.0); }
    let nmax = lam / 4.0;
    if nmax <= 1.0 || rf(nmax) < r { return if r > 0.97 { None } else { Some(nmax.max(1.0)) }; }
    let (mut a, mut b) = (1.0, nmax);
    for _ in 0..60 { let c = 0.5 * (a + b); if rf(c) < r { a = c } else { b = c } }
    Some(0.5 * (a + b))
}

// ------------------------------------------------------------ Mehrere Farben
/// Hoechstens so viele Farbkanaele (je ein eigenes Gitter)
pub const MAX_KANAELE: usize = 3;
/// Stuetzwellenlaengen fuer weisses Licht (nm): **Modell**. Ein Kontinuum wird durch drei Farben ersetzt, je eine fuer den
/// blauen (380..500 nm), gruenen (500..590 nm) und roten Teil (590..750 nm); jede bekommt die Leistung ihres Bandes.
pub const WEISS_NM: [f64; 3] = [450.0, 550.0, 630.0];
const WEISS_GRENZEN: [f64; 4] = [380.0, 500.0, 590.0, 750.0];
/// Linien, die naeher als das beieinander liegen, teilen sich einen Kanal (nm)
pub const KANAL_FANG_NM: f64 = 12.0;

/// Farbanteile einer Quelle: Liste (Wellenlaenge nm, relative Intensitaet, staerkster Anteil = 1).
/// Laser und Punktquelle: eine Linie. Linienlampe: die bis zu drei staerksten sichtbaren Linien (ab 10 % der staerksten).
/// Kontinuum (Sonne, Gluehlampe): drei Stuetzwellenlaengen WEISS_NM mit der Leistung des jeweiligen Bandes (**Modell**).
pub fn quell_anteile(el: &Element) -> Option<Vec<(f64, f64)>> {
    let art = match el.typ { 1 | 21 | 22 => return quell_nm(el).map(|n| vec![(n, 1.0)]), 2 => el.a, 20 => if el.b.is_finite() { el.b } else { 0.0 }, _ => return None };
    if !art.is_finite() { return None; }
    let sp = spektrum::spektrum(art.round() as i32)?;
    let sicht: Vec<(f64, f64)> = sp.iter().cloned().filter(|p| p.0 >= 380.0 && p.0 <= 750.0 && p.1 > 0.0).collect();
    if sicht.is_empty() { return None; }
    let mut v: Vec<(f64, f64)> = if sicht.len() > 12 {
        // Kontinuum: Bandleistungen
        (0..3).map(|b| (WEISS_NM[b], sicht.iter().filter(|p| p.0 >= WEISS_GRENZEN[b] && p.0 < WEISS_GRENZEN[b + 1]).map(|p| p.1).sum::<f64>())).filter(|p| p.1 > 0.0).collect()
    } else {
        // Linien: nahe Linien zusammenfassen (gewichtete Mitte), dann die staerksten drei
        let mut l = sicht.clone();
        l.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut g: Vec<(f64, f64)> = Vec::new();
        for p in l {
            if let Some(q) = g.iter_mut().find(|q| (q.0 - p.0).abs() < KANAL_FANG_NM) { let s = q.1 + p.1; q.0 = (q.0 * q.1 + p.0 * p.1) / s; q.1 = s; } else { g.push(p); }
        }
        g.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let m = g[0].1;
        g.into_iter().filter(|p| p.1 >= 0.1 * m).take(MAX_KANAELE).collect()
    };
    let m = v.iter().map(|p| p.1).fold(0.0, f64::max);
    if !(m > 0.0) { return None; }
    for p in v.iter_mut() { p.1 /= m; }
    Some(v)
}

/// Abgestrahlte Intensitaet je Quellamplitude im Gitter (relative Einheiten), lam = Vakuum-Wellenlaenge in Zellen.
/// Eine weiche Quelle strahlt im Yee-Gitter nicht fuer alle Farben gleich stark: Die Strahlquelle hat eine Zwillingsquelle eine
/// Zelle dahinter (Gegenzeichen, eine Laufzeit spaeter), vorwaerts addieren sich beide zu 2 sin((k + w)/2); dazu kommt der
/// Gitterfaktor 1/(2 S cos(k/2)) der weichen Quelle (Herleitung aus den 1D-Yee-Gleichungen, k = Gitter-Wellenzahl). Ohne
/// Ausgleich waere Blau (450 nm) fast doppelt so hell wie Rot (630 nm). Punktquelle: Zylinderwelle, Leistung ~ sin(k/2)/cos^2(k/2)
/// (im Gitter gemessen, Test l_quellgleichgewicht; entspricht P ~ omega einer Linienquelle). Gebraucht, damit mehrere
/// Farbkanaele im richtigen Verhaeltnis leuchten.
pub fn quell_gewinn(punkt: bool, lam: f64) -> f64 {
    let lam = if lam.is_finite() { lam.max(2.5) } else { 10.0 };
    let w = 2.0 * PI / lam;
    let k = 2.0 * ((w * S / 2.0).sin() / S).clamp(-1.0, 1.0).asin();
    let c2 = (k / 2.0).cos().powi(2).max(1e-6);
    if punkt { (k / 2.0).sin() / c2 } else { ((k + w) / 2.0).sin().powi(2) / c2 }
}

/// Kanalwahl: alle Farbanteile aller Quellen, staerkste zuerst (bei Gleichstand in der Reihenfolge der Bauteile).
/// Ein Anteil nahe (KANAL_FANG_NM) an einem Kanal faellt in diesen; sonst neuer Kanal, solange MAX_KANAELE nicht erreicht;
/// danach in den naechstgelegenen Kanal (**Modell**: er leuchtet dort mit seiner eigenen Wellenlaenge, nur Brechzahlen
/// und Anzeigefarbe gelten dann fuer die Kanalfarbe). Rueckgabe: Kanal-Wellenlaengen und je Kanal (Element-Index, nm, Intensitaet).
pub fn kanaele_waehlen(elemente: &[Element]) -> (Vec<f64>, Vec<Vec<(usize, f64, f64)>>) {
    let mut alle: Vec<(usize, f64, f64)> = Vec::new();
    for (i, el) in elemente.iter().enumerate() {
        if !endlich(&[el.x, el.y, el.w]) { continue; }
        if let Some(a) = quell_anteile(el) { for (nm, w) in a { alle.push((i, nm, w)); } }
    }
    alle.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    let mut nms: Vec<f64> = Vec::new();
    let mut zu: Vec<Vec<(usize, f64, f64)>> = Vec::new();
    for (i, nm, w) in alle {
        let naechst = nms.iter().enumerate().min_by(|a, b| (a.1 - nm).abs().partial_cmp(&(b.1 - nm).abs()).unwrap()).map(|(k, c)| (k, (c - nm).abs()));
        let k = match naechst {
            Some((k, d)) if d < KANAL_FANG_NM || nms.len() >= MAX_KANAELE => k,
            _ => { nms.push(nm); zu.push(Vec::new()); nms.len() - 1 }
        };
        zu[k].push((i, nm, w));
    }
    if nms.is_empty() { nms.push(550.0); zu.push(Vec::new()); }
    (nms, zu)
}

/// Wellenmodus mit mehreren Farben: je Farbe ein eigenes, unabhaengiges FDTD-Gitter. Das ist physikalisch erlaubt, weil die
/// Maxwell-Gleichungen in linearen Stoffen linear sind: Verschiedene Frequenzen ueberlagern sich ungestoert, und die
/// zeitlich gemittelte Intensitaet ist die Summe der Intensitaeten der einzelnen Farben (Mischterme mitteln sich weg).
/// Jedes Gitter rechnet Glas mit der Brechzahl seiner eigenen Wellenlaenge (Dispersion aus optik/glas.rs).
pub struct Farbwellen {
    pub kanaele: Vec<Wellen>,
    nx_innen: usize, ny_innen: usize, rand: usize, zelle_mm: f64, mm_pro_nm: f64,
    pub verworfen: u32,
    /// Welcher-Weg-Modell aktiv: die Kanaele sind dann die einzelnen Spalte (gleiche Farbe), nicht Farben
    pub weg: bool,
    /// Zustand des Zufallsgenerators fuer Photonentreffer (xorshift64*)
    pub zufall: u64,
    /// Puffer der letzten Treffer: je Treffer (Ort 0..1 laengs des Schirms, Kanal)
    pub treffer: Vec<f32>,
}

/// Saat des Zufallsgenerators fuer Photonentreffer
pub const SAAT: u64 = 0x2545F4914F6CDD1D;
/// Gleichverteilte Zufallszahl in [0, 1) (xorshift64*, S. Vigna 2016)
pub fn zufall01(s: &mut u64) -> f64 {
    if *s == 0 { *s = SAAT; }
    *s ^= *s >> 12; *s ^= *s << 25; *s ^= *s >> 27;
    (s.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64 / (1u64 << 53) as f64
}
/// Born-Regel (**Modell** fuer den Nachweis einzelner Photonen): Jedes Photon landet zufaellig, mit einer Wahrscheinlichkeit
/// proportional zum Gewicht (zeitlich gemitteltes |E|^2 je Ort, bei mehreren Farben geteilt durch die Photonenenergie h c / lambda).
/// Zieht n Indizes ueber die kumulierte Verteilung (Binaersuche). Leere Liste, wenn alle Gewichte null sind.
pub fn photonen_ziehen(gewichte: &[f64], n: usize, zustand: &mut u64) -> Vec<usize> {
    let mut kum = Vec::with_capacity(gewichte.len());
    let mut s = 0.0;
    for &g in gewichte { if g.is_finite() && g > 0.0 { s += g; } kum.push(s); }
    if !(s > 0.0) { return Vec::new(); }
    (0..n).map(|_| {
        let u = zufall01(zustand) * s;
        let k = kum.partition_point(|&c| c <= u);
        k.min(gewichte.len() - 1)
    }).collect()
}

impl Farbwellen {
    pub fn fuer_tisch(tisch_b: f64, tisch_h: f64, zelle_mm: f64, mm_pro_nm: f64, rand: usize) -> Farbwellen {
        let w = Wellen::fuer_tisch(tisch_b, tisch_h, zelle_mm, mm_pro_nm, rand);
        let (nxi, nyi) = (w.nx - 2 * w.rand, w.ny - 2 * w.rand);
        Farbwellen { nx_innen: nxi, ny_innen: nyi, rand: w.rand, zelle_mm: w.zelle_mm, mm_pro_nm: w.mm_pro_nm, kanaele: vec![w], verworfen: 0, weg: false, zufall: SAAT, treffer: Vec::new() }
    }
    pub fn neu(nx_innen: usize, ny_innen: usize, rand: usize, zelle_mm: f64, mm_pro_nm: f64) -> Farbwellen {
        let w = Wellen::neu(nx_innen, ny_innen, rand, zelle_mm, mm_pro_nm);
        Farbwellen { nx_innen, ny_innen, rand, zelle_mm: w.zelle_mm, mm_pro_nm: w.mm_pro_nm, kanaele: vec![w], verworfen: 0, weg: false, zufall: SAAT, treffer: Vec::new() }
    }
    /// Kanaele waehlen und jeden Kanal aufbauen. Kanaele mit gleicher Farbe wie vorher behalten ihre Felder.
    pub fn aufbau(&mut self, elemente: &[Element]) {
        let (nms, zu) = kanaele_waehlen(elemente);
        // Gleiche Farbanteile sollen gleich hell leuchten: Quellgewinn des Gitters ausgleichen, bezogen auf Kanal 0
        // (dort bleibt die Amplitude unveraendert, ein einzelner Laser rechnet also genau wie vorher)
        let (mmnm, zmm) = (self.mm_pro_nm, self.zelle_mm);
        let lam_z = move |nm: f64| (nm * mmnm / zmm).max(5.0);
        let ref_lam = lam_z(nms[0]);
        let ausgleich = move |typ: i32, nm: f64| -> f64 {
            let p = !(typ == 1 || typ == 2);
            let a = (quell_gewinn(p, ref_lam) / quell_gewinn(p, lam_z(nm))).sqrt();
            if a.is_finite() && a > 0.0 { a } else { 1.0 }
        };
        // Welcher-Weg-Modell: Ein Detektor an den Spalten markiert, durch welchen Spalt das Photon ging. Dann gibt es keine
        // Interferenz; die Intensitaet ist die Summe der Einzelspalt-Intensitaeten (**Modell**: idealer Detektor, der die
        // Ausbreitung sonst nicht stoert). Gerechnet: je Spalt ein eigenes Gitter, in dem nur dieser Spalt offen ist.
        // Nur mit einer Farbe (bei mehreren Farben wird der Detektor nicht beachtet).
        let nweg = elemente.iter().find(|e| e.typ == 10 && e.e.is_finite() && e.e > 0.5 && e.b.is_finite() && e.b.round() >= 2.0)
            .map(|e| (e.b.round() as usize).min(MAX_KANAELE)).filter(|_| nms.len() == 1).unwrap_or(0);
        self.weg = nweg > 0;
        let plan: Vec<(f64, Option<usize>, usize)> = if nweg > 0 { (0..nweg).map(|s| (nms[0], Some(s), 0)).collect() } else { nms.iter().enumerate().map(|(k, &nm)| (nm, None, k)).collect() };
        let mut alte = std::mem::take(&mut self.kanaele);
        for &(nm, ns, k) in plan.iter() {
            let mut w = match alte.iter().position(|w| (w.nm_ref - nm).abs() < 0.01 && w.nur_spalt == ns) {
                Some(p) => alte.swap_remove(p),
                None => match alte.pop() { Some(mut w) if nms.len() >= 1 => { w.felder_leeren(); w.schritte = self.kanaele.first().map(|a| a.schritte).unwrap_or(w.schritte); w } _ => Wellen::neu(self.nx_innen, self.ny_innen, self.rand, self.zelle_mm, self.mm_pro_nm) },
            };
            w.nur_spalt = ns;
            let liste = &zu[k];
            let quelle = |el: &Element| -> Result<Option<(f64, f64)>, ()> {
                let i = elemente.iter().position(|e| std::ptr::eq(e, el)).unwrap_or(usize::MAX);
                let mut s = 0.0; let mut lnm = 0.0;
                for &(j, n, wt) in liste { if j == i { s += wt; if lnm == 0.0 { lnm = n; } } }
                if s > 0.0 { return Ok(Some((lnm, s.sqrt() * ausgleich(el.typ, lnm)))); }
                // gueltige Quelle, aber nicht in diesem Kanal; ungueltige zaehlt nur Kanal 0
                if quell_anteile(el).is_some() || k > 0 { Ok(None) } else { Err(()) }
            };
            w.aufbau_farbe(elemente, nm, &quelle);
            if k == 0 { self.verworfen = w.verworfen; }
            self.kanaele.push(w);
        }
        // Puls- und Zeitstand angleichen
        let (puls, t) = (self.kanaele[0].puls, self.kanaele[0].schritte);
        for w in self.kanaele.iter_mut().skip(1) { w.puls = puls; if w.schritte != t { w.schritte = t; for q in w.quellen.iter_mut() { q.start = t; } } }
    }
    pub fn schritte_n(&mut self, n: u32) { for w in self.kanaele.iter_mut() { w.schritte_n(n); } }
    pub fn energie(&self) -> f64 { self.kanaele.iter().map(|w| w.energie()).sum() }
    pub fn felder_leeren(&mut self) { for w in self.kanaele.iter_mut() { w.felder_leeren(); } }
    pub fn puls(&mut self) { for w in self.kanaele.iter_mut() { w.puls = Some(w.schritte); } }
    pub fn dauer(&mut self) { for w in self.kanaele.iter_mut() { if w.puls.is_some() { w.puls = None; let s = w.schritte; for q in w.quellen.iter_mut() { q.start = s; } } } }
    /// Kanal k (gekappt auf den letzten)
    pub fn kanal(&mut self, k: usize) -> &mut Wellen { let n = self.kanaele.len() - 1; &mut self.kanaele[k.min(n)] }
    /// Gewichte fuer die Photonen-Ziehung am Schirm `id`: je Kanal BINS Werte <|E|^2>, bei verschiedenen Farben mal lambda / lambda_0
    /// (Photonenzahl = Energie / (h c / lambda)). Im Welcher-Weg-Modell addieren sich die Kanaele (Einzelspalte) einfach.
    pub fn photonen_gewichte(&mut self, id: i64) -> Vec<f64> {
        let nm0 = self.kanaele[0].nm_ref;
        let mut g = Vec::new();
        for w in self.kanaele.iter_mut() {
            w.profile_fuellen();
            let f = if nm0 > 0.0 { w.nm_ref / nm0 } else { 1.0 };
            match w.profile.chunks(BINS + 1).find(|c| c.len() == BINS + 1 && (c[0] as f64 - id as f64).abs() < 0.5) {
                Some(c) => g.extend(c[1..].iter().map(|&v| v as f64 * f)),
                None => g.extend(std::iter::repeat(0.0).take(BINS)),
            }
        }
        g
    }
    /// n Photonen am Schirm `id` nachweisen (Born-Regel, siehe photonen_ziehen). Ergebnis in `treffer`: je Photon (Ort 0..1, Kanal);
    /// der Ort innerhalb einer Stuetzstelle ist gleichverteilt. Rueckgabe: Anzahl Treffer (0, solange am Schirm kein Licht ist).
    pub fn photonen(&mut self, id: i64, n: usize) -> usize {
        let g = self.photonen_gewichte(id);
        let z = photonen_ziehen(&g, n.min(100000), &mut self.zufall);
        self.treffer.clear();
        for k in z {
            let (kanal, bin) = (k / BINS, k % BINS);
            let u = (bin as f64 + zufall01(&mut self.zufall)) / BINS as f64;
            self.treffer.push(u as f32); self.treffer.push(kanal as f32);
        }
        self.treffer.len() / 2
    }
}
