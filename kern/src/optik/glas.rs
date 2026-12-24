//! Brechzahlen der Glaeser ueber Sellmeier-Gleichungen: n^2 = 1 + Summe B_i * l^2 / (l^2 - C_i), l in Mikrometer.
//! Herkunft der Koeffizienten (Messwerte, Anpassungen an Messreihen):
//!  0 BK7        Schott-Datenblatt N-BK7 (n_d = 1,5168)
//!  1 F2         Schott-Datenblatt F2 (n_d = 1,6200)
//!  2 SF11       Schott-Datenblatt N-SF11 (n_d = 1,7847)
//!  3 Wasser     Daimon & Masumura 2007, Appl. Opt. 46, 3811 (20 Grad C), n(589 nm) = 1,3330
//!  4 Diamant    Peter 1923: n^2 - 1 = 0,3306 l^2/(l^2 - 0,1750^2) + 4,3356 l^2/(l^2 - 0,1060^2), n(589) = 2,417
//!  5 Quarzglas  Malitson 1965, J. Opt. Soc. Am. 55, 1205 (Schmelzquarz, 20 Grad C), n(589) = 1,4585
//! **Modell**: Die Formeln gelten nur im sichtbaren und nahen Infrarot; ausserhalb 250..2500 nm wird die
//! Wellenlaenge festgehalten (Darstellungsgrenze), damit die Pole der Formel nie getroffen werden.

pub const ANZAHL_GLAESER: i32 = 6;
pub const NAMEN: [&str; 6] = ["BK7", "F2", "SF11", "Wasser", "Diamant", "Quarzglas"];

struct Sell { b: [f64; 4], c: [f64; 4] }

const TAB: [Sell; 6] = [
    Sell { b: [1.03961212, 0.231792344, 1.01046945, 0.0], c: [0.00600069867, 0.0200179144, 103.560653, 1.0] },
    Sell { b: [1.34533359, 0.209073176, 0.937357162, 0.0], c: [0.00997743871, 0.0470450767, 111.886764, 1.0] },
    Sell { b: [1.73759695, 0.313747346, 1.89878101, 0.0], c: [0.013188707, 0.0623068142, 155.23629, 1.0] },
    Sell { b: [5.684027565e-1, 1.726177391e-1, 2.086189578e-2, 1.130748688e-1], c: [5.101829712e-3, 1.821153936e-2, 2.620722293e-2, 1.069792721e1] },
    Sell { b: [0.3306, 4.3356, 0.0, 0.0], c: [0.1750 * 0.1750, 0.1060 * 0.1060, 1.0, 1.0] },
    Sell { b: [0.6961663, 0.4079426, 0.8974794, 0.0], c: [0.0684043 * 0.0684043, 0.1162414 * 0.1162414, 9.896161 * 9.896161, 1.0] },
];

/// Brechzahl des Glases `glas` (0..5) bei Wellenlaenge `nm`; 0.0 bei unbekanntem Glas.
pub fn brechzahl(glas: i32, nm: f64) -> f64 {
    if glas < 0 || glas >= ANZAHL_GLAESER || !nm.is_finite() { return 0.0; }
    let s = &TAB[glas as usize];
    let l = nm.clamp(250.0, 2500.0) * 1e-3;
    let l2 = l * l;
    let mut n2 = 1.0;
    for i in 0..4 { n2 += s.b[i] * l2 / (l2 - s.c[i]); }
    if n2 > 0.0 { n2.sqrt() } else { 0.0 }
}
