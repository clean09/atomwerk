//! Elektronenhuelle: Konfiguration (Madelung + Ausnahmen), Ionisierungsenergien,
//! wasserstoffartige Orbitale (Stichproben), Spektrallinien.
use crate::elemente::{ELEMENTE, IONISIERUNG_1};
use crate::typen::*;
use std::sync::OnceLock;

pub const RYDBERG_EV: f64 = 13.605_693_122_994; // Rydberg-Energie (unendliche Kernmasse)
pub const HC_EV_NM: f64 = 1239.841_984_332;     // h*c in eV*nm
pub const A0_PM: f64 = 52.917_721_090_3;        // Bohr-Radius in pm
const ME_ZU_MP: f64 = 1.0 / 1836.152_673_43;

/// Fuellreihenfolge nach Madelung: (n, l)
const MADELUNG: [(u8, u8); 19] = [
    (1, 0), (2, 0), (2, 1), (3, 0), (3, 1), (4, 0), (3, 2), (4, 1), (5, 0), (4, 2), (5, 1),
    (6, 0), (4, 3), (5, 2), (6, 1), (7, 0), (5, 3), (6, 2), (7, 1),
];
/// Ausnahmen vom Madelung-Schema (Neutralatom): Z -> [(n,l,Anzahl)]
const AUSNAHMEN: [(i32, &[(u8, u8, u8)]); 20] = [
    (24, &[(4, 0, 1), (3, 2, 5)]),
    (29, &[(4, 0, 1), (3, 2, 10)]),
    (41, &[(5, 0, 1), (4, 2, 4)]),
    (42, &[(5, 0, 1), (4, 2, 5)]),
    (44, &[(5, 0, 1), (4, 2, 7)]),
    (45, &[(5, 0, 1), (4, 2, 8)]),
    (46, &[(5, 0, 0), (4, 2, 10)]),
    (47, &[(5, 0, 1), (4, 2, 10)]),
    (57, &[(4, 3, 0), (5, 2, 1)]),
    (58, &[(4, 3, 1), (5, 2, 1)]),
    (64, &[(4, 3, 7), (5, 2, 1)]),
    (78, &[(6, 0, 1), (5, 2, 9)]),
    (79, &[(6, 0, 1), (5, 2, 10)]),
    (89, &[(5, 3, 0), (6, 2, 1)]),
    (90, &[(5, 3, 0), (6, 2, 2)]),
    (91, &[(5, 3, 2), (6, 2, 1)]),
    (92, &[(5, 3, 3), (6, 2, 1)]),
    (93, &[(5, 3, 4), (6, 2, 1)]),
    (96, &[(5, 3, 7), (6, 2, 1)]),
    (103, &[(6, 2, 0), (7, 1, 1)]),
];

