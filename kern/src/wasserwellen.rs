//! Wellenwanne und Seilwelle: mechanische Wellen (Stufe 2, "Wellen allgemein").
//!
//! **Wanne** (2D): Oberflaechenwellen auf Wasser in **linearer Naeherung** (kleine Auslenkung, **Modell**).
//! Das Gitter loest die 2D-Wellengleichung  eta_tt + s(x)·eta_t = c²·Δeta + F  mit dem Leapfrog-Verfahren
//! (zweite Ordnung in Ort und Zeit). Raeumlich mit dem isotropen 9-Punkt-Laplace-Stern; stabil fuer c·dt/dx <= √3/2 (Courant), wir rechnen mit 0,8.
//!
//! Die Wellengeschwindigkeit c kommt aus der **echten Dispersionsrelation** fuer Wasserwellen
//!   ω² = (g·k + σ/ρ·k³) · tanh(k·h)      (Schwerkraft + Oberflaechenspannung, Wassertiefe h)
//! fuer die eingestellte Erregerfrequenz f. **Modell:** Das Gitter selbst ist nicht dispersiv, d. h. alle
//! Frequenzen laufen dort mit diesem einen c. Fuer eine Quelle mit einer Frequenz stimmt damit die
//! Phasengeschwindigkeit; Wellen anderer Frequenz (z. B. vor einer bewegten Quelle, f' > f) laufen in echtem
//! Wasser etwas anders schnell, und ein Tropfen zerfliesst in echt in ein ganzes Paket verschiedener Wellenlaengen.
//!
//! Waende (Hindernis, Spalt): senkrechte Wand, an der das Wasser nicht durchstroemt: d eta/dn = 0 (Neumann),
//! Reflexion ohne Phasensprung der Hoehe. Raender: entweder spiegelnd (Wand) oder schluckend
//! (**Modell**: Daempfungsschicht mit quadratisch ansteigender Reibung, wie der flache Strand einer echten Wanne).
//! Optionale Zaehigkeit (**Modell**): Amplitudendaempfung gamma = 2·nu·k² (Volumenreibung von Wasser, ohne
//! Bodenreibung und ohne Randschicht an der Oberflaeche).
//!
//! **Flache Stellen** (Brechung): Jede Zelle kann eine eigene Wassertiefe h haben. Ihr c(h) kommt aus derselben
//! Dispersionsrelation (fuer die Erregerfrequenz f), und das Gitter rechnet dann die Wellengleichung in
//! Divergenzform  eta_tt = ∇·(c(x)²·∇eta)  (wie die Flachwassergleichung eta_tt = ∇·(g·h·∇eta); **Modell**:
//! mit der Phasengeschwindigkeit statt der Gruppengeschwindigkeit, ohne Bodenreibung). An der Kante wird die Welle
//! gebrochen (Snellius sin α₁/sin α₂ = c₁/c₂) und teilweise reflektiert. Ohne flache Stelle ist das Verfahren bitgleich
//! mit dem bisherigen.
//!
//! **Messen:** Ein Lock-in (zwei hintereinandergeschaltete Tiefpaesse, Zeitkonstante je zwei Perioden) bildet in
//! jeder Zelle die komplexe Amplitude A = <eta·e^{iωt}> ∝ a·e^{i k·x}. Daraus folgen die Richtung und die
//! Wellenlaenge der Welle an einem Ort (Phasengradient) und das Fernfeld hinter einem Gitter (Fourier-Zerlegung
//! von A laengs einer Linie in ebene Wellen: Winkelspektrum, genau das, was ein Schirm sehr weit weg saehe).
//!
//! **Seil** (1D): Querwelle u_tt + 2·gamma·u_t = c²·u_xx mit c = √(F/μ). Links ein Erreger (vorgegebene
//! Auslenkung), rechts festes Ende (u = 0, Reflexion mit Phasensprung π) oder loses Ende (u_x = 0, ohne
//! Phasensprung). Eigenfrequenzen fest: f_n = n·c/(2L); lose: f_n = (2n−1)·c/(4L).
//! Daempfung gamma (**Modell**: Luft- und innere Reibung zusammengefasst) haelt die Resonanz endlich.

pub const G: f64 = 9.80665;        // m/s², Normfallbeschleunigung
pub const SIGMA: f64 = 0.07275;    // N/m, Oberflaechenspannung Wasser 20 °C (Messwert, Vargaftik 1983: 72,75 mN/m)
pub const RHO: f64 = 998.21;       // kg/m³, Dichte Wasser 20 °C
pub const NU: f64 = 1.0034e-6;     // m²/s, kinematische Zaehigkeit Wasser 20 °C
pub const C_SCHALL: f64 = 343.2;   // m/s, Schall in trockener Luft bei 20 °C
/// Courant-Zahl c·dt/dx; der 9-Punkt-Stern ist stabil bis √3/2 ≈ 0,866
pub const COURANT: f64 = 0.8;

/// Kreisfrequenz ω(k) fuer Wasserwellen der Wellenzahl k (1/m) bei Wassertiefe h (m)
pub fn omega_wasser(k: f64, h: f64) -> f64 { ((G * k + SIGMA / RHO * k * k * k) * (k * h).tanh()).sqrt() }
/// Wellenzahl k zur Frequenz f (Hz) bei Tiefe h: Loesung der Dispersionsrelation (ω(k) waechst streng monoton)
pub fn k_wasser(f: f64, h: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * f;
    let (mut a, mut b) = (1e-4f64.ln(), 1e6f64.ln());
    for _ in 0..200 { let m = 0.5 * (a + b); if omega_wasser(m.exp(), h) < w { a = m; } else { b = m; } }
    (0.5 * (a + b)).exp()
}
pub fn lambda_wasser(f: f64, h: f64) -> f64 { 2.0 * std::f64::consts::PI / k_wasser(f, h) }
/// Phasengeschwindigkeit c = ω/k
pub fn c_wasser(f: f64, h: f64) -> f64 { f * lambda_wasser(f, h) }
/// Gruppengeschwindigkeit dω/dk (numerisch)
pub fn cgr_wasser(f: f64, h: f64) -> f64 { let k = k_wasser(f, h); let d = k * 1e-5; (omega_wasser(k + d, h) - omega_wasser(k - d, h)) / (2.0 * d) }

