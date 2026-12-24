//! Optik-Tisch: Strahlverfolgung in 2D (Einheit mm, y nach unten, Winkel in rad, Richtung (cos w, sin w)).
//! Unabhaengig von der Teilchen-Welt. Eingabe: `Aufbau` (Quellen und Elemente), Ausgabe: `Ergebnis`
//! (Strahlsegmente, Schirmprofile, Ziele, Lampenspektren). Modelle und Darstellungstricks sind jeweils
//! an Ort und Stelle und in DOKU/PHYSIK.md ("Optik-Tisch") benannt.
//! Datensatz-Typen: 1 Laser, 2 Lampe, 3 Spiegel, 4 Hohlspiegel, 5 Linse, 6 Prisma, 7 Block, 8 Farbfilter,
//! 9 Polfilter, 10 Spalt/Gitter, 11 Schirm, 12 Ziel, 13 Blocker, 14 Strahlteiler, 15 Tropfen, 16 Streumedium,
//! 17 Leuchtstoff, 18 Fotozelle, 19 Kalkspat, 20 Gegenstand.
//! Jeder Strahl traegt Brechzahl des Mediums, optische Weglaenge und Phase (Interferenz kohaerenter Laserstrahlen an Zielen und Schirmen).
pub mod glas;
pub mod farbe;
pub mod spektrum;
pub mod kristall;
pub mod foto;

use std::f64::consts::{PI, FRAC_PI_2};

pub use glas::brechzahl;

pub const BINS: usize = 400;
/// hoechstens so viele Wechselwirkungen je Strahl
pub const MAX_WECHSELWIRKUNGEN: u32 = 40;
/// hoechstens so viele Segmente (danach `gekappt`)
pub const MAX_SEGMENTE: usize = 40000;
/// Teilstrahlen unter diesem Bruchteil der Ausgangsintensitaet werden nicht weiterverfolgt
pub const SCHWELLE: f64 = 0.005;
const EPS: f64 = 1e-7;
const KEIN: usize = usize::MAX;

#[derive(Clone, Copy, Debug)]
pub struct Element { pub typ: i32, pub id: i64, pub x: f64, pub y: f64, pub w: f64, pub a: f64, pub b: f64, pub c: f64, pub d: f64, pub e: f64 }

#[derive(Clone, Debug)]
pub struct Aufbau { pub breite: f64, pub hoehe: f64, pub elemente: Vec<Element> }

#[derive(Clone, Debug)]
pub struct SchirmErg { pub id: i64, pub rgb: Vec<[f64; 3]>, pub summe: f64 }
#[derive(Clone, Debug)]
pub struct ZielErg { pub id: i64, pub getroffen: bool, pub summe: f64, pub nm: f64, pub kohaerent: bool }
#[derive(Clone, Debug)]
pub struct ZelleErg { pub id: i64, pub strom: f64, pub photonen: f64, pub ekin_max_ev: f64, pub grenz_nm: f64, pub austritt_ev: f64 }
#[derive(Clone, Debug)]
pub struct LampeErg { pub id: i64, pub linien: Vec<(f64, f64)> }

#[derive(Clone, Debug, Default)]
pub struct Ergebnis {
    /// [x1, y1, x2, y2, nm, I, n] (n = Brechzahl des Mediums, in dem das Segment verlaeuft)
    pub segmente: Vec<[f64; 7]>,
    pub schirme: Vec<SchirmErg>,
    pub ziele: Vec<ZielErg>,
    pub zellen: Vec<ZelleErg>,
    pub lampen: Vec<LampeErg>,
    pub gekappt: bool,
    /// Summe der Intensitaet, die am Tischrand endet (fuer die Energiebilanz)
    pub rand: f64,
    /// Zahl der wegen ungueltiger Werte ignorierten Elemente
    pub verworfen: usize,
}

// ------------------------------------------------------------------ Vektoren
type V = [f64; 2];
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn kreuz(a: V, b: V) -> f64 { a[0] * b[1] - a[1] * b[0] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1]] }
fn add(a: V, b: V, s: f64) -> V { [a[0] + s * b[0], a[1] + s * b[1]] }
fn norm(a: V) -> Option<V> {
    let l = (a[0] * a[0] + a[1] * a[1]).sqrt();
    if l.is_finite() && l > 1e-12 { Some([a[0] / l, a[1] / l]) } else { None }
}
fn spiegle(d: V, n: V) -> V { let k = 2.0 * dot(d, n); [d[0] - k * n[0], d[1] - k * n[1]] }

// ------------------------------------------------------------------ Polarisation
/// Polarisationszustand eines Strahls.
/// `Lin(phi)`: voll linear polarisiert, phi = Winkel der Schwingungsrichtung gegen die Tischebene
/// (0 = p, in der Einfallsebene = Tischebene; pi/2 = s, senkrecht dazu).
/// `Mix(fp)`: inkoharente Mischung, Anteil fp der Intensitaet in p, 1 - fp in s; Mix(0,5) = unpolarisiert.
/// **Modell**: Reflektiertes Licht aus unpolarisiertem Licht bleibt eine p/s-Mischung (teilpolarisiert) mit
/// den richtigen Anteilen R_p und R_s; Phasenspruenge (Totalreflexion, Brewster) werden nicht verfolgt.
#[derive(Clone, Copy, Debug)]
enum Pol { Lin(f64), Mix(f64) }

/// Fresnel-Aufspaltung: (I_reflektiert, Pol_r, I_durchgelassen, Pol_t) fuer Intensitaet `i`, rs, rp = Amplitudenkoeffizienten
fn fresnel_pol(pol: Pol, i: f64, rs: f64, rp: f64) -> (f64, Pol, f64, Pol) {
    let (rs2, rp2) = (rs * rs, rp * rp);
    match pol {
        Pol::Mix(fp) => {
            let irp = i * fp * rp2;
            let irs = i * (1.0 - fp) * rs2;
            let itp = i * fp * (1.0 - rp2);
            let its = i * (1.0 - fp) * (1.0 - rs2);
            let ir = irp + irs;
            let it = itp + its;
            let pr = if ir > 1e-300 { Pol::Mix(irp / ir) } else { Pol::Mix(0.5) };
            let pt = if it > 1e-300 { Pol::Mix(itp / it) } else { Pol::Mix(0.5) };
            (ir, pr, it, pt)
        }
        Pol::Lin(phi) => {
            let (es, ep) = (phi.sin(), phi.cos());
            let (ers, erp) = (rs * es, rp * ep);
            let ir = i * (ers * ers + erp * erp);
            let (ets, etp) = (es * (1.0 - rs2).max(0.0).sqrt(), ep * (1.0 - rp2).max(0.0).sqrt());
            let it = i * (ets * ets + etp * etp);
            (ir, Pol::Lin(ers.atan2(erp)), it, Pol::Lin(ets.atan2(etp)))
        }
    }
}

// ------------------------------------------------------------------ interne Szene
#[derive(Clone, Copy)]
enum Art {
    /// b_nm = Feinverschiebung laengs der Normalen (nm)
    Spiegel { b_nm: f64 },
    Hohl { f: f64 },
    Linse { f587: f64, glas: i32 },
    Filter { mitte: f64, sigma: f64 },
    Pol { achse: f64 },
    Gitter { n: f64, b_nm: f64, g_nm: f64 },
    Schirm { idx: usize },
    Blocker,
    /// Grenzflaeche eines Glaskoerpers, n_out = nach aussen zeigende Normale
    Glas { glas: i32, n_out: V },
    /// Strahlteiler mit Reflexionsgrad r
    Teiler { r: f64 },
    /// Leuchtstoff: Anregungskante, Emissionswellenlaenge (nm), Quantenausbeute
    Leucht { kante: f64, em: f64, q: f64 },
    Zelle { idx: usize },
    /// Kante eines Streumediums
    Streu { gebiet: usize, kante: usize },
    /// Kante eines Kalkspat-Plaettchens; lang = grosse Seite (Ein-/Austritt), sonst geschwaerzte Stirnflaeche
    Kalk { idx: usize, lang: bool, n_out: V },
}