/// Besetzung als Liste (n,l,Anzahl), nur besetzte, nach (n,l) sortiert
pub fn konfiguration(z: i32) -> Vec<(u8, u8, u8)> {
    let mut bes: Vec<(u8, u8, u8)> = MADELUNG.iter().map(|&(n, l)| (n, l, 0)).collect();
    let mut rest = z;
    for b in bes.iter_mut() {
        let kap = 2 * (2 * b.1 as i32 + 1);
        let k = rest.min(kap);
        b.2 = k as u8;
        rest -= k;
        if rest == 0 { break; }
    }
    if let Some((_, aus)) = AUSNAHMEN.iter().find(|(zz, _)| *zz == z) {
        for &(n, l, c) in aus.iter() {
            if let Some(b) = bes.iter_mut().find(|b| b.0 == n && b.1 == l) { b.2 = c; }
        }
    }
    bes.retain(|b| b.2 > 0);
    bes.sort_by_key(|b| (b.0, b.1));
    bes
}
/// Konfiguration eines Ions mit `ne` Elektronen (Madelung-Fuellung; Ausnahmen nur beim Neutralatom)
pub fn konfiguration_ion(z: i32, ne: i32) -> Vec<(u8, u8, u8)> {
    if ne == z { return konfiguration(z); }
    let mut bes: Vec<(u8, u8, u8)> = MADELUNG.iter().map(|&(n, l)| (n, l, 0)).collect();
    let mut rest = ne;
    for b in bes.iter_mut() {
        let k = rest.min(2 * (2 * b.1 as i32 + 1));
        b.2 = k as u8;
        rest -= k;
        if rest <= 0 { break; }
    }
    bes.retain(|b| b.2 > 0);
    bes.sort_by_key(|b| (b.0, b.1));
    bes
}
fn lname(l: u8) -> char { ['s', 'p', 'd', 'f', 'g'][l as usize] }
fn orb_text(b: &(u8, u8, u8), hochgestellt: bool) -> String {
    if hochgestellt { format!("{}{}{}", b.0, lname(b.1), hoch(b.2 as i64)) } else { format!("{}{}{}", b.0, lname(b.1), b.2) }
}
pub fn konfiguration_voll(z: i32, hochgestellt: bool) -> String {
    konfiguration(z).iter().map(|b| orb_text(b, hochgestellt)).collect::<Vec<_>>().join(" ")
}
/// Kurzform mit Edelgaskern, z. B. "[Ar] 3d5 4s1"
pub fn konfiguration_kurz(z: i32, hochgestellt: bool) -> String {
    let k = konfiguration(z);
    for &(zc, name) in [(86, "Rn"), (54, "Xe"), (36, "Kr"), (18, "Ar"), (10, "Ne"), (2, "He")].iter() {
        if zc >= z { continue; }
        let kern = konfiguration(zc);
        let ok = kern.iter().all(|c| k.iter().any(|b| b.0 == c.0 && b.1 == c.1 && b.2 == c.2));
        if ok {
            let rest: Vec<String> = k.iter().filter(|b| !kern.iter().any(|c| c.0 == b.0 && c.1 == b.1)).map(|b| orb_text(b, hochgestellt)).collect();
            return format!("[{}] {}", name, rest.join(" ")).trim().to_string();
        }
    }
    konfiguration_voll(z, hochgestellt)
}

fn slater_n(n: u8) -> f64 { [1.0, 2.0, 3.0, 3.7, 4.0, 4.2, 4.3][(n as usize - 1).min(6)] }

/// Bindungsenergie (eV) des am schwaechsten gebundenen Elektrons nach Slater-Regeln (Modell)
fn slater_aeusserste(z: i32, bes: &[(u8, u8, u8)]) -> f64 {
    // Gruppen: (n, Typ) mit Typ 0 = s,p ; 2 = d ; 3 = f
    let mut gr: Vec<(u8, u8, f64)> = Vec::new();
    for b in bes {
        let t = if b.1 <= 1 { 0 } else { b.1 };
        if let Some(g) = gr.iter_mut().find(|g| g.0 == b.0 && g.1 == t) { g.2 += b.2 as f64; } else { gr.push((b.0, t, b.2 as f64)); }
    }
    let mut min_e = f64::INFINITY;
    for g in &gr {
        let mut sigma = (g.2 - 1.0) * if g.0 == 1 { 0.30 } else { 0.35 };
        for h in &gr {
            if h.0 == g.0 && h.1 == g.1 { continue; }
            if g.1 == 0 {
                if h.0 + 1 == g.0 { sigma += 0.85 * h.2; } else if h.0 + 1 < g.0 { sigma += h.2; }
            } else if h.0 < g.0 || (h.0 == g.0 && h.1 < g.1) {
                sigma += h.2;
            }
        }
        let zeff = (z as f64 - sigma).max(1.0);
        let nn = slater_n(g.0);
        let e = RYDBERG_EV * zeff * zeff / (nn * nn);
        if e < min_e { min_e = e; }
    }
    min_e
}