#[derive(Clone, Debug)]
pub struct Quelle {
    pub x: f64, pub y: f64,          // m, Position zur Zeit t_start
    pub vx: f64, pub vy: f64,        // m/s
    pub phase: f64,                  // rad
    pub balken: bool,                // true: Wellenbalken (Linie senkrecht, Laenge `laenge`) statt Punkt
    pub laenge: f64,
    pub t_start: f64,
    /// Zeitpunkt, zu dem die Quelle die Wanne verlassen hat (sonst unendlich)
    pub t_aus: f64,
    pub an: bool,
}
impl Quelle {
    pub fn pos(&self, t: f64) -> (f64, f64) { let d = t - self.t_start; (self.x + self.vx * d, self.y + self.vy * d) }
}

pub struct Wanne {
    pub nx: usize, pub ny: usize, pub rand: usize,
    pub breite: f64, pub hoehe: f64, pub dx: f64, pub dt: f64,
    pub c: f64, pub f: f64, pub tiefe: f64,
    pub t: f64, pub schritte: u64,
    pub u: Vec<f64>, pub u_alt: Vec<f64>, u_neu: Vec<f64>,
    /// 0 Wasser, 1 Hindernis, 2 Randwand (nur bei spiegelnden Raendern)
    pub wand: Vec<u8>,
    schwamm: Vec<f64>,
    pub schluckend: bool,
    pub zaeh_an: bool,
    pub quellen: Vec<Quelle>,
    /// Amplitudenbild: max |eta| mit Abklingzeit amax_tau (0 = festhalten)
    pub amax: Vec<f32>, pub amax_tau: f64,
    /// max |eta| seit dem letzten Leeren (fuer den Mach-Kegel)
    pub erreicht: Vec<f32>,
    pub mess: Vec<f64>,
    /// Breite des Erregers (Gauss-Sigma in Zellen); echter Tauchkoerper etwa 5 mm
    pub quell_sigma: f64,
    /// Quellen druecken gleichmaessig statt zu schwingen (wie der Bug eines Boots; Ursache von Bugwelle und Knall)
    pub bugwelle: bool,
    akku: f64,
    /// Wassertiefe je Zelle (m); 0 = Grundtiefe `tiefe`
    pub tiefe_feld: Vec<f32>,
    /// (c_lokal / c)² je Zelle; nur benutzt, wenn `flach_an`
    q: Vec<f64>,
    pub flach_an: bool,
    /// Lock-in-Messung an/aus und komplexe Amplitude (Stufe 1: re, im; Stufe 2: re, im)
    pub lockin_an: bool,
    li: [Vec<f32>; 4],
    /// Fernfeld |cos θ · F(sin θ)|² fuer θ von −90° bis +90° (normiert auf 1), siehe `fernfeld`
    pub fern: Vec<f64>,
}