#[derive(Clone, Copy)]
struct Flaeche { a: V, b: V, mitte: V, t: V, nrm: V, art: Art }

struct SchirmAk { id: i64, a: V, t: V, nrm: V, laenge: f64, xyz: Vec<[f64; 3]>, summe: f64, koh: Vec<(u32, Schluessel, f64, f64)> }
type Schluessel = (i64, u32, u64);
/// Beitrag eines kohaerenten Strahls: (Herkunft, Intensitaet, Phase)
type Beitrag = (Schluessel, f64, f64);
struct ZielAk { id: i64, c: V, r: f64, getroffen: bool, summe: f64, summe_nm: f64, koh: Vec<Beitrag>, kohaerent: bool }
struct ZelleAk { id: i64, w: f64, strom: f64, photonen: f64, ekin: f64, getroffen: bool }
struct TropfenAk { c: V, r: f64, glas: i32 }
struct StreuAk { id: i64, c: V, t: V, nrm: V, ha: f64, hb: f64, k: f64, p: f64, basis: usize, ang: [[f64; 2]; 4] }

#[derive(Clone, Copy)]
struct Strahl {
    p: V, d: V, nm: f64, i: f64, i_ref: f64, pol: Pol,
    tiefe: u32, skip: usize,
    /// Fan-Aufweitung (rad) und Weg seit dem Faecher: fuer die Breite des Flecks auf dem Schirm
    spread: f64, s: f64,
    /// Brechzahl des Mediums, optische Weglaenge (mm), zusaetzliche Phase (rad)
    n: f64, opl: f64, ph: f64,
    /// Herkunft: Quelle-id, Strahlindex; koh = Laserstrahl, der mit gleicher Herkunft interferieren darf
    quelle: i64, idx: u32, koh: bool,
    /// Querschnitt des Buendels, das der Strahl vertritt (mm, an der Quelle) und Aufweitung (rad): nur Lampen, fuer die Tropfen-Verfeinerung
    breite: f64, dth: f64,
    /// gestreutes Licht streut nicht erneut
    keinstreu: bool,
    /// im Kalkspat: Zustand des Strahls
    kr: Option<Kr>,
}

/// Zustand eines Strahls im Kalkspat: Austrittsrichtung (= Einfallsrichtung), Brechzahl der Welle, Wellennormale, ausserordentlich?
#[derive(Clone, Copy)]
struct Kr { d_aus: V, n_w: f64, s: V, e: bool }

fn neu_strahl(p: V, d: V, nm: f64, i: f64, pol: Pol, quelle: i64, idx: u32, koh: bool) -> Strahl {
    Strahl { p, d, nm, i, i_ref: i, pol, tiefe: 0, skip: KEIN, spread: 0.0, s: 0.0, n: 1.0, opl: 0.0, ph: 0.0,
        quelle, idx, koh, breite: 0.0, dth: 0.0, keinstreu: false, kr: None }
}

fn phase(r: &Strahl) -> f64 {
    let x = r.opl * 1e6 / r.nm;
    2.0 * PI * (x - x.floor()) + r.ph
}
fn schluessel(r: &Strahl) -> Schluessel { (r.quelle, r.idx, r.nm.to_bits()) }

/// Kohaerente Summe: Beitraege gleicher Herkunft (Quelle, Strahlindex, Wellenlaenge) werden als komplexe Amplituden
/// sqrt(I) e^(i phi) addiert. Rueckgabe je Gruppe (Schluessel, Intensitaet, Anzahl).
fn koh_gruppen<K: Ord + Copy>(mut l: Vec<(K, Schluessel, f64, f64)>) -> Vec<(K, Schluessel, f64, usize)> {
    l.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let mut aus = Vec::new();
    let mut k = 0;
    while k < l.len() {
        let mut j = k;
        let (mut re, mut im) = (0.0, 0.0);
        while j < l.len() && l[j].0 == l[k].0 && l[j].1 == l[k].1 {
            let a = l[j].2.max(0.0).sqrt();
            re += a * l[j].3.cos(); im += a * l[j].3.sin();
            j += 1;
        }
        aus.push((l[k].0, l[k].1, re * re + im * im, j - k));
        k = j;
    }
    aus
}

fn flaeche_linie(el: &Element, laenge: f64, art: Art) -> Flaeche {
    let t = [el.w.cos(), el.w.sin()];
    let nrm = [-el.w.sin(), el.w.cos()];
    let m = [el.x, el.y];
    Flaeche { a: add(m, t, -laenge / 2.0), b: add(m, t, laenge / 2.0), mitte: m, t, nrm, art }
}

fn endlich(v: &[f64]) -> bool { v.iter().all(|x| x.is_finite() && x.abs() < 1e7) }
fn positiv(x: f64) -> bool { x.is_finite() && x > 0.0 && x < 1e6 }

/// Schnitt Strahl - Strecke: Entfernung t > EPS oder None
fn schnitt_strecke(p: V, d: V, a: V, b: V) -> Option<f64> {
    let e = sub(b, a);
    let den = kreuz(d, e);
    if den.abs() < 1e-12 { return None; }
    let ap = sub(a, p);
    let t = kreuz(ap, e) / den;
    let u = kreuz(ap, d) / den;
    if t > EPS && u >= -1e-9 && u <= 1.0 + 1e-9 { Some(t) } else { None }
}

fn schnitt_kreis(p: V, d: V, c: V, r: f64) -> Option<f64> {
    let m = sub(p, c);
    let bq = dot(m, d);
    let cq = dot(m, m) - r * r;
    let disk = bq * bq - cq;
    if disk < 0.0 { return None; }
    let w = disk.sqrt();
    let t1 = -bq - w;
    let t2 = -bq + w;
    if t1 > EPS { Some(t1) } else if t2 > EPS { Some(t2) } else { None }
}

fn rand_t(p: V, d: V, bx: f64, hy: f64) -> f64 {
    let mut t = f64::INFINITY;
    if d[0] > 1e-15 { t = t.min((bx - p[0]) / d[0]); } else if d[0] < -1e-15 { t = t.min(-p[0] / d[0]); }
    if d[1] > 1e-15 { t = t.min((hy - p[1]) / d[1]); } else if d[1] < -1e-15 { t = t.min(-p[1] / d[1]); }
    t.max(0.0)
}

/// Fraunhofer-Intensitaet I(u), u = sin(theta) - sin(theta_ein); b, g, lambda in nm.
fn beugung_i(n: f64, u: f64, b_nm: f64, g_nm: f64, lam: f64) -> f64 {
    let x = PI * b_nm * u / lam;
    let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
    let hue = sinc * sinc;
    if n <= 1.5 { return hue; }
    // n == 2 (Doppelspalt): cos^2; allgemein [sin(N y)/(N sin y)]^2
    let y = PI * g_nm * u / lam;
    let s = y.sin();
    let gitter = if s.abs() < 1e-9 { 1.0 } else { let q = (n * y).sin() / (n * s); q * q };
    hue * gitter
}

fn sinc2(x: f64) -> f64 { if x.abs() < 1e-9 { 1.0 } else { let s = x.sin() / x; s * s } }