static ION_TAB: OnceLock<Vec<Vec<f64>>> = OnceLock::new();
/// ion_tab[z][j] = Energie (eV), um aus dem Ion mit j Elektronen das letzte zu entfernen (j = 1..z)
fn ion_tab() -> &'static Vec<Vec<f64>> {
    ION_TAB.get_or_init(|| {
        let mut t = Vec::new();
        for z in 0..=118 {
            let mut zeile = vec![0.0; (z + 1).max(1) as usize];
            for j in 1..=z {
                let bes = konfiguration_ion(z, j);
                zeile[j as usize] = if j == 1 { RYDBERG_EV * (z * z) as f64 } else { slater_aeusserste(z, &bes) };
                if j == z && z <= 36 { zeile[j as usize] = IONISIERUNG_1[z as usize]; }
                if j == z && z == 80 { zeile[j as usize] = 10.4375; } // Hg I: NIST ASD (fuer die Stossionisation in der Gasentladung)
            }
            t.push(zeile);
        }
        t
    })
}
static BIND_TAB: OnceLock<Vec<Vec<f64>>> = OnceLock::new();
fn bind_tab() -> &'static Vec<Vec<f64>> {
    BIND_TAB.get_or_init(|| ion_tab().iter().map(|zeile| {
        let mut s = 0.0;
        zeile.iter().map(|x| { s += x; s }).collect()
    }).collect())
}
/// Energie in eV, um dem Ion mit `ne` Elektronen (Kernladung z) das aeusserste Elektron zu entziehen
pub fn ionisierungsenergie_ion(z: i32, ne: i32) -> (f64, Herkunft) {
    if z < 1 || ne < 1 || ne > z { return (0.0, Herkunft::Gesetz); }
    // Ueberschwere Zwischenkerne (Z > 118): Werte des schwersten Elements der Tabelle (Modell, wie huellenbindung)
    let t = ion_tab(); let zi = (z as usize).min(t.len() - 1);
    let w = t[zi][(ne as usize).min(t[zi].len() - 1)];
    let h = if ne == 1 { Herkunft::Gesetz } else if ne == z && (z <= 36 || z == 80) { Herkunft::Gemessen } else { Herkunft::Modell("Slater-Abschirmung") };
    (w, h)
}
/// Erste Ionisierungsenergie des Neutralatoms in eV
pub fn ionisierungsenergie(z: i32) -> (f64, Herkunft) { ionisierungsenergie_ion(z, z) }
/// Gesamtbindungsenergie der ne Elektronen in MeV (Summe der Ionisierungsenergien, Modell)
pub fn huellenbindung(z: i32, ne: i32) -> f64 {
    if z < 1 || ne < 1 { return 0.0; }
    // Ueberschwere Zwischenkerne (Z > 118) gibt es in der Tabelle nicht: Werte des schwersten Elements nehmen (Modell)
    let t = bind_tab();
    let zi = (z as usize).min(t.len() - 1);
    t[zi][(ne.min(z) as usize).min(t[zi].len() - 1)] * 1e-6
}

// ---------------- wasserstoffartige Orbitale ----------------
fn laguerre(k: i32, alpha: f64, x: f64) -> f64 {
    if k == 0 { return 1.0; }
    let (mut l0, mut l1) = (1.0, 1.0 + alpha - x);
    for i in 1..k {
        let l2 = ((2 * i + 1) as f64 + alpha - x) * l1 - (i as f64 + alpha) * l0;
        l0 = l1;
        l1 = l2 / (i + 1) as f64;
    }
    l1
}
fn plm(l: i32, m: i32, x: f64) -> f64 {
    let mut pmm = 1.0;
    if m > 0 {
        let s = ((1.0 - x) * (1.0 + x)).max(0.0).sqrt();
        let mut f = 1.0;
        for _ in 0..m { pmm *= -f * s; f += 2.0; }
    }
    if l == m { return pmm; }
    let mut pm1 = x * (2 * m + 1) as f64 * pmm;
    if l == m + 1 { return pm1; }
    let mut pll = 0.0;
    for ll in (m + 2)..=l {
        pll = (x * (2 * ll - 1) as f64 * pm1 - (ll + m - 1) as f64 * pmm) / (ll - m) as f64;
        pmm = pm1;
        pm1 = pll;
    }
    pll
}
/// Radiale Dichte r^2 R^2 (ohne Normierung), r in Einheiten a0/Z
fn radial_dichte(n: i32, l: i32, r: f64) -> f64 {
    let rho = 2.0 * r / n as f64;
    let v = (-rho / 2.0).exp() * rho.powi(l) * laguerre(n - l - 1, (2 * l + 1) as f64, rho);
    r * r * v * v
}

