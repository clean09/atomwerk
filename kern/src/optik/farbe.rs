//! Wellenlaenge -> Farbe. CIE-1931-Farbabgleichsfunktionen in der Mehrfach-Gauss-Naeherung von
//! Wyman, Sloan & Shirley 2013 (J. Comp. Graph. Techniques 2(2)), dann XYZ -> lineares sRGB (IEC 61966-2-1, D65).
//! **Darstellungstrick**: Die Naeherung weicht von den Tabellenwerten um wenige Prozent ab; Farben ausserhalb des
//! sRGB-Farbraums (gesaettigte Spektralfarben) werden am Ende auf 0 abgeschnitten; die Helligkeit ist
//! die photometrische (blau und tiefrot wirken dunkler, wie fuer das Auge).

fn g(x: f64, mu: f64, s1: f64, s2: f64) -> f64 {
    let s = if x < mu { s1 } else { s2 };
    let t = (x - mu) / s;
    (-0.5 * t * t).exp()
}

/// Farbabgleichswerte (x, y, z) bei Wellenlaenge nm
pub fn xyz(nm: f64) -> [f64; 3] {
    let x = 1.056 * g(nm, 599.8, 37.9, 31.0) + 0.362 * g(nm, 442.0, 16.0, 26.7) - 0.065 * g(nm, 501.1, 20.4, 26.2);
    let y = 0.821 * g(nm, 568.8, 46.9, 40.5) + 0.286 * g(nm, 530.9, 16.3, 31.1);
    let z = 1.217 * g(nm, 437.0, 11.8, 36.0) + 0.681 * g(nm, 459.0, 26.0, 13.8);
    [x, y, z]
}

/// lineares sRGB aus XYZ (unbegrenzt, kann negativ sein)
pub fn srgb_linear(c: [f64; 3]) -> [f64; 3] {
    [
        3.2404542 * c[0] - 1.5371385 * c[1] - 0.4985314 * c[2],
        -0.9692660 * c[0] + 1.8760108 * c[1] + 0.0415560 * c[2],
        0.0556434 * c[0] - 0.2040259 * c[1] + 1.0572252 * c[2],
    ]
}