// ------------------------------------------------------------------ Quellen
fn quellen(el: &Element, lampen: &mut Vec<LampeErg>) -> Option<Vec<Strahl>> {
    let t = [el.w.cos(), el.w.sin()];
    let nrm = [-el.w.sin(), el.w.cos()];
    let m = [el.x, el.y];
    let mut v = Vec::new();
    match el.typ {
        1 => {
            let nm = el.a;
            if !nm.is_finite() || nm <= 0.0 { return None; }
            let nm = nm.clamp(200.0, 2500.0);
            let n = if el.d.is_finite() { (el.d.round() as i64).clamp(1, 10000) as usize } else { return None };
            let breite = if el.c.is_finite() { el.c.max(0.0) } else { return None };
            let pol = if el.b.is_finite() { Pol::Lin(el.b) } else { Pol::Mix(0.5) };
            for k in 0..n {
                let off = if n == 1 { 0.0 } else { ((k as f64) / ((n - 1) as f64) - 0.5) * breite };
                let i = 1.0 / n as f64;
                v.push(neu_strahl(add(m, nrm, off), t, nm, i, pol, el.id, k as u32, true));
            }
        }
        2 => {
            if !el.a.is_finite() || el.a.abs() > 1e6 { return None; }
            let sp = spektrum::spektrum(el.a.round() as i32)?;
            let breite = if el.b.is_finite() { el.b.max(0.0) } else { return None };
            let n = if el.c.is_finite() { (el.c.round() as i64).clamp(1, 5000) as usize } else { return None };
            let div = if el.d.is_finite() { el.d.abs().min(1.5) } else { return None };
            for k in 0..n {
                let f = if n == 1 { 0.0 } else { 2.0 * (k as f64) / ((n - 1) as f64) - 1.0 };
                let w = el.w + f * div;
                let d = [w.cos(), w.sin()];
                let p = add(m, nrm, f * breite / 2.0);
                for &(nm, g) in &sp {
                    let i = g / n as f64;
                    let mut r = neu_strahl(p, d, nm, i, Pol::Mix(0.5), el.id, k as u32, false);
                    // Buendelquerschnitt je Strahl (fuer die Tropfen-Verfeinerung)
                    if n > 1 { r.breite = breite / (n - 1) as f64; r.dth = 2.0 * div / (n - 1) as f64; }
                    v.push(r);
                }
            }
            lampen.push(LampeErg { id: el.id, linien: sp });
        }
        20 => {
            // Gegenstand: leuchtender Pfeil. Fuss bei (x,y), Spitze bei (x,y) + a * Normale (-sin w, cos w) (bei w = 0 nach unten; a < 0 erlaubt).
            // Von Fuss, Mitte und Spitze geht je ein divergenter Faecher in Richtung w aus.
            if !el.a.is_finite() || el.a.abs() > 1e6 { return None; }
            let sp = spektrum::spektrum(if el.b.is_finite() { el.b.round() as i32 } else { 0 })?;
            let n = if el.c.is_finite() { (el.c.round() as i64).clamp(1, 101) as usize } else { 7 };
            let div = if el.d.is_finite() { el.d.abs().min(1.5) } else { 0.12 };
            for (pk, anteil) in [0.0, 0.5, 1.0].iter().enumerate() {
                let p = add(m, nrm, anteil * el.a);
                for k in 0..n {
                    let f = if n == 1 { 0.0 } else { 2.0 * (k as f64) / ((n - 1) as f64) - 1.0 };
                    let w = el.w + f * div;
                    let d = [w.cos(), w.sin()];
                    for &(nm, g) in &sp {
                        let i = g / (3 * n) as f64;
                        v.push(neu_strahl(p, d, nm, i, Pol::Mix(0.5), el.id, (pk * 1000 + k) as u32, false));
                    }
                }
            }
            lampen.push(LampeErg { id: el.id, linien: sp });
        }
        _ => return None,
    }
    Some(v)
}

// ------------------------------------------------------------------ Hauptrechnung
fn pseudo(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 11) as f64) / ((1u64 << 53) as f64)
}

fn drehe(d: V, w: f64) -> V { let (c, s) = (w.cos(), w.sin()); [d[0] * c - d[1] * s, d[0] * s + d[1] * c] }

/// Vier Kanten eines Rechtecks (Reihenfolge: v = -hb, u = +ha, v = +hb, u = -ha; u laengs t, v laengs n); Rueckgabe: Index der ersten Kante.
fn rechteck(fl: &mut Vec<Flaeche>, c: V, t: V, n: V, ha: f64, hb: f64, mut mk: impl FnMut(usize, V) -> Art) -> usize {
    let basis = fl.len();
    let ecke = |u: f64, v: f64| -> V { [c[0] + u * t[0] + v * n[0], c[1] + u * t[1] + v * n[1]] };
    let neg = |a: V| -> V { [-a[0], -a[1]] };
    let kanten = [
        (ecke(-ha, -hb), ecke(ha, -hb), neg(n), t),
        (ecke(ha, -hb), ecke(ha, hb), t, n),
        (ecke(ha, hb), ecke(-ha, hb), n, neg(t)),
        (ecke(-ha, hb), ecke(-ha, -hb), neg(t), neg(n)),
    ];
    for (k, (a, b, no, tg)) in kanten.iter().enumerate() {
        fl.push(Flaeche { a: *a, b: *b, mitte: [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], t: *tg, nrm: *no, art: mk(k, *no) });
    }
    basis
}

/// Kreis fuer Tropfen: wie `schnitt_kreis`, aber mit groesserer Schwelle (der Strahl startet auf dem Kreis)
fn schnitt_kreis_tr(p: V, d: V, c: V, r: f64) -> Option<f64> {
    let m = sub(p, c);
    let bq = dot(m, d);
    let cq = dot(m, m) - r * r;
    let disk = bq * bq - cq;
    if disk < 0.0 { return None; }
    let w = disk.sqrt();
    let (t1, t2) = (-bq - w, -bq + w);
    if t1 > 1e-6 { Some(t1) } else if t2 > 1e-6 { Some(t2) } else { None }
}

/// Brechzahl der Welle im einachsigen Kristall (Wellennormale s, Achse a): 1/n^2 = cos^2/n_o^2 + sin^2/n_e^2
fn n_eff(s: V, a: V, no: f64, ne: f64) -> f64 {
    let (c, sn) = (dot(a, s), kreuz(a, s));
    1.0 / (c * c / (no * no) + sn * sn / (ne * ne)).sqrt()
}

/// Strahlrichtung (Energierichtung) des ausserordentlichen Strahls: tan(psi) = (n_o^2/n_e^2) tan(beta), beta = Winkel der Wellennormale zur Achse.
fn e_strahl(s: V, a: V, no: f64, ne: f64) -> V {
    let (mut a, mut c) = (a, dot(a, s));
    if c < 0.0 { a = [-a[0], -a[1]]; c = -c; }
    let sn = kreuz(a, s);
    let psi = (no * no / (ne * ne) * sn).atan2(c);
    drehe(a, psi)
}

/// Eintritt in das Kalkspat-Plaettchen: Aufspaltung in ordentlichen (o, senkrecht zum Hauptschnitt polarisiert, phi = pi/2)
/// und ausserordentlichen Strahl (e, in der Tischebene polarisiert, phi = 0). **Modell** (siehe DOKU/PHYSIK.md):
/// Wellennormale aus dem Brechungsgesetz mit n_e(theta) (Tangentialkomponente bleibt erhalten, Bisektion), Strahlrichtung
/// mit Walk-off; die Intensitaeten folgen Malus aus der einfallenden Polarisation; Fresnel isotrop mit der Brechzahl der Welle.
fn kalk_ein(r: &Strahl, n_out: V, achse: V, fl_k: usize, stapel: &mut Vec<Strahl>) {
    let (no, ne) = kristall::calcit(r.nm);
    let ni = [-n_out[0], -n_out[1]];
    let tf = [-ni[1], ni[0]];
    let ci = dot(r.d, ni).clamp(0.0, 1.0);
    let sin_i = dot(r.d, tf).clamp(-1.0, 1.0);
    if ci <= 1e-9 { return; }
    let (fe, fo) = match r.pol { Pol::Mix(fp) => (fp, 1.0 - fp), Pol::Lin(phi) => { let c = phi.cos(); (c * c, 1.0 - c * c) } };
    let mut refl = 0.0;
    for e in [false, true] {
        let anteil = if e { fe } else { fo };
        if anteil <= 1e-12 { continue; }
        let wn = |al: f64| -> V { [al.cos() * ni[0] + al.sin() * tf[0], al.cos() * ni[1] + al.sin() * tf[1]] };
        let neff = |s: V| if e { n_eff(s, achse, no, ne) } else { no };
        let (mut lo, mut hi) = (-FRAC_PI_2, FRAC_PI_2);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if neff(wn(mid)) * mid.sin() < sin_i { lo = mid } else { hi = mid }
        }
        let al = 0.5 * (lo + hi);
        let s = wn(al);
        let n_w = neff(s);
        let ct = al.cos();
        let rs = (ci - n_w * ct) / (ci + n_w * ct);
        let rp = (n_w * ci - ct) / (n_w * ci + ct);
        let (ir, _, it, pt) = fresnel_pol(if e { Pol::Lin(0.0) } else { Pol::Lin(PI / 2.0) }, r.i * anteil, rs, rp);
        refl += ir;
        let (sd, n_gr) = if e { let sdir = e_strahl(s, achse, no, ne); (sdir, n_w * dot(sdir, s).clamp(0.0, 1.0)) } else { (s, no) };
        if it > 1e-9 {
            stapel.push(Strahl { d: sd, i: it, pol: pt, n: n_gr, skip: fl_k, kr: Some(Kr { d_aus: r.d, n_w, s, e }),
                koh: false, breite: 0.0, dth: 0.0, ..*r });
        }
    }
    if refl > SCHWELLE * r.i_ref {
        stapel.push(Strahl { d: spiegle(r.d, n_out), i: refl, pol: Pol::Mix(0.5), skip: fl_k, koh: false, breite: 0.0, dth: 0.0, ..*r });
    }
}