impl Wanne {
    /// Sichtbare Wanne breite × hoehe (m), Zellgroesse dx (m); aussen `rand` Zellen Schluckschicht
    pub fn neu(breite: f64, hoehe: f64, dx: f64, rand: usize) -> Wanne {
        let nx = (breite / dx).round() as usize + 2 * rand; let ny = (hoehe / dx).round() as usize + 2 * rand; let n = nx * ny;
        let mut w = Wanne { nx, ny, rand, breite, hoehe, dx, dt: 1e-3, c: 0.2, f: 10.0, tiefe: 0.005, t: 0.0, schritte: 0,
            u: vec![0.0; n], u_alt: vec![0.0; n], u_neu: vec![0.0; n], wand: vec![0; n], schwamm: vec![0.0; n],
            schluckend: true, zaeh_an: false, quellen: Vec::new(), amax: vec![0.0; n], amax_tau: 0.0, erreicht: vec![0.0; n], mess: Vec::new(), quell_sigma: 2.0, bugwelle: false, akku: 0.0,
            tiefe_feld: vec![0.0; n], q: vec![1.0; n], flach_an: false, lockin_an: false, li: [vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]], fern: Vec::new() };
        w.parameter(10.0, 0.005);
        w
    }
    #[inline] pub fn idx(&self, i: usize, j: usize) -> usize { j * self.nx + i }
    /// Zellmitte (i, j) in Metern (Ursprung = linke obere Ecke der sichtbaren Wanne)
    pub fn ort(&self, i: usize, j: usize) -> (f64, f64) { ((i as f64 - self.rand as f64 + 0.5) * self.dx, (j as f64 - self.rand as f64 + 0.5) * self.dx) }
    fn zelle(&self, x: f64, y: f64) -> (f64, f64) { (x / self.dx + self.rand as f64 - 0.5, y / self.dx + self.rand as f64 - 0.5) }

    /// Erregerfrequenz f (Hz) und Wassertiefe h (m): c aus der Dispersionsrelation, dt aus der Courant-Bedingung
    pub fn parameter(&mut self, f: f64, tiefe: f64) {
        self.f = f.max(0.5); self.tiefe = tiefe.max(1e-4);
        self.c = c_wasser(self.f, self.tiefe);
        let cmax = self.q_bauen();
        self.dt = COURANT * self.dx / cmax;
        self.schwamm_bauen();
    }
    /// (c_lokal/c)² aus der Tiefenkarte; Rueckgabe groesstes c (fuer die Courant-Bedingung)
    fn q_bauen(&mut self) -> f64 {
        let mut cache: Vec<(f32, f64)> = Vec::new();
        let mut cmax = self.c;
        self.flach_an = self.tiefe_feld.iter().any(|h| *h > 0.0);
        for k in 0..self.q.len() {
            let h = self.tiefe_feld[k];
            if h <= 0.0 { self.q[k] = 1.0; continue; }
            let cl = match cache.iter().find(|a| a.0 == h) { Some(a) => a.1, None => { let v = c_wasser(self.f, h as f64); cache.push((h, v)); v } };
            cmax = cmax.max(cl);
            self.q[k] = (cl / self.c).powi(2);
        }
        cmax
    }
    /// Wassertiefe (m) an einem Ort
    pub fn tiefe_bei(&self, x: f64, y: f64) -> f64 {
        let (a, b) = self.zelle(x, y); let (i, j) = (a.round().clamp(0.0, (self.nx - 1) as f64) as usize, b.round().clamp(0.0, (self.ny - 1) as f64) as usize);
        let h = self.tiefe_feld[self.idx(i, j)]; if h > 0.0 { h as f64 } else { self.tiefe }
    }
    /// Phasengeschwindigkeit (m/s) an einem Ort (aus der Dispersionsrelation fuer die dortige Tiefe)
    pub fn c_bei(&self, x: f64, y: f64) -> f64 { let h = self.tiefe_bei(x, y); if (h - self.tiefe).abs() < 1e-12 { self.c } else { c_wasser(self.f, h) } }
    /// Flache (oder tiefere) Stelle als Kreis malen: Tiefe h (m); h <= 0 setzt die Grundtiefe zurueck
    pub fn flach_kreis(&mut self, x: f64, y: f64, r: f64, h: f64) {
        let (ci, cj) = self.zelle(x, y); let rr = r / self.dx; let n = rr.ceil() as i64 + 1;
        let wert = if h > 0.0 { h as f32 } else { 0.0 };
        for dj in -n..=n { for di in -n..=n {
            let (i, j) = (ci.round() as i64 + di, cj.round() as i64 + dj);
            if i < 0 || j < 0 || i >= self.nx as i64 || j >= self.ny as i64 { continue; }
            if ((i as f64 - ci).powi(2) + (j as f64 - cj).powi(2)).sqrt() > rr { continue; }
            let k = self.idx(i as usize, j as usize); self.tiefe_feld[k] = wert;
        } }
        let (f, t) = (self.f, self.tiefe); self.parameter(f, t);
    }
    /// Halbebene: alle Zellen mit (x − x0, y − y0)·(nx, ny) > 0 bekommen die Tiefe h (m), auch in der Schluckschicht
    pub fn flach_halbebene(&mut self, x0: f64, y0: f64, nx_: f64, ny_: f64, h: f64) {
        let wert = if h > 0.0 { h as f32 } else { 0.0 };
        for j in 0..self.ny { for i in 0..self.nx {
            let (x, y) = self.ort(i, j);
            if (x - x0) * nx_ + (y - y0) * ny_ > 0.0 { let k = self.idx(i, j); self.tiefe_feld[k] = wert; }
        } }
        let (f, t) = (self.f, self.tiefe); self.parameter(f, t);
    }
    pub fn flach_leeren(&mut self) { self.tiefe_feld.iter_mut().for_each(|h| *h = 0.0); let (f, t) = (self.f, self.tiefe); self.parameter(f, t); }
    /// Courant-Zahl c·dt/dx (stabil bis √3/2)
    pub fn courant(&self) -> f64 { self.c * self.dt / self.dx }
    pub fn lambda(&self) -> f64 { self.c / self.f }
    /// Amplitudendaempfung durch Zaehigkeit gamma = 2·nu·k² (1/s), nur wenn eingeschaltet
    pub fn zaeh_gamma(&self) -> f64 { if self.zaeh_an { let k = 2.0 * std::f64::consts::PI / self.lambda(); 2.0 * NU * k * k } else { 0.0 } }

    fn schwamm_bauen(&mut self) {
        let r = self.rand as f64; let smax = if r > 0.0 { 20.0 * self.c / (r * self.dx) } else { 0.0 };
        for j in 0..self.ny { for i in 0..self.nx {
            let k = self.idx(i, j);
            let di = (self.rand as f64 - i as f64).max(i as f64 - (self.nx - 1 - self.rand) as f64).max(0.0);
            let dj = (self.rand as f64 - j as f64).max(j as f64 - (self.ny - 1 - self.rand) as f64).max(0.0);
            let d = di.max(dj) / r.max(1.0);
            self.schwamm[k] = if self.schluckend && d > 0.0 { smax * d * d } else { 0.0 };
            if self.wand[k] == 2 { self.wand[k] = 0; }
            if !self.schluckend && (di > 0.0 || dj > 0.0) { self.wand[k] = 2; }
        } }
    }
    pub fn raender(&mut self, schluckend: bool) { self.schluckend = schluckend; self.schwamm_bauen(); for k in 0..self.u.len() { if self.wand[k] != 0 { self.u[k] = 0.0; self.u_alt[k] = 0.0; } } }
    pub fn felder_leeren(&mut self) { for v in [&mut self.u, &mut self.u_alt, &mut self.u_neu] { v.iter_mut().for_each(|a| *a = 0.0); } self.amax.iter_mut().for_each(|a| *a = 0.0); self.erreicht.iter_mut().for_each(|a| *a = 0.0); self.t = 0.0; self.schritte = 0; self.akku = 0.0; for q in self.quellen.iter_mut() { q.t_start = 0.0; q.t_aus = f64::INFINITY; q.an = true; } for l in self.li.iter_mut() { l.iter_mut().for_each(|a| *a = 0.0); } }
    pub fn quellen_leeren(&mut self) { self.quellen.clear(); }
    pub fn quelle(&mut self, x: f64, y: f64, vx: f64, vy: f64, phase: f64) -> usize {
        self.quellen.push(Quelle { x, y, vx, vy, phase, balken: false, laenge: 0.0, t_start: self.t, t_aus: f64::INFINITY, an: true }); self.quellen.len() - 1
    }
    /// Wellenbalken senkrecht bei x, Mitte y, Laenge l: erzeugt ebene Wellen
    pub fn balken(&mut self, x: f64, y: f64, l: f64) -> usize {
        self.quellen.push(Quelle { x, y, vx: 0.0, vy: 0.0, phase: 0.0, balken: true, laenge: l, t_start: self.t, t_aus: f64::INFINITY, an: true }); self.quellen.len() - 1
    }
    /// Hindernis-Rechteck (m) setzen (wert 1) oder entfernen (0)
    pub fn wand_rechteck(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, wert: u8) {
        let (a, b) = self.zelle(x0.min(x1), y0.min(y1)); let (c, d) = self.zelle(x0.max(x1), y0.max(y1));
        let (i0, j0) = (a.round().max(0.0) as usize, b.round().max(0.0) as usize);
        let (i1, j1) = ((c.round() as usize).min(self.nx - 1), (d.round() as usize).min(self.ny - 1));
        for j in j0..=j1 { for i in i0..=i1 { let k = self.idx(i, j); if self.wand[k] != 2 { self.wand[k] = wert; if wert != 0 { self.u[k] = 0.0; self.u_alt[k] = 0.0; } } } }
    }
    pub fn waende_leeren(&mut self) { for a in self.wand.iter_mut() { if *a == 1 { *a = 0; } } }
    /// Tropfen: Gauss-Huegel (Hoehe a, Radius sigma in m), startet aus der Ruhe
    pub fn tropfen(&mut self, x: f64, y: f64, a: f64, sigma: f64) {
        let (ci, cj) = self.zelle(x, y); let s = sigma / self.dx; let r = (4.0 * s).ceil() as i64;
        for dj in -r..=r { for di in -r..=r {
            let (i, j) = (ci.round() as i64 + di, cj.round() as i64 + dj);
            if i < 1 || j < 1 || i >= self.nx as i64 - 1 || j >= self.ny as i64 - 1 { continue; }
            let k = self.idx(i as usize, j as usize); if self.wand[k] != 0 { continue; }
            let (ex, ey) = (i as f64 - ci, j as f64 - cj); let v = a * (-(ex * ex + ey * ey) / (2.0 * s * s)).exp();
            self.u[k] += v; self.u_alt[k] += v;
        } }
    }

    /// Ein Leapfrog-Schritt
    pub fn schritt(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let c2 = (self.c * self.dt / self.dx).powi(2);
        let g2 = 2.0 * self.zaeh_gamma();
        let hdt = 0.5 * self.dt;
        if self.flach_an {
            // Divergenzform ∇·(c²∇eta): jede Kante mit dem Mittel (q_k + q_nb)/2 gewichtet (bei q = 1 wie unten)
            for j in 1..ny - 1 {
                for i in 1..nx - 1 {
                    let k = j * nx + i;
                    if self.wand[k] != 0 { self.u_neu[k] = 0.0; continue; }
                    let (u0, q0) = (self.u[k], self.q[k]);
                    let d = |kk: usize| if self.wand[kk] != 0 { 0.0 } else { 0.5 * (q0 + self.q[kk]) * (self.u[kk] - u0) };
                    let lap = (2.0 / 3.0) * (d(k - 1) + d(k + 1) + d(k - nx) + d(k + nx)) + (1.0 / 6.0) * (d(k - nx - 1) + d(k - nx + 1) + d(k + nx - 1) + d(k + nx + 1));
                    let s = (self.schwamm[k] + g2) * hdt;
                    self.u_neu[k] = (2.0 * u0 - (1.0 - s) * self.u_alt[k] + c2 * lap) / (1.0 + s);
                }
            }
        } else {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let k = j * nx + i;
                if self.wand[k] != 0 { self.u_neu[k] = 0.0; continue; }
                let u0 = self.u[k];
                // Neumann an Waenden: fehlender Nachbar = eigener Wert
                let nb = |kk: usize| if self.wand[kk] != 0 { u0 } else { self.u[kk] };
                // isotroper 9-Punkt-Laplace: 2/3 Achsen + 1/3 Diagonalen (Fehler 2. Ordnung richtungsunabhaengig)
                let l5 = nb(k - 1) + nb(k + 1) + nb(k - nx) + nb(k + nx) - 4.0 * u0;
                let ld = nb(k - nx - 1) + nb(k - nx + 1) + nb(k + nx - 1) + nb(k + nx + 1) - 4.0 * u0;
                let lap = (2.0 / 3.0) * l5 + (1.0 / 6.0) * ld;
                let s = (self.schwamm[k] + g2) * hdt;
                self.u_neu[k] = (2.0 * u0 - (1.0 - s) * self.u_alt[k] + c2 * lap) / (1.0 + s);
            }
        }
        }
        // aeusserster Ring: Neumann (Spiegel) - wird nur erreicht, wenn die Schluckschicht fehlt
        for i in 0..nx { let (a, b) = (self.idx(i, 0), self.idx(i, 1)); self.u_neu[a] = self.u_neu[b]; let (a, b) = (self.idx(i, ny - 1), self.idx(i, ny - 2)); self.u_neu[a] = self.u_neu[b]; }
        for j in 0..ny { let (a, b) = (self.idx(0, j), self.idx(1, j)); self.u_neu[a] = self.u_neu[b]; let (a, b) = (self.idx(nx - 1, j), self.idx(nx - 2, j)); self.u_neu[a] = self.u_neu[b]; }
        // Quellen: Kraftterm F = A·sin(ωt+φ)·Gauss(Abstand), weich eingeschaltet ueber zwei Perioden
        let t_mitte = self.t; let w = 2.0 * std::f64::consts::PI * self.f; let dt2 = self.dt * self.dt;
        let sig = self.quell_sigma; let r = (3.5 * sig).ceil() as i64;
        for qi in 0..self.quellen.len() {
            let q = self.quellen[qi].clone(); if !q.an { continue; }
            let (x, y) = q.pos(t_mitte);
            if x < -2.0 * self.dx || y < -2.0 * self.dx || x > self.breite + 2.0 * self.dx || y > self.hoehe + 2.0 * self.dx { self.quellen[qi].an = false; self.quellen[qi].t_aus = t_mitte; continue; }
            let a = ((t_mitte - q.t_start) * self.f / 2.0).clamp(0.0, 1.0); let rampe = a * a * (3.0 - 2.0 * a);
            let amp = if self.bugwelle { rampe * w * w } else { rampe * (w * t_mitte + q.phase).sin() * w * w }; // ~ω²: Hoehe der Welle etwa unabhaengig von f
            let (ci, cj) = self.zelle(x, y);
            let (ja, jb) = if q.balken { let h = q.laenge / 2.0 / self.dx; ((cj - h).floor() as i64, (cj + h).ceil() as i64) } else { (cj.round() as i64 - r, cj.round() as i64 + r) };
            for jj in ja..=jb { for ii in (ci.round() as i64 - r)..=(ci.round() as i64 + r) {
                if ii < 1 || jj < 1 || ii >= nx as i64 - 1 || jj >= ny as i64 - 1 { continue; }
                let k = self.idx(ii as usize, jj as usize); if self.wand[k] != 0 { continue; }
                let ex = ii as f64 - ci; let ey = if q.balken { 0.0 } else { jj as f64 - cj };
                let g = (-(ex * ex + ey * ey) / (2.0 * sig * sig)).exp(); if g < 1e-4 { continue; }
                let s = (self.schwamm[k] + g2) * hdt;
                self.u_neu[k] += dt2 * amp * g * 1e-3 / (1.0 + s);
            } }
        }
        std::mem::swap(&mut self.u_alt, &mut self.u); std::mem::swap(&mut self.u, &mut self.u_neu);
        self.t += self.dt; self.schritte += 1;
        let z = if self.amax_tau > 0.0 { (-self.dt / self.amax_tau).exp() as f32 } else { 1.0 };
        for ((m, e), v) in self.amax.iter_mut().zip(self.erreicht.iter_mut()).zip(self.u.iter()) { let a = v.abs() as f32; *m = if a > *m * z { a } else { *m * z }; if a > *e { *e = a; } }
        if self.lockin_an {
            // zwei Tiefpaesse hintereinander (Zeitkonstante je 2 Perioden): Restwelligkeit bei 2ω unter 0,2 %
            let tau = 2.0 / self.f; let a = (1.0 - (-self.dt / tau).exp()) as f32;
            let (sn, cs) = (2.0 * std::f64::consts::PI * self.f * self.t).sin_cos(); let (sn, cs) = (sn as f32, cs as f32);
            let [r1, i1, r2, i2] = &mut self.li;
            for k in 0..self.u.len() {
                let v = self.u[k] as f32;
                r1[k] += a * (v * cs - r1[k]); i1[k] += a * (v * sn - i1[k]);
                r2[k] += a * (r1[k] - r2[k]); i2[k] += a * (i1[k] - i2[k]);
            }
        }
    }
    /// Lock-in an/aus (beim Einschalten von vorn)
    pub fn lockin(&mut self, an: bool) { if an && !self.lockin_an { for l in self.li.iter_mut() { l.iter_mut().for_each(|a| *a = 0.0); } } self.lockin_an = an; }
    fn a_li(&self, k: usize) -> (f64, f64) { (self.li[2][k] as f64, self.li[3][k] as f64) }
    /// Richtung und Wellenlaenge der Welle um (x, y) aus dem Phasengradienten der Lock-in-Amplitude (Quadrat ±r):
    /// k_x = arg(Σ A(i+1)·A*(i−1)) / (2 dx), entsprechend k_y. Nur Zellen gleicher Tiefe wie die Mitte.
    /// Rueckgabe (Winkel in Grad gegen +x, Wellenlaenge m), (0, 0) ohne Messung
    pub fn richtung_bei(&self, x: f64, y: f64, r: f64) -> (f64, f64) {
        let (a, b) = self.zelle(x, y); let (ci, cj) = (a.round() as i64, b.round() as i64); let n = (r / self.dx).round().max(1.0) as i64;
        if ci - n < 1 || cj - n < 1 || ci + n >= self.nx as i64 - 1 || cj + n >= self.ny as i64 - 1 { return (0.0, 0.0); }
        let h0 = self.tiefe_feld[self.idx(ci as usize, cj as usize)];
        let (mut sx, mut sy) = ((0.0f64, 0.0f64), (0.0f64, 0.0f64));
        let prod = |p: (f64, f64), q: (f64, f64)| (p.0 * q.0 + p.1 * q.1, p.1 * q.0 - p.0 * q.1); // p · conj(q)
        for j in (cj - n)..=(cj + n) { for i in (ci - n)..=(ci + n) {
            let k = self.idx(i as usize, j as usize);
            let gut = |kk: usize| self.wand[kk] == 0 && self.tiefe_feld[kk] == h0;
            if !gut(k) { continue; }
            if gut(k + 1) && gut(k - 1) { let p = prod(self.a_li(k + 1), self.a_li(k - 1)); sx.0 += p.0; sx.1 += p.1; }
            if gut(k + self.nx) && gut(k - self.nx) { let p = prod(self.a_li(k + self.nx), self.a_li(k - self.nx)); sy.0 += p.0; sy.1 += p.1; }
        } }
        if sx.0 * sx.0 + sx.1 * sx.1 <= 0.0 || sy.0 * sy.0 + sy.1 * sy.1 <= 0.0 { return (0.0, 0.0); }
        let (kx, ky) = (sx.1.atan2(sx.0) / (2.0 * self.dx), sy.1.atan2(sy.0) / (2.0 * self.dx));
        let kb = kx.hypot(ky); if kb <= 0.0 { return (0.0, 0.0); }
        (ky.atan2(kx).to_degrees(), 2.0 * std::f64::consts::PI / kb)
    }
    /// Fernfeld hinter einem Gitter: Lock-in-Amplitude A(y) laengs der senkrechten Linie bei x in ebene Wellen zerlegt,
    /// F(s) = Σ A(y)·e^{−i k s y}·Δy mit s = sin θ, k = 2π/λ (λ aus der Dispersionsrelation an der Linie).
    /// Intensitaet im Unendlichen ~ |cos θ · F|² (2D-Fernfeld). `n` Winkel von −90° bis +90° in `self.fern`, normiert.
    pub fn fernfeld(&mut self, x: f64, n: usize) -> usize {
        let n = n.max(3); let (a, _) = self.zelle(x, self.hoehe / 2.0); let i = a.round().clamp(1.0, (self.nx - 2) as f64) as usize;
        let lam = self.c_bei(x, self.hoehe / 2.0) / self.f; let kw = 2.0 * std::f64::consts::PI / lam;
        // Tukey-Fenster (je 20 % Rand mit cos²-Abfall): Die Linie ist endlich, und streifende Wellen laufen bis an ihre Enden;
        // ein harter Abbruch gaebe Nebenwellen (Ripple) im ganzen Winkelspektrum. Die Lage der Maxima aendert das Fenster nicht.
        let fenster = |y: f64| { let u = (y / self.hoehe).clamp(0.0, 1.0); let r = 0.2; if u < r { (0.5 * std::f64::consts::PI * u / r).sin().powi(2) } else if u > 1.0 - r { (0.5 * std::f64::consts::PI * (1.0 - u) / r).sin().powi(2) } else { 1.0 } };
        let werte: Vec<(f64, (f64, f64))> = (self.rand..self.ny - self.rand).filter(|&j| self.wand[self.idx(i, j)] == 0).map(|j| { let y = self.ort(i, j).1; let (ar, ai) = self.a_li(self.idx(i, j)); let f = fenster(y); (y, (ar * f, ai * f)) }).collect();
        self.fern.clear(); let mut m = 0.0f64;
        for t in 0..n {
            let th = (-90.0 + 180.0 * t as f64 / (n - 1) as f64).to_radians(); let s = th.sin();
            let (mut re, mut im) = (0.0, 0.0);
            for (y, (ar, ai)) in &werte { let (sn, cs) = (kw * s * y).sin_cos(); re += ar * cs + ai * sn; im += ai * cs - ar * sn; }
            let v = th.cos().powi(2) * (re * re + im * im); m = m.max(v); self.fern.push(v);
        }
        if m > 0.0 { self.fern.iter_mut().for_each(|v| *v /= m); }
        self.fern.len()
    }
    /// Hauptmaxima des Fernfelds (Grad, mit Parabel verfeinert) ueber der Schwelle (Anteil am Hoechstwert) in `self.mess`
    pub fn fern_maxima(&mut self, schwelle: f64) -> usize {
        let f = &self.fern; let n = f.len(); self.mess.clear(); if n < 3 { return 0; }
        let schritt = 180.0 / (n - 1) as f64;
        for i in 1..n - 1 {
            if f[i] > f[i - 1] && f[i] >= f[i + 1] && f[i] > schwelle {
                let den = f[i - 1] - 2.0 * f[i] + f[i + 1]; let d = if den.abs() > 1e-30 { 0.5 * (f[i - 1] - f[i + 1]) / den } else { 0.0 };
                self.mess.push(-90.0 + (i as f64 + d.clamp(-0.5, 0.5)) * schritt);
            }
        }
        self.mess.len()
    }
    /// Halbwertsbreite (Grad) des Fernfeld-Maximums nahe `winkel` (Grad); 0 = keins
    pub fn fern_breite(&self, winkel: f64) -> f64 {
        let f = &self.fern; let n = f.len(); if n < 3 { return 0.0; } let schritt = 180.0 / (n - 1) as f64;
        let mut i = (((winkel + 90.0) / schritt).round() as usize).min(n - 1);
        while i > 0 && i < n - 1 && (f[i + 1] > f[i] || f[i - 1] > f[i]) { if f[i + 1] > f[i] { i += 1; } else { i -= 1; } }
        let halb = 0.5 * f[i]; let (mut a, mut b) = (i, i);
        while a > 0 && f[a] > halb { a -= 1; } while b < n - 1 && f[b] > halb { b += 1; }
        if f[a] > halb || f[b] > halb { return 0.0; }
        let la = a as f64 + (halb - f[a]) / (f[a + 1] - f[a]); let lb = b as f64 - (halb - f[b]) / (f[b - 1] - f[b]);
        (lb - la) * schritt
    }
    pub fn schritte_n(&mut self, n: u32) { for _ in 0..n { self.schritt(); } }
    /// Echtzeit laufen lassen (Sekunden Wannenzeit), hoechstens max_schritte; Rueckgabe Zahl der Schritte
    pub fn laufe(&mut self, sek: f64, max_schritte: u32) -> u32 {
        self.akku += sek; let mut n = 0;
        while self.akku >= self.dt && n < max_schritte { self.schritt(); self.akku -= self.dt; n += 1; }
        if n >= max_schritte { self.akku = 0.0; }
        n
    }

    /// Diskrete Energie (bis auf den Faktor ρ·g bzw. Flaeche): ½Σ((u−u_alt)/dt)² + ½c²Σ∇u·∇u_alt ueber Wasser-Kanten.
    /// Bei Leapfrog ohne Daempfung exakt erhalten.
    pub fn energie(&self) -> f64 {
        let (nx, ny) = (self.nx, self.ny); let c2 = self.c * self.c / (self.dx * self.dx); let mut ek = 0.0; let mut ep = 0.0;
        for j in 0..ny { for i in 0..nx {
            let k = j * nx + i; if self.wand[k] != 0 { continue; }
            let v = (self.u[k] - self.u_alt[k]) / self.dt; ek += v * v;
            let mut kante = |kk: usize, gew: f64| if self.wand[kk] == 0 { let qe = if self.flach_an { 0.5 * (self.q[k] + self.q[kk]) } else { 1.0 }; ep += qe * gew * (self.u[kk] - self.u[k]) * (self.u_alt[kk] - self.u_alt[k]); };
            if i + 1 < nx { kante(k + 1, 2.0 / 3.0); }
            if j + 1 < ny { kante(k + nx, 2.0 / 3.0); }
            if i + 1 < nx && j + 1 < ny { kante(k + nx + 1, 1.0 / 6.0); }
            if i >= 1 && j + 1 < ny { kante(k + nx - 1, 1.0 / 6.0); }
        } }
        0.5 * ek + 0.5 * c2 * ep
    }
    /// Hoehe an einem Ort (m), bilinear
    pub fn hoehe_bei(&self, x: f64, y: f64) -> f64 { probe(&self.u, self.nx, self.ny, self.zelle(x, y)) }
    pub fn amax_bei(&self, x: f64, y: f64) -> f64 { probe32(&self.amax, self.nx, self.ny, self.zelle(x, y)) }

    /// Wellenberge laengs eines Strahls ab (x0, y0) in Richtung (ux, uy) bis zur Laenge l (m):
    /// Abstaende der Maxima (m, mit Parabel verfeinert) in `self.mess`; Rueckgabe Anzahl
    pub fn kaemme(&mut self, x0: f64, y0: f64, ux: f64, uy: f64, l: f64) -> usize {
        let n = (ux * ux + uy * uy).sqrt().max(1e-12); let (ux, uy) = (ux / n, uy / n);
        let h = self.dx / 4.0; let m = (l / h) as usize; let mut s = Vec::with_capacity(m);
        for i in 0..m { let d = i as f64 * h; let (x, y) = (x0 + ux * d, y0 + uy * d); if x < 0.0 || y < 0.0 || x > self.breite || y > self.hoehe { break; } s.push(self.hoehe_bei(x, y)); }
        self.mess.clear();
        // Schwelle aus dem Bereich ab 6 Zellen Abstand (das Nahfeld direkt an der Quelle ist ueberhoeht)
        let gmax = s.iter().skip(24).fold(0.0f64, |a, v| a.max(v.abs())); if gmax <= 0.0 { return 0; }
        for i in 1..s.len().saturating_sub(1) {
            if s[i] > s[i - 1] && s[i] >= s[i + 1] && s[i] > 0.2 * gmax {
                let den = s[i - 1] - 2.0 * s[i] + s[i + 1]; let d = if den.abs() > 1e-30 { 0.5 * (s[i - 1] - s[i + 1]) / den } else { 0.0 };
                self.mess.push((i as f64 + d.clamp(-0.5, 0.5)) * h);
            }
        }
        self.mess.len()
    }
    /// Gemessene Wellenlaenge laengs eines Strahls: Median der Kammabstaende ohne den ersten (Nahfeld) und
    /// den letzten (Front). 0 = zu wenige Kaemme
    pub fn wellenlaenge_entlang(&mut self, x0: f64, y0: f64, ux: f64, uy: f64, l: f64) -> f64 {
        let n = self.kaemme(x0, y0, ux, uy, l); if n < 4 { return 0.0; }
        let mut d: Vec<f64> = self.mess.windows(2).map(|w| w[1] - w[0]).collect();
        d.remove(0); d.pop();
        d.sort_by(|a, b| a.partial_cmp(b).unwrap()); d[d.len() / 2]
    }
    /// Halber Oeffnungswinkel des Mach-Kegels (Grad) hinter Quelle qi. Gemessen wird der Rand des Gebiets, das
    /// die Welle schon erreicht hat (`erreicht`, Schwelle 1e-4 des Hoechstwerts): Nach der Kausalitaet ist
    /// ausserhalb des Kegels noch alles in Ruhe. Breite w(D) in fuenf Abständen D hinter der Quelle, tan(alpha) =
    /// Steigung der Ausgleichsgeraden. -1 = keine Messung (v <= c oder zu frueh)
    pub fn mach_winkel(&self, qi: usize) -> f64 {
        let Some(q) = self.quellen.get(qi) else { return -1.0 };
        let v = (q.vx * q.vx + q.vy * q.vy).sqrt(); if v <= self.c * 1.02 { return -1.0; }
        let tt = self.t - q.t_start; let (sx, sy) = q.pos(self.t.min(q.t_aus));
        let (ex, ey) = (q.vx / v, q.vy / v); let (nx_, ny_) = (-ey, ex);
        let dmax = tt.min(q.t_aus - q.t_start) * (v * v - self.c * self.c) / v; if dmax < 8.0 * self.dx { return -1.0; }
        let gm = self.erreicht.iter().fold(0.0f32, |a, b| a.max(*b)) as f64; if gm <= 0.0 { return -1.0; }
        let thr = 1e-4 * gm; let h = self.dx / 4.0;
        let mut pkt = Vec::new();
        for fr in [0.2, 0.325, 0.45, 0.575, 0.7] {
            let d = fr * dmax; let (px, py) = (sx - ex * d, sy - ey * d);
            let mut w = 0.0; let mut ok = true;
            for sg in [1.0f64, -1.0] {
                let mut s = 0.0; let mut letzte = None;
                loop { let (x, y) = (px + sg * nx_ * s, py + sg * ny_ * s); if x < 0.0 || y < 0.0 || x > self.breite || y > self.hoehe { break; }
                    if probe32(&self.erreicht, self.nx, self.ny, self.zelle(x, y)) > thr { letzte = Some(s); } s += h; }
                // erreicht das Gebiet den Wannenrand, ist die Messung abgeschnitten
                match letzte { Some(l) if (px + sg * nx_ * (l + 4.0 * self.dx)).clamp(0.0, self.breite) == px + sg * nx_ * (l + 4.0 * self.dx)
                    && (py + sg * ny_ * (l + 4.0 * self.dx)).clamp(0.0, self.hoehe) == py + sg * ny_ * (l + 4.0 * self.dx) => w += 0.5 * l, _ => ok = false }
            }
            if ok { pkt.push((d, w)); }
        }
        if pkt.len() < 3 { return -1.0; }
        let n = pkt.len() as f64; let mx = pkt.iter().map(|a| a.0).sum::<f64>() / n; let my = pkt.iter().map(|a| a.1).sum::<f64>() / n;
        let sxy: f64 = pkt.iter().map(|a| (a.0 - mx) * (a.1 - my)).sum(); let sxx: f64 = pkt.iter().map(|a| (a.0 - mx).powi(2)).sum();
        (sxy / sxx).atan().to_degrees()
    }
}