/// Stichprobe von |psi_nlm|^2 (reelle Orbitale: m>0 ~ cos(m phi), m<0 ~ sin(|m| phi)).
/// Rueckgabe: flache Liste x,y,z in pm. Kernladung z (wasserstoffartig).
pub fn orbital_punkte(z: i32, n: i32, l: i32, m: i32, anzahl: usize, rng: &mut Zufall) -> Vec<f32> {
    let (n, l, m) = (n.clamp(1, 5), l.clamp(0, n.clamp(1, 5) - 1), m);
    let m = m.clamp(-l, l);
    let rmax = (2.0 * (n * n) as f64 + 8.0 * n as f64) * 1.0;
    let mut maxr = 0.0f64;
    for i in 1..=800 { maxr = maxr.max(radial_dichte(n, l, rmax * i as f64 / 800.0)); }
    maxr *= 1.1;
    let am = m.abs();
    let mut maxp = 0.0f64;
    for i in 0..=400 { let u = -1.0 + 2.0 * i as f64 / 400.0; maxp = maxp.max(plm(l, am, u).powi(2)); }
    maxp *= 1.05;
    let skala = A0_PM / z.max(1) as f64;
    let mut aus = Vec::with_capacity(anzahl * 3);
    while aus.len() < anzahl * 3 {
        let r = rmax * rng.gleich();
        if rng.gleich() * maxr > radial_dichte(n, l, r) { continue; }
        let u = -1.0 + 2.0 * rng.gleich();
        if rng.gleich() * maxp > plm(l, am, u).powi(2) { continue; }
        let phi = rng.winkel();
        if am > 0 {
            let w = if m > 0 { (am as f64 * phi).cos() } else { (am as f64 * phi).sin() };
            if rng.gleich() > w * w { continue; }
        }
        let s = (1.0 - u * u).max(0.0).sqrt();
        aus.push((r * skala * s * phi.cos()) as f32);
        aus.push((r * skala * s * phi.sin()) as f32);
        aus.push((r * skala * u) as f32);
    }
    aus
}

// ---------------- Spektrallinien ----------------
/// Brechzahl der Luft minus 1 (Edlen 1966), lambda in nm (Vakuum)
pub fn luft_wellenlaenge(lambda_vak_nm: f64) -> f64 {
    let s2 = (1000.0 / lambda_vak_nm).powi(2);
    let n1 = (8342.13 + 2406030.0 / (130.0 - s2) + 15997.0 / (38.9 - s2)) * 1e-8;
    lambda_vak_nm / (1.0 + n1)
}
/// Energie (eV) des wasserstoffartigen Niveaus n (negativ = gebunden), mit reduzierter Masse
pub fn niveau_h_artig(z: i32, kernmasse_mev: f64, n: i32) -> f64 {
    let mu = 1.0 / (1.0 + M_E / kernmasse_mev);
    -RYDBERG_EV * mu * (z * z) as f64 / (n * n) as f64
}
/// Linie n_hoch -> n_tief (wasserstoffartig): (Energie eV, Wellenlaenge Vakuum nm)
pub fn linie_h_artig(z: i32, kernmasse_mev: f64, n_hoch: i32, n_tief: i32) -> (f64, f64) {
    let e = niveau_h_artig(z, kernmasse_mev, n_hoch) - niveau_h_artig(z, kernmasse_mev, n_tief);
    (e.abs(), HC_EV_NM / e.abs())
}

