//! Spektren der Lampen. Rueckgabe: Liste (Wellenlaenge nm, Gewicht), Summe der Gewichte = 1.
//! Kontinuierlich (Planck): 400..700 nm in 10-nm-Schritten (31 Werte), Gewicht ~ spektrale Strahlungsleistung
//! B(l,T) ~ l^-5 / (exp(c2/(l T)) - 1), c2 = hc/k = 1,438777e7 nm K (CODATA 2018). Temperatur 5800 K (Sonne,
//! Photosphaere) bzw. 2800 K (Gluehlampe). **Modell**: schwarzer Koerper, keine Absorptionslinien, nur der sichtbare Teil.
//! Linienlampen: Luftwellenlaengen aus der NIST Atomic Spectra Database (Lines); die Gewichte sind
//! relative Intensitaeten aus dem NIST Handbook (Ne, He, Hg) bzw. uebliche Verhaeltnisse (H, Na) und bleiben eine **Naeherung**: Die wirkliche Helligkeit haengt von Druck, Strom und Temperatur ab.

const C2: f64 = 1.438777e7;

fn planck(t: f64) -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = (0..31).map(|k| {
        let l = 400.0 + 10.0 * k as f64;
        (l, l.powi(-5) / ((C2 / (l * t)).exp() - 1.0))
    }).collect();
    let s: f64 = v.iter().map(|p| p.1).sum();
    for p in v.iter_mut() { p.1 /= s; }
    v
}

fn linien(l: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let s: f64 = l.iter().map(|p| p.1).sum();
    l.iter().map(|p| (p.0, p.1 / s)).collect()
}

/// 0 weiss (5800 K), 1 H, 2 Na, 3 Hg, 4 Ne, 5 He, 6 Gluehlampe (2800 K); None = unbekannt
pub fn spektrum(art: i32) -> Option<Vec<(f64, f64)>> {
    Some(match art {
        0 => planck(5800.0),
        6 => planck(2800.0),
        // Balmer-Linien H-alpha, -beta, -gamma, -delta
        1 => linien(&[(656.2852, 1.0), (486.1333, 0.35), (434.0472, 0.16), (410.1734, 0.09)]),
        // Natrium D2, D1 (statistisches Verhaeltnis 2:1)
        2 => linien(&[(588.9950, 1.0), (589.5924, 0.5)]),
        // Quecksilber: NIST-Intensitaeten 1800, 4000, 1100, 240, 280
        3 => linien(&[(404.6563, 1800.0), (435.8328, 4000.0), (546.0735, 1100.0), (576.9598, 240.0), (579.0663, 280.0)]),
        // Neon: sichtbare Ne-I-Linien mit Intensitaeten aus NIST Handbook of Basic Atomic Spectroscopic Data,
        // "Strong Lines of Neon" (Saloman & Sansonetti 2004), Luftwellenlaengen
        4 => linien(&[(534.1094, 100.0), (540.0562, 200.0), (585.2488, 200.0), (588.1895, 100.0), (594.4834, 50.0), (597.5534, 60.0),
            (602.9997, 100.0), (607.4338, 100.0), (614.3063, 100.0), (616.3594, 100.0), (621.7281, 100.0), (626.6495, 100.0),
            (633.4428, 100.0), (638.2992, 100.0), (640.2248, 200.0), (650.6528, 150.0), (659.8953, 100.0), (667.8276, 50.0),
            (692.9467, 1000.0), (703.2413, 800.0)]),
        // Helium: sichtbare He-I-Linien, Intensitaeten aus NIST Handbook "Strong Lines of Helium";
        // Feinstruktur-Komponenten (587,56 und 706,52 nm) zusammengefasst
        5 => linien(&[(447.1479, 200.0), (471.3146, 30.0), (492.1931, 20.0), (501.5678, 100.0), (587.5615, 870.0), (667.8152, 200.0), (706.5190, 180.0)]),
        _ => return None,
    })
}