fn probe(f: &[f64], nx: usize, ny: usize, (x, y): (f64, f64)) -> f64 {
    if x < 0.0 || y < 0.0 || x >= (nx - 1) as f64 || y >= (ny - 1) as f64 { return 0.0; }
    let (i, j) = (x.floor() as usize, y.floor() as usize); let (fx, fy) = (x - i as f64, y - j as f64); let k = j * nx + i;
    f[k] * (1.0 - fx) * (1.0 - fy) + f[k + 1] * fx * (1.0 - fy) + f[k + nx] * (1.0 - fx) * fy + f[k + nx + 1] * fx * fy
}
fn probe32(f: &[f32], nx: usize, ny: usize, (x, y): (f64, f64)) -> f64 {
    if x < 0.0 || y < 0.0 || x >= (nx - 1) as f64 || y >= (ny - 1) as f64 { return 0.0; }
    let (i, j) = (x.floor() as usize, y.floor() as usize); let (fx, fy) = (x - i as f64, y - j as f64); let k = j * nx + i;
    f[k] as f64 * (1.0 - fx) * (1.0 - fy) + f[k + 1] as f64 * fx * (1.0 - fy) + f[k + nx] as f64 * (1.0 - fx) * fy + f[k + nx + 1] as f64 * fx * fy
}