pub fn rechne(a: &Aufbau) -> Ergebnis {
    let mut erg = Ergebnis::default();
    let (bx, hy) = (a.breite, a.hoehe);
    let mut fl: Vec<Flaeche> = Vec::new();
    let mut schirme: Vec<SchirmAk> = Vec::new();
    let mut ziele: Vec<ZielAk> = Vec::new();
    let mut zellen: Vec<ZelleAk> = Vec::new();
    let mut tropfen: Vec<TropfenAk> = Vec::new();
    let mut streu: Vec<StreuAk> = Vec::new();
    let mut kalk: Vec<V> = Vec::new();
    let mut start: Vec<Strahl> = Vec::new();

    for el in &a.elemente {
        if !endlich(&[el.x, el.y, el.w]) { erg.verworfen += 1; continue; }
        let ok = match el.typ {
            1 | 2 | 20 => match quellen(el, &mut erg.lampen) { Some(v) => { start.extend(v); true } None => false },
            3 => positiv(el.a) && {
                let b = if el.b.is_finite() { el.b.clamp(-2000.0, 2000.0) } else { 0.0 };
                fl.push(flaeche_linie(el, el.a, Art::Spiegel { b_nm: b })); true
            },
            4 => positiv(el.a) && el.b.is_finite() && el.b.abs() > 1e-6 && el.b.abs() < 1e9 && { fl.push(flaeche_linie(el, el.a, Art::Hohl { f: el.b })); true },
            5 => {
                let glas = el.c.round() as i32;
                positiv(el.a) && el.b.is_finite() && el.b.abs() > 1e-6 && el.b.abs() < 1e9 && el.c.is_finite()
                    && glas::brechzahl(glas, 587.6) > 1.0 && { fl.push(flaeche_linie(el, el.a, Art::Linse { f587: el.b, glas })); true }
            }
            6 => {
                let glas = el.c.round() as i32;
                if positiv(el.a) && el.c.is_finite() && glas::brechzahl(glas, 587.6) > 1.0 {
                    let r = el.a / 3f64.sqrt();
                    let c = [el.x, el.y];
                    let ecken: Vec<V> = (0..3).map(|k| { let w = el.w + (k as f64) * 2.0 * PI / 3.0; [c[0] + r * w.cos(), c[1] + r * w.sin()] }).collect();
                    polygon(&mut fl, &ecken, c, glas);
                    true
                } else { false }
            }
            7 => {
                let glas = el.c.round() as i32;
                if positiv(el.a) && positiv(el.b) && el.c.is_finite() && glas::brechzahl(glas, 587.6) > 1.0 {
                    let t = [el.w.cos(), el.w.sin()];
                    let n = [-el.w.sin(), el.w.cos()];
                    let c = [el.x, el.y];
                    let ecke = |s1: f64, s2: f64| -> V { [c[0] + s1 * t[0] * el.a / 2.0 + s2 * n[0] * el.b / 2.0, c[1] + s1 * t[1] * el.a / 2.0 + s2 * n[1] * el.b / 2.0] };
                    polygon(&mut fl, &[ecke(-1.0, -1.0), ecke(1.0, -1.0), ecke(1.0, 1.0), ecke(-1.0, 1.0)], c, glas);
                    true
                } else { false }
            }
            8 => positiv(el.a) && el.b.is_finite() && positiv(el.c) && {
                // Breite c = Halbwertsbreite (FWHM): sigma = FWHM / (2 sqrt(2 ln 2))
                fl.push(flaeche_linie(el, el.a, Art::Filter { mitte: el.b, sigma: el.c / 2.354820045 })); true
            },
            9 => positiv(el.a) && el.b.is_finite() && { fl.push(flaeche_linie(el, el.a, Art::Pol { achse: el.b })); true },
            10 => positiv(el.a) && el.b.is_finite() && positiv(el.c) && positiv(el.d) && {
                fl.push(flaeche_linie(el, el.a, Art::Gitter { n: el.b.round().max(1.0), b_nm: el.c * 1000.0, g_nm: el.d * 1000.0 })); true
            },
            11 => positiv(el.a) && {
                let f = flaeche_linie(el, el.a, Art::Schirm { idx: schirme.len() });
                schirme.push(SchirmAk { id: el.id, a: f.a, t: f.t, nrm: f.nrm, laenge: el.a, xyz: vec![[0.0; 3]; BINS], summe: 0.0, koh: Vec::new() });
                fl.push(f); true
            },
            12 => positiv(el.a) && { ziele.push(ZielAk { id: el.id, c: [el.x, el.y], r: el.a, getroffen: false, summe: 0.0, summe_nm: 0.0, koh: Vec::new(), kohaerent: false }); true },
            13 => positiv(el.a) && { fl.push(flaeche_linie(el, el.a, Art::Blocker)); true },
            // Strahlteiler: b = Reflexionsgrad (Standard 0,5)
            14 => positiv(el.a) && {
                let r = if el.b.is_finite() { el.b.clamp(0.0, 1.0) } else { 0.5 };
                fl.push(flaeche_linie(el, el.a, Art::Teiler { r })); true
            },
            // Tropfen: a = Radius, c = Glas (Standard 3 = Wasser)
            15 => {
                let glas = if el.c.is_finite() { el.c.round() as i32 } else { 3 };
                positiv(el.a) && glas::brechzahl(glas, 587.6) > 1.0 && { tropfen.push(TropfenAk { c: [el.x, el.y], r: el.a, glas }); true }
            }
            // Streumedium: a = Laenge laengs w, b = Dicke, c = Streukoeffizient 1/m bei 550 nm, d = Art (0 Rayleigh, 1 neutral)
            16 => positiv(el.a) && positiv(el.b) && el.c.is_finite() && el.c >= 0.0 && el.c < 1e6 && {
                let t = [el.w.cos(), el.w.sin()];
                let n = [-el.w.sin(), el.w.cos()];
                let basis = rechteck(&mut fl, [el.x, el.y], t, n, el.a / 2.0, el.b / 2.0, |k, _| Art::Streu { gebiet: streu.len(), kante: k });
                // feste Streurichtungen (Darstellungstrick): LCG mit Seed aus der Element-id, damit das Bild beim Ziehen nicht flackert
                let mut seed = (el.id as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03;
                let mut ang = [[0.0; 2]; 4];
                for j in 0..4 { for s in 0..2 { ang[j][s] = 0.35 + pseudo(&mut seed) * (PI - 0.7); } }
                let art = if el.d.is_finite() && el.d.round() as i64 == 1 { 0.0 } else { 4.0 };
                streu.push(StreuAk { id: el.id, c: [el.x, el.y], t, nrm: n, ha: el.a / 2.0, hb: el.b / 2.0, k: el.c / 1000.0, p: art, basis, ang });
                true
            },
            // Leuchtstoff: b = Anregungskante nm, c = Emissionswellenlaenge nm (Standard 520), d = Quantenausbeute (Standard 0,8)
            17 => positiv(el.a) && positiv(el.b) && {
                let em = if el.c.is_finite() && el.c > 0.0 { el.c.clamp(100.0, 5000.0) } else { 520.0 };
                let q = if el.d.is_finite() { el.d.clamp(0.0, 1.0) } else { 0.8 };
                fl.push(flaeche_linie(el, el.a, Art::Leucht { kante: el.b, em, q })); true
            },
            // Fotozelle: b = Kathodenmaterial 0..5
            18 => positiv(el.a) && el.b.is_finite() && (0.0..5.5).contains(&el.b.round()) && {
                let m = el.b.round() as usize;
                fl.push(flaeche_linie(el, el.a, Art::Zelle { idx: zellen.len() }));
                zellen.push(ZelleAk { id: el.id, w: foto::AUSTRITT_EV[m], strom: 0.0, photonen: 0.0, ekin: 0.0, getroffen: false });
                true
            },
            // Kalkspat: a = Laenge, b = Dicke, c = Winkel der optischen Achse gegen w
            19 => positiv(el.a) && positiv(el.b) && el.c.is_finite() && el.c.abs() < 1e6 && {
                let t = [el.w.cos(), el.w.sin()];
                let n = [-el.w.sin(), el.w.cos()];
                let idx = kalk.len();
                kalk.push([(el.w + el.c).cos(), (el.w + el.c).sin()]);
                rechteck(&mut fl, [el.x, el.y], t, n, el.a / 2.0, el.b / 2.0, |k, no| Art::Kalk { idx, lang: k % 2 == 0, n_out: no });
                true
            },
            _ => false,
        };
        if !ok { erg.verworfen += 1; }
    }

    // Strahlen innerhalb des Tisches
    start.retain(|r| r.p[0] >= 0.0 && r.p[0] <= bx && r.p[1] >= 0.0 && r.p[1] <= hy);
    // Tropfen-Verfeinerung (Darstellungstrick): Lampenstrahlen mit Buendelquerschnitt, die einen Tropfen von aussen treffen, werden
    // durch m parallele Teilstrahlen ueber ihren Querschnitt ersetzt; m so, dass hoechstens etwa 4000 Teilstrahlen entstehen (hoechstens 41).
    let n_lampe = start.iter().filter(|s| s.breite > 0.0 || s.dth > 0.0).count();
    let m_fein = if tropfen.is_empty() || n_lampe == 0 { 1 } else { (4000 / n_lampe).clamp(1, 41) };
    let m_fein = if m_fein < 3 { 1 } else { m_fein };
    let mut stapel: Vec<Strahl> = start.into_iter().rev().collect();
    erg.segmente.reserve(1024);

    'alle: while let Some(mut r) = stapel.pop() {
        loop {
            if r.tiefe >= MAX_WECHSELWIRKUNGEN { break; }
            if erg.segmente.len() >= MAX_SEGMENTE { erg.gekappt = true; stapel.clear(); break 'alle; }
            // naechster Treffer
            let mut tb = rand_t(r.p, r.d, bx, hy);
            let mut ziel_k = KEIN;
            let mut fl_k = KEIN;
            let mut tr_k = KEIN;
            for (k, f) in fl.iter().enumerate() {
                if k == r.skip { continue; }
                if let Some(t) = schnitt_strecke(r.p, r.d, f.a, f.b) { if t < tb { tb = t; fl_k = k; ziel_k = KEIN; tr_k = KEIN; } }
            }
            for (k, z) in ziele.iter().enumerate() {
                if let Some(t) = schnitt_kreis(r.p, r.d, z.c, z.r) { if t < tb { tb = t; ziel_k = k; fl_k = KEIN; tr_k = KEIN; } }
            }
            for (k, t) in tropfen.iter().enumerate() {
                if let Some(tt) = schnitt_kreis_tr(r.p, r.d, t.c, t.r) { if tt < tb { tb = tt; tr_k = k; fl_k = KEIN; ziel_k = KEIN; } }
            }
            if !tb.is_finite() { break; }
            let q = add(r.p, r.d, tb);
            if tr_k != KEIN && m_fein > 1 {
                let w = r.breite + r.dth * (r.s + tb);
                let nout = norm(sub(q, tropfen[tr_k].c)).unwrap_or([1.0, 0.0]);
                if w > 0.0 && dot(r.d, nout) < 0.0 {
                    let perp = [-r.d[1], r.d[0]];
                    let m = m_fein as f64;
                    for j in (0..m_fein).rev() {
                        let off = ((j as f64 + 0.5) / m - 0.5) * w;
                        stapel.push(Strahl { p: add(r.p, perp, off), i: r.i / m, i_ref: r.i_ref / m, breite: 0.0, dth: 0.0, ..r });
                    }
                    continue 'alle;
                }
            }
            erg.segmente.push([r.p[0], r.p[1], q[0], q[1], r.nm, r.i, r.n]);
            r.s += tb;
            r.opl += r.n * tb;
            if fl_k == KEIN && ziel_k == KEIN && tr_k == KEIN { erg.rand += r.i; break; }
            if ziel_k != KEIN {
                let z = &mut ziele[ziel_k];
                z.getroffen = true;
                if r.koh { z.koh.push((schluessel(&r), r.i, phase(&r))); } else { z.summe += r.i; z.summe_nm += r.i * r.nm; }
                break;
            }
            let f: Flaeche = if tr_k != KEIN {
                let t = &tropfen[tr_k];
                let nout = norm(sub(q, t.c)).unwrap_or([1.0, 0.0]);
                Flaeche { a: q, b: q, mitte: t.c, t: [-nout[1], nout[0]], nrm: nout, art: Art::Glas { glas: t.glas, n_out: nout } }
            } else { fl[fl_k] };
            r.p = q;
            r.skip = if tr_k != KEIN { KEIN } else { fl_k };
            r.tiefe += 1;
            match f.art {
                Art::Blocker => break,
                Art::Spiegel { b_nm } => {
                    // Modell: Phasensprung pi bei Reflexion; Feinverschiebung b verlaengert den Weg um 2 b cos(Einfallswinkel)
                    r.opl += 2.0 * b_nm * 1e-6 * dot(r.d, f.nrm).abs();
                    r.ph += PI;
                    r.d = spiegle(r.d, f.nrm);
                }
                Art::Hohl { f: brenn } => {
                    r.ph += PI; r.breite = 0.0; r.dth = 0.0;
                    match ideal(r.d, r.p, &f, brenn, true) { Some(d) => r.d = d, None => break }
                }
                Art::Linse { f587, glas } => {
                    let n587 = glas::brechzahl(glas, 587.6);
                    let n = glas::brechzahl(glas, r.nm);
                    if n <= 1.0 { break; }
                    // chromatische Aberration: f(l) = f * (n(587,6) - 1) / (n(l) - 1)
                    let fl_ = f587 * (n587 - 1.0) / (n - 1.0);
                    r.breite = 0.0; r.dth = 0.0;
                    match ideal(r.d, r.p, &f, fl_, false) { Some(d) => r.d = d, None => break }
                }
                Art::Filter { mitte, sigma } => {
                    let x = (r.nm - mitte) / sigma;
                    r.i *= 0.9 * (-0.5 * x * x).exp();
                    if r.i < SCHWELLE * r.i_ref { break; }
                }
                Art::Pol { achse } => {
                    match r.pol {
                        Pol::Lin(phi) => { let c = (phi - achse).cos(); r.i *= c * c; }
                        Pol::Mix(fp) => { r.i *= fp * achse.cos().powi(2) + (1.0 - fp) * achse.sin().powi(2); }
                    }
                    r.pol = Pol::Lin(achse);
                    if r.i < SCHWELLE * r.i_ref { break; }
                }
                Art::Gitter { n, b_nm, g_nm } => {
                    gitter(&r, &f, n, b_nm, g_nm, erg.segmente.len(), &mut stapel);
                    break;
                }
                Art::Schirm { idx } => {
                    let sc = &mut schirme[idx];
                    let u = dot(sub(q, sc.a), sc.t);
                    let cosw = dot(r.d, sc.nrm).abs();
                    let breite = r.s * r.spread / cosw.max(0.05);
                    if r.koh {
                        let sl = schluessel(&r);
                        let ph = phase(&r);
                        let ii = r.i;
                        verteile(sc.laenge, u, breite, &mut |k, an| sc.koh.push((k as u32, sl, ii * an, ph)));
                    } else {
                        let xyz = farbe::xyz(r.nm);
                        let ii = r.i;
                        verteile(sc.laenge, u, breite, &mut |k, an| { let b = &mut sc.xyz[k]; for c in 0..3 { b[c] += ii * an * xyz[c]; } });
                        sc.summe += r.i;
                    }
                    break;
                }
                Art::Glas { glas, n_out } => {
                    let n_g = glas::brechzahl(glas, r.nm);
                    if n_g <= 0.0 { break; }
                    let eintritt = dot(r.d, n_out) < 0.0;
                    let nh = if eintritt { n_out } else { [-n_out[0], -n_out[1]] };
                    let (n1, n2) = if eintritt { (1.0, n_g) } else { (n_g, 1.0) };
                    let ci = (-dot(r.d, nh)).clamp(0.0, 1.0);
                    let st2 = (n1 / n2) * (n1 / n2) * (1.0 - ci * ci);
                    let d_refl = spiegle(r.d, nh);
                    if st2 >= 1.0 {
                        // Totalreflexion
                        r.d = d_refl;
                    } else {
                        let ct = (1.0 - st2).sqrt();
                        let rs = (n1 * ci - n2 * ct) / (n1 * ci + n2 * ct);
                        let rp = (n2 * ci - n1 * ct) / (n2 * ci + n1 * ct);
                        let (ir, pr, it, pt) = fresnel_pol(r.pol, r.i, rs, rp);
                        if ir >= SCHWELLE * r.i_ref {
                            // Modell: Phasensprung pi bei Reflexion am optisch dichteren Medium (n1 < n2), sonst 0
                            let phs = if n1 < n2 { PI } else { 0.0 };
                            stapel.push(Strahl { d: d_refl, i: ir, pol: pr, ph: r.ph + phs, ..r });
                        }
                        let eta = n1 / n2;
                        let dt = [eta * r.d[0] + (eta * ci - ct) * nh[0], eta * r.d[1] + (eta * ci - ct) * nh[1]];
                        match norm(dt) { Some(d) => r.d = d, None => break }
                        r.i = it; r.pol = pt;
                        r.n = if eintritt { n_g } else { 1.0 };
                        r.breite = 0.0; r.dth = 0.0;
                        if r.i < SCHWELLE * r.i_ref { break; }
                    }
                }
                Art::Teiler { r: refl } => {
                    // Modell: teildurchlaessiger Spiegel ohne Versatz; Polarisation bleibt; der reflektierte Strahl bekommt einen
                    // Phasensprung pi, wenn er von der Seite der Normalen (-sin w, cos w) einfaellt (dielektrischer Teiler, vereinfacht), sonst 0
                    let ir = r.i * refl;
                    if ir >= SCHWELLE * r.i_ref && ir > 0.0 {
                        let mut u = r;
                        u.d = spiegle(r.d, f.nrm); u.i = ir;
                        if dot(r.d, f.nrm) < 0.0 { u.ph += PI; }
                        stapel.push(u);
                    }
                    r.i *= 1.0 - refl;
                    if r.i < SCHWELLE * r.i_ref { break; }
                }
                Art::Leucht { kante, em, q: ausb } => {
                    if r.nm >= kante { /* ungestoert durch */ } else {
                        // Absorption, Re-Emission mit laengerer Wellenlaenge: Photonenzahl * Ausbeute, Energie je Photon kleiner (Stokes)
                        let ie = r.i * ausb * (r.nm / em).min(1.0);
                        let en = if dot(r.d, f.nrm) > 0.0 { [-f.nrm[0], -f.nrm[1]] } else { f.nrm };
                        // Modell: Lambert-Faecher aus 9 Strahlen (-80 bis +80 Grad zur Normalen) auf der beleuchteten Seite
                        let winkel: Vec<f64> = (0..9).map(|k| (-80.0 + 20.0 * k as f64).to_radians()).collect();
                        let sw: f64 = winkel.iter().map(|w| w.cos()).sum();
                        for w in winkel {
                            let i = ie * w.cos() / sw;
                            if i <= 1e-12 { continue; }
                            let mut u = neu_strahl(q, drehe(en, w), em, i, Pol::Mix(0.5), r.quelle, r.idx, false);
                            u.skip = fl_k; u.tiefe = r.tiefe; u.keinstreu = r.keinstreu;
                            stapel.push(u);
                        }
                        break;
                    }
                }
                Art::Zelle { idx } => {
                    let z = &mut zellen[idx];
                    z.getroffen = true;
                    let e = foto::HC_EV_NM / r.nm;
                    let ph = r.i * r.nm / foto::NM_REF;
                    z.photonen += ph;
                    if e > z.w { z.strom += ph; z.ekin = z.ekin.max(e - z.w); }
                    break;
                }
                Art::Streu { gebiet, kante: _ } => {
                    let g = &streu[gebiet];
                    if !(r.keinstreu || dot(r.d, f.nrm) >= 0.0) {
                        // Einfachstreuung (**Modell**): Durchlass exp(-k L (550/l)^p), Streuung entlang des Weges an 4 Stellen mit je 2 Strahlen
                        // (**Darstellungstrick**: feste Richtungen, gestreutes Licht streut nicht erneut, n = 1)
                        let rel = sub(q, g.c);
                        let (u, v) = (dot(rel, g.t), dot(rel, g.nrm));
                        let (du, dv) = (dot(r.d, g.t), dot(r.d, g.nrm));
                        let mut l = f64::INFINITY;
                        let mut ausk = KEIN;
                        if du > 1e-12 { let t = (g.ha - u) / du; if t < l { l = t; ausk = 1; } } else if du < -1e-12 { let t = (-g.ha - u) / du; if t < l { l = t; ausk = 3; } }
                        if dv > 1e-12 { let t = (g.hb - v) / dv; if t < l { l = t; ausk = 2; } } else if dv < -1e-12 { let t = (-g.hb - v) / dv; if t < l { l = t; ausk = 0; } }
                        if l.is_finite() && l > 1e-9 && ausk != KEIN {
                            let kap = g.k * (550.0 / r.nm).powf(g.p);
                            let stueck = l / 4.0;
                            let tr = (-kap * stueck).exp();
                            let mut pos = q;
                            let mut i_j = r.i;
                            for j in 0..4 {
                                let nach = add(pos, r.d, stueck);
                                erg.segmente.push([pos[0], pos[1], nach[0], nach[1], r.nm, i_j, 1.0]);
                                let i_n = i_j * tr;
                                let ds = (i_j - i_n) / 2.0;
                                if ds > 1e-9 {
                                    let mitte = add(pos, r.d, stueck / 2.0);
                                    for s in 0..2 {
                                        let w = if s == 0 { g.ang[j][0] } else { -g.ang[j][1] };
                                        let mut u2 = neu_strahl(mitte, drehe(r.d, w), r.nm, ds, Pol::Mix(0.5), r.quelle, r.idx, false);
                                        u2.keinstreu = true; u2.tiefe = r.tiefe;
                                        stapel.push(u2);
                                    }
                                }
                                pos = nach; i_j = i_n;
                            }
                            r.p = add(q, r.d, l);
                            r.opl += l; r.s += l;
                            r.i = i_j;
                            r.skip = g.basis + ausk;
                            if r.i < 1e-9 { break; }
                        }
                    }
                }
                Art::Kalk { idx, lang, n_out } => {
                    if !lang { break; } // Modell: Stirnflaechen geschwaerzt
                    if let Some(kr) = r.kr {
                        // Austritt: beide Strahlen werden wieder parallel zur Einfallsrichtung (seitlich versetzt)
                        if dot(kr.s, n_out) <= 0.0 { break; }
                        let ci = dot(kr.s, n_out).abs().clamp(0.0, 1.0);
                        let ct = dot(kr.d_aus, n_out).abs().clamp(0.0, 1.0);
                        let (n1, n2) = (kr.n_w, 1.0);
                        let rs = (n1 * ci - n2 * ct) / (n1 * ci + n2 * ct);
                        let rp = (n2 * ci - n1 * ct) / (n2 * ci + n1 * ct);
                        let (_, _, it, pt) = fresnel_pol(if kr.e { Pol::Lin(0.0) } else { Pol::Lin(PI / 2.0) }, r.i, rs, rp);
                        r.i = it; r.pol = pt; r.d = kr.d_aus; r.n = 1.0; r.kr = None;
                        if r.i < SCHWELLE * r.i_ref { break; }
                    } else {
                        if dot(r.d, n_out) >= 0.0 { break; }
                        kalk_ein(&r, n_out, kalk[idx], fl_k, &mut stapel);
                        break;
                    }
                }
            }
            match norm(r.d) { Some(d) => r.d = d, None => break }
        }
    }

    // Kohaerente Beitraege auf Schirmen: je Abschnitt Summe der komplexen Amplituden gleicher Herkunft
    for sc in schirme.iter_mut() {
        let l: Vec<(u32, Schluessel, f64, f64)> = std::mem::take(&mut sc.koh);
        for (bin, sl, i, _) in koh_gruppen(l) {
            let x = farbe::xyz(f64::from_bits(sl.2));
            if (bin as usize) < BINS { for c in 0..3 { sc.xyz[bin as usize][c] += i * x[c]; } }
            sc.summe += i;
        }
    }
    for z in ziele.iter_mut() {
        let l: Vec<((), Schluessel, f64, f64)> = z.koh.iter().map(|b| ((), b.0, b.1, b.2)).collect();
        for (_, sl, i, anz) in koh_gruppen(l) {
            z.summe += i; z.summe_nm += i * f64::from_bits(sl.2);
            if anz >= 2 { z.kohaerent = true; }
        }
    }

    // Schirme: XYZ -> lineares sRGB, skaliert auf das Maximum aller Schirme
    let mut maxv = 0.0f64;
    let rgbs: Vec<Vec<[f64; 3]>> = schirme.iter().map(|s| s.xyz.iter().map(|c| {
        let c = farbe::srgb_linear(*c);
        let c = [c[0].max(0.0), c[1].max(0.0), c[2].max(0.0)];
        maxv = maxv.max(c[0]).max(c[1]).max(c[2]);
        c
    }).collect()).collect();
    let sk = if maxv > 1e-300 { 1.0 / maxv } else { 0.0 };
    for (s, rgb) in schirme.iter().zip(rgbs) {
        erg.schirme.push(SchirmErg { id: s.id, rgb: rgb.into_iter().map(|c| [c[0] * sk, c[1] * sk, c[2] * sk]).collect(), summe: s.summe });
    }
    for z in &ziele {
        erg.ziele.push(ZielErg { id: z.id, getroffen: z.getroffen, summe: z.summe, nm: if z.summe > 0.0 { z.summe_nm / z.summe } else { 0.0 }, kohaerent: z.kohaerent });
    }
    for z in &zellen {
        erg.zellen.push(ZelleErg { id: z.id, strom: z.strom, photonen: z.photonen, ekin_max_ev: z.ekin, grenz_nm: foto::HC_EV_NM / z.w, austritt_ev: z.w });
    }
    erg
}

/// Kanten eines konvexen Vielecks als Glas-Flaechen (Normale nach aussen)
fn polygon(fl: &mut Vec<Flaeche>, ecken: &[V], c: V, glas: i32) {
    let n = ecken.len();
    for k in 0..n {
        let (a, b) = (ecken[k], ecken[(k + 1) % n]);
        let e = sub(b, a);
        let mut nrm = match norm([e[1], -e[0]]) { Some(v) => v, None => continue };
        let mitte = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        if dot(sub(mitte, c), nrm) < 0.0 { nrm = [-nrm[0], -nrm[1]]; }
        let t = norm(e).unwrap_or([1.0, 0.0]);
        fl.push(Flaeche { a, b, mitte, t, nrm, art: Art::Glas { glas, n_out: nrm } });
    }
}

/// Ideale duenne Linse / idealer Hohlspiegel (**Modell**: Strahlen durch den Mittelpunkt laufen gerade
/// bzw. werden gespiegelt, parallele Strahlen treffen sich exakt in der Brennebene im Abstand f; keine
/// sphaerische Aberration, keine Randverluste, keine Fresnel-Verluste).
fn ideal(d: V, p: V, f: &Flaeche, brenn: f64, spiegel: bool) -> Option<V> {
    let dc = if spiegel { spiegle(d, f.nrm) } else { d };
    let s = dot(dc, f.nrm);
    if s.abs() < 1e-9 { return None; }
    let achse = if s > 0.0 { f.nrm } else { [-f.nrm[0], -f.nrm[1]] };
    let da = dot(dc, achse);
    let fp = add(f.mitte, dc, brenn / da);
    let v = if brenn > 0.0 { sub(fp, p) } else { sub(p, fp) };
    norm(v)
}

/// Spalt / Doppelspalt / Gitter. **Modell**: Fraunhofer-Beugung einer ebenen Welle; das einfallende Buendel
/// gilt als der Teil, der die Spalte passiert, die Intensitaet wird deshalb auf 1 normiert (keine Absorption an
/// der Maske, Summe der ausgehenden Strahlen = einfallende Intensitaet; Ordnungen jenseits 90 Grad fehlen).
/// Spalt/Doppelspalt: Faecher aus 241..601 Strahlen ueber den Bereich |u| < 10 l / (pi b) (dort ist die
/// Huellkurve unter 1 %), je Strahl der Mittelwert von I ueber seinen Winkelabschnitt. Gitter (N > 2):
/// diskrete Ordnungen sin t = sin t_ein + k l / g mit Huellkurve (b/g)^2 sinc^2(pi k b/g).
fn gitter(r: &Strahl, f: &Flaeche, n: f64, b_nm: f64, g_nm: f64, segs: usize, stapel: &mut Vec<Strahl>) {
    let s = dot(r.d, f.nrm);
    if s.abs() < 1e-9 { return; }
    let vz = if s > 0.0 { 1.0 } else { -1.0 };
    let sin_ein = dot(r.d, f.t).clamp(-1.0, 1.0);
    let lam = r.nm;
    let richtung = |sin_t: f64| -> V {
        let c = (1.0 - sin_t * sin_t).max(0.0).sqrt();
        [vz * c * f.nrm[0] + sin_t * f.t[0], vz * c * f.nrm[1] + sin_t * f.t[1]]
    };
    let mut kinder: Vec<(f64, f64, f64)> = Vec::new(); // (sin_t, Gewicht, Aufweitung rad)
    if n > 2.5 {
        let u_k = lam / g_nm;
        let kmin = ((-1.0 - sin_ein) / u_k).ceil().max(-2000.0) as i64;
        let kmax = ((1.0 - sin_ein) / u_k).floor().min(2000.0) as i64;
        let fo = (b_nm / g_nm).min(1.0);
        for k in kmin..=kmax {
            let sin_t = sin_ein + k as f64 * u_k;
            if sin_t.abs() >= 1.0 - 1e-9 { continue; }
            kinder.push((sin_t, sinc2(PI * k as f64 * fo), 0.0));
        }
    } else {
        let u_max = 10.0 * lam / (PI * b_nm);
        let lo = (sin_ein - u_max).max(-1.0);
        let hi = (sin_ein + u_max).min(1.0);
        if hi <= lo { return; }
        let (t_lo, t_hi) = (lo.asin(), hi.asin());
        let perioden = if n > 1.5 { (hi - lo) * g_nm / lam } else { 0.0 };
        let anz = ((12.0 * perioden).ceil() as usize).clamp(241, 601);
        // bei vielen schon vorhandenen Segmenten (z. B. weisse Lampe) groebere Faecher, damit die Kappung selten greift
        let anz = if segs > 8000 { anz.min(61) } else { anz };
        let dt = (t_hi - t_lo) / anz as f64;
        for j in 0..anz {
            let tm = t_lo + (j as f64 + 0.5) * dt;
            // Mittelwert ueber den Winkelabschnitt (4 Stuetzstellen)
            let mut w = 0.0;
            for q in 0..4 {
                let th = tm + ((q as f64 + 0.5) / 4.0 - 0.5) * dt;
                w += beugung_i(n, th.sin() - sin_ein, b_nm, g_nm, lam);
            }
            kinder.push((tm.sin(), w / 4.0, dt));
        }
    }
    let summe: f64 = kinder.iter().map(|k| k.1).sum();
    if !(summe > 0.0) { return; }
    let maxw = kinder.iter().map(|k| k.1).fold(0.0, f64::max);
    let behalten: Vec<&(f64, f64, f64)> = kinder.iter().filter(|k| k.1 >= 1e-4 * maxw).collect();
    let s2: f64 = behalten.iter().map(|k| k.1).sum();
    for k in behalten {
        let i = r.i * k.1 / s2;
        stapel.push(Strahl { d: richtung(k.0), i, i_ref: i, spread: k.2, s: 0.0, koh: false, breite: 0.0, dth: 0.0, ..*r });
    }
}

/// Intensitaet in den Schirmabschnitten verbuchen. **Darstellungstrick**: Der Strahl eines Faechers steht fuer
/// einen Winkelabschnitt; sein Fleck wird als gleichmaessig ueber die Breite s*dtheta/cos verteilt (gilt
/// geometrisch nur bei ebenen Elementen auf dem Weg). Schmale Strahlen werden linear auf zwei Abschnitte verteilt.
fn verteile(laenge: f64, u: f64, breite: f64, f: &mut dyn FnMut(usize, f64)) {
    let bw = laenge / BINS as f64;
    let pos = u / bw;
    let w = breite / bw;
    let mut add_bin = |k: i64, anteil: f64| { if k >= 0 && (k as usize) < BINS { f(k as usize, anteil); } };
    if !(w > 1.0) {
        let c = pos - 0.5;
        let k0 = c.floor();
        let fr = c - k0;
        add_bin(k0 as i64, 1.0 - fr);
        add_bin(k0 as i64 + 1, fr);
    } else {
        let (a, b) = (pos - w / 2.0, pos + w / 2.0);
        let k_lo = a.max(0.0).floor() as i64;
        let k_hi = (b.min(BINS as f64)).ceil() as i64;
        for k in k_lo..k_hi {
            let ov = b.min(k as f64 + 1.0) - a.max(k as f64);
            if ov > 0.0 { add_bin(k, ov / w); }
        }
    }
}

// ------------------------------------------------------------------ Eingabe und Ausgabe
/// Eingabepuffer (Float64, little endian): [tisch_b, tisch_h, anzahl, anzahl * 10 Werte]
pub fn aufbau_aus_bytes(b: &[u8]) -> Result<Aufbau, String> {
    let n = b.len() / 8;
    if n < 3 { return Err("Eingabe zu kurz".into()); }
    let f = |i: usize| -> f64 {
        let mut a = [0u8; 8];
        a.copy_from_slice(&b[i * 8..i * 8 + 8]);
        f64::from_le_bytes(a)
    };
    let (tb, th, anz) = (f(0), f(1), f(2));
    if !positiv(tb) || !positiv(th) { return Err("Tischgroesse ungueltig".into()); }
    if !anz.is_finite() || anz < 0.0 || anz > 10000.0 { return Err("Elementzahl ungueltig".into()); }
    let k = anz.round() as usize;
    if 3 + 10 * k > n { return Err("Eingabe kuerzer als die angegebene Elementzahl".into()); }
    let mut el = Vec::with_capacity(k);
    for j in 0..k {
        let o = 3 + 10 * j;
        let typ = f(o);
        el.push(Element {
            typ: if typ.is_finite() && typ.abs() < 1e6 { typ.round() as i32 } else { -1 },
            id: { let v = f(o + 1); if v.is_finite() && v.abs() < 1e15 { v.round() as i64 } else { -1 } },
            x: f(o + 2), y: f(o + 3), w: f(o + 4), a: f(o + 5), b: f(o + 6), c: f(o + 7), d: f(o + 8), e: f(o + 9),
        });
    }
    Ok(Aufbau { breite: tb, hoehe: th, elemente: el })
}

fn zahl(s: &mut String, x: f64, dez: usize) {
    use std::fmt::Write;
    if !x.is_finite() { s.push('0'); return; }
    let start = s.len();
    let _ = write!(s, "{:.*}", dez, x);
    if s[start..].contains('.') {
        while s.ends_with('0') { s.pop(); }
        if s.ends_with('.') { s.pop(); }
    }
    if &s[start..] == "-0" { s.truncate(start); s.push('0'); }
}

pub fn ergebnis_json(e: &Ergebnis, ms: f64) -> String {
    let mut s = String::with_capacity(e.segmente.len() * 48 + e.schirme.len() * BINS * 24 + 256);
    s.push_str("{\"segmente\":[");
    for (k, g) in e.segmente.iter().enumerate() {
        if k > 0 { s.push(','); }
        s.push('[');
        for c in 0..7 {
            if c > 0 { s.push(','); }
            zahl(&mut s, g[c], match c { 0..=3 => 3, 4 => 1, _ => 4 });
        }
        s.push(']');
    }
    s.push_str("],\"schirme\":[");
    for (k, sc) in e.schirme.iter().enumerate() {
        if k > 0 { s.push(','); }
        s.push_str(&format!("{{\"id\":{},\"rgb\":[", sc.id));
        for (j, c) in sc.rgb.iter().enumerate() {
            if j > 0 { s.push(','); }
            s.push('[');
            for q in 0..3 { if q > 0 { s.push(','); } zahl(&mut s, c[q], 4); }
            s.push(']');
        }
        s.push_str("],\"summe\":");
        zahl(&mut s, sc.summe, 4);
        s.push('}');
    }
    s.push_str("],\"ziele\":[");
    for (k, z) in e.ziele.iter().enumerate() {
        if k > 0 { s.push(','); }
        s.push_str(&format!("{{\"id\":{},\"getroffen\":{},\"summe\":", z.id, z.getroffen));
        zahl(&mut s, z.summe, 4);
        s.push_str(",\"nm\":");
        zahl(&mut s, z.nm, 1);
        s.push_str(&format!(",\"kohaerent\":{}}}", z.kohaerent));
    }
    s.push_str("],\"zellen\":[");
    for (k, z) in e.zellen.iter().enumerate() {
        if k > 0 { s.push(','); }
        s.push_str(&format!("{{\"id\":{},\"strom\":", z.id));
        zahl(&mut s, z.strom, 5);
        s.push_str(",\"photonen\":"); zahl(&mut s, z.photonen, 5);
        s.push_str(",\"ekin_max_ev\":"); zahl(&mut s, z.ekin_max_ev, 4);
        s.push_str(",\"grenz_nm\":"); zahl(&mut s, z.grenz_nm, 1);
        s.push_str(",\"austritt_ev\":"); zahl(&mut s, z.austritt_ev, 2);
        s.push('}');
    }
    s.push_str("],\"lampen\":[");
    for (k, l) in e.lampen.iter().enumerate() {
        if k > 0 { s.push(','); }
        s.push_str(&format!("{{\"id\":{},\"linien\":[", l.id));
        for (j, (nm, i)) in l.linien.iter().enumerate() {
            if j > 0 { s.push(','); }
            s.push('[');
            zahl(&mut s, *nm, 1);
            s.push(',');
            zahl(&mut s, *i, 4);
            s.push(']');
        }
        s.push_str("]}");
    }
    s.push_str(&format!("],\"gekappt\":{},\"rand\":", e.gekappt));
    zahl(&mut s, e.rand, 4);
    s.push_str(&format!(",\"verworfen\":{},\"ms\":", e.verworfen));
    zahl(&mut s, ms, 2);
    s.push('}');
    s
}

/// Alles in einem: Bytes lesen, rechnen, JSON liefern (bei Fehler `{"fehler":"..."}`)
pub fn rechne_bytes_json(b: &[u8]) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    let t0 = std::time::Instant::now();
    match aufbau_aus_bytes(b) {
        Ok(a) => {
            let e = rechne(&a);
            #[cfg(not(target_arch = "wasm32"))]
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            #[cfg(target_arch = "wasm32")]
            let ms = 0.0;
            ergebnis_json(&e, ms)
        }
        Err(m) => format!("{{\"fehler\":\"{}\"}}", m),
    }
}