pub fn huelle_json(z: i32, n: i32, ne: i32) -> String {
    let konf = konfiguration_ion(z, ne);
    let orb: Vec<String> = konf.iter().map(|b| format!("{{\"n\":{},\"l\":{},\"anzahl\":{}}}", b.0, b.1, b.2)).collect();
    let ie: Vec<String> = (1..=z.min(ne.max(1))).rev().take(8).map(|j| {
        let (w, h) = ionisierungsenergie_ion(z, j);
        format!("{{\"ladung_vorher\":{},\"energie_ev\":{},\"herkunft\":{}}}", z - j, jnum(w), h.json())
    }).collect();
    let (i1, h1) = ionisierungsenergie(z);
    let text = if ne == z { konfiguration_kurz(z, true) } else {
        konf.iter().map(|b| orb_text(b, true)).collect::<Vec<_>>().join(" ")
    };
    let kernm = crate::nuklide::masse_k(z, n);
    // Linien des aeussersten Elektrons
    let mut linien = Vec::new();
    let (herk, lin): (Herkunft, Vec<(i32, i32, f64)>) = if ne == 1 && z >= 1 {
        let mut v = Vec::new();
        for nh in 2..=6 { for nt in 1..nh { let (e, _) = linie_h_artig(z, kernm, nh, nt); v.push((nh, nt, e)); } }
        (Herkunft::Gesetz, v)
    } else if ne >= 2 {
        let nv = konf.last().map(|b| b.0 as i32).unwrap_or(1);
        let ev = ionisierungsenergie_ion(z, ne).0;
        let mut v = Vec::new();
        let n_eff = (RYDBERG_EV * ((z - ne + 1).max(1) as f64).powi(2) / ev).sqrt().max(1.0);
        for nh in (nv + 1)..=(nv + 4) {
            let e = RYDBERG_EV * ((z - ne + 1).max(1) as f64).powi(2) * (1.0 / (n_eff * n_eff) - 1.0 / (nh as f64 * nh as f64));
            if e.abs() > 1e-6 { v.push((nh, nv, e.abs())); }
        }
        (Herkunft::Modell("Slater-Abschirmung, Quantendefekt vernachlaessigt"), v)
    } else { (Herkunft::Gesetz, vec![]) };
    for (nh, nt, e) in lin {
        let lam = HC_EV_NM / e;
        linien.push(format!("{{\"von\":{},\"nach\":{},\"energie_ev\":{},\"lambda_vakuum_nm\":{},\"lambda_luft_nm\":{}}}", nh, nt, jnum(e), jnum(lam), jnum(luft_wellenlaenge(lam))));
    }
    format!("{{\"z\":{},\"elektronen\":{},\"konfiguration\":{},\"orbitale\":{},\"ionisierung\":{},\"erste_ionisierung_ev\":{},\"erste_ionisierung_herkunft\":{},\"linien\":{},\"linien_herkunft\":{},\"element\":{}}}",
        z, ne, jstr(&text), jarr(&orb), jarr(&ie), jnum(i1), h1.json(), jarr(&linien), herk.json(), jstr(ELEMENTE.get(z as usize).map(|e| e.1).unwrap_or("?")))
}
pub fn orbitale_json(z: i32, n: i32, l: i32, m: i32, anzahl: usize, seed: u64) -> String {
    let mut r = Zufall::neu(seed);
    let p = orbital_punkte(z, n, l, m, anzahl, &mut r);
    let t: Vec<String> = p.iter().map(|x| format!("{:.2}", x)).collect();
    format!("{{\"z\":{},\"n\":{},\"l\":{},\"m\":{},\"einheit\":\"pm\",\"herkunft\":{},\"punkte\":[{}]}}",
        z, n, l, m, Herkunft::Gesetz.json(), t.join(","))
}