// ---------------------------------------------------------------- Seil

pub struct Seil {
    pub n: usize, pub laenge: f64, pub kraft: f64, pub mu: f64, pub c: f64, pub dx: f64, pub dt: f64,
    pub u: Vec<f64>, pub u_alt: Vec<f64>, u_neu: Vec<f64>,
    pub gamma: f64, pub lose: bool, pub f: f64, pub amp: f64, pub erreger: bool,
    pub t: f64, t_erreger: f64, puls_t0: f64, pub puls_dauer: f64,
    /// max |u| mit Abklingzeit amax_tau
    pub amax: Vec<f64>, pub amax_tau: f64,
    akku: f64,
}
impl Seil {
    /// Seil der Laenge L (m), Spannkraft F (N), Massenbelag μ (kg/m), n Abschnitte
    pub fn neu(laenge: f64, kraft: f64, mu: f64, n: usize) -> Seil {
        let mut s = Seil { n, laenge, kraft, mu, c: 1.0, dx: laenge / n as f64, dt: 1e-3, u: vec![0.0; n + 1], u_alt: vec![0.0; n + 1], u_neu: vec![0.0; n + 1],
            gamma: 0.2, lose: false, f: 1.0, amp: 0.02, erreger: false, t: 0.0, t_erreger: 0.0, puls_t0: -1e9, puls_dauer: 0.12, amax: vec![0.0; n + 1], amax_tau: 1.5, akku: 0.0 };
        s.spannen(kraft, mu); s
    }
    pub fn spannen(&mut self, kraft: f64, mu: f64) { self.kraft = kraft; self.mu = mu; self.c = (kraft / mu).sqrt(); self.dt = 0.95 * self.dx / self.c; }
    /// Eigenfrequenz Nummer n (1, 2, ...) fuer das eingestellte Ende
    pub fn eigenfrequenz(&self, n: u32) -> f64 { if self.lose { (2 * n - 1) as f64 * self.c / (4.0 * self.laenge) } else { n as f64 * self.c / (2.0 * self.laenge) } }
    pub fn erreger_an(&mut self, an: bool) { if an && !self.erreger { self.t_erreger = self.t; } self.erreger = an; }
    pub fn puls(&mut self) { self.erreger = false; self.puls_t0 = self.t; }
    pub fn leeren(&mut self) { for v in [&mut self.u, &mut self.u_alt, &mut self.u_neu, &mut self.amax] { v.iter_mut().for_each(|a| *a = 0.0); } self.t_erreger = self.t; self.puls_t0 = -1e9; }
    fn links(&self, t: f64) -> f64 {
        if self.erreger {
            let a = ((t - self.t_erreger) * self.f).clamp(0.0, 1.0); let r = a * a * (3.0 - 2.0 * a);
            return r * self.amp * (2.0 * std::f64::consts::PI * self.f * (t - self.t_erreger)).sin();
        }
        let p = (t - self.puls_t0) / self.puls_dauer;
        if (0.0..=1.0).contains(&p) { self.amp * 2.5 * (std::f64::consts::PI * p).sin().powi(2) } else { 0.0 }
    }
    pub fn schritt(&mut self) {
        let n = self.n; let r2 = (self.c * self.dt / self.dx).powi(2); let s = self.gamma * self.dt;
        for i in 1..n { let lap = self.u[i - 1] - 2.0 * self.u[i] + self.u[i + 1]; self.u_neu[i] = (2.0 * self.u[i] - (1.0 - s) * self.u_alt[i] + r2 * lap) / (1.0 + s); }
        self.u_neu[n] = if self.lose { let lap = 2.0 * (self.u[n - 1] - self.u[n]); (2.0 * self.u[n] - (1.0 - s) * self.u_alt[n] + r2 * lap) / (1.0 + s) } else { 0.0 };
        self.u_neu[0] = self.links(self.t + self.dt);
        std::mem::swap(&mut self.u_alt, &mut self.u); std::mem::swap(&mut self.u, &mut self.u_neu);
        self.t += self.dt;
        let z = if self.amax_tau > 0.0 { (-self.dt / self.amax_tau).exp() } else { 1.0 };
        for (m, v) in self.amax.iter_mut().zip(self.u.iter()) { let a = v.abs(); *m = if a > *m * z { a } else { *m * z }; }
    }
    pub fn laufe(&mut self, sek: f64, max_schritte: u32) -> u32 {
        self.akku += sek; let mut k = 0;
        while self.akku >= self.dt && k < max_schritte { self.schritt(); self.akku -= self.dt; k += 1; }
        if k >= max_schritte { self.akku = 0.0; }
        k
    }
    /// Energie (J): kinetisch ½μv² + Spannenergie ½F(u_x)², ueber das Seil integriert
    pub fn energie(&self) -> f64 {
        let mut e = 0.0;
        for i in 0..=self.n { let v = (self.u[i] - self.u_alt[i]) / self.dt; e += 0.5 * self.mu * v * v * self.dx * if i == 0 || i == self.n { 0.5 } else { 1.0 }; }
        for i in 0..self.n { e += 0.5 * self.kraft * ((self.u[i + 1] - self.u[i]) * (self.u_alt[i + 1] - self.u_alt[i])) / self.dx; }
        e
    }
    /// Groesste Auslenkung laengs des Seils (aus amax) geteilt durch die Erregeramplitude
    pub fn verstaerkung(&self) -> f64 { self.amax.iter().fold(0.0f64, |a, b| a.max(*b)) / self.amp }
    /// Rechnung: eingeschwungene Verstaerkung max_x |U(x)|/A bei Frequenz f (gedaempfte Wellengleichung, exakt)
    pub fn verstaerkung_theorie(&self, f: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * f;
        // kappa² = (ω² − 2iγω)/c²
        let k = csqrt((w * w / (self.c * self.c), -2.0 * self.gamma * w / (self.c * self.c)));
        let fu = |z: (f64, f64)| if self.lose { ccos(z) } else { csin(z) };
        let nenner = fu(cmul(k, (self.laenge, 0.0))); let nb = cabs(nenner).max(1e-300);
        let mut m = 0.0f64;
        for i in 0..=400 { let x = self.laenge * i as f64 / 400.0; m = m.max(cabs(fu(cmul(k, (self.laenge - x, 0.0)))) / nb); }
        m
    }
}
fn cmul(a: (f64, f64), b: (f64, f64)) -> (f64, f64) { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
fn cabs(a: (f64, f64)) -> f64 { a.0.hypot(a.1) }
fn csqrt(a: (f64, f64)) -> (f64, f64) { let r = cabs(a); let re = ((r + a.0) / 2.0).sqrt(); let im = ((r - a.0) / 2.0).sqrt() * if a.1 < 0.0 { -1.0 } else { 1.0 }; (re, im) }
fn csin(a: (f64, f64)) -> (f64, f64) { (a.0.sin() * a.1.cosh(), a.0.cos() * a.1.sinh()) }
fn ccos(a: (f64, f64)) -> (f64, f64) { (a.0.cos() * a.1.cosh(), -a.0.sin() * a.1.sinh()) }
