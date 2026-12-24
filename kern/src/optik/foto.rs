//! Fotozelle: Austrittsarbeiten (eV) der Kathodenmaterialien nach CRC Handbook of Chemistry and Physics,
//! "Electron Work Function of the Elements" (polykristalline Werte): 0 Caesium 2,14, 1 Kalium 2,29, 2 Natrium 2,36,
//! 3 Zink 4,33, 4 Kupfer 4,65, 5 Platin 5,65. (Hinweis: Lehrbuecher nennen fuer Natrium oft 2,28 bis 2,36 eV, je nach Messung und Oberflaeche.)
//! hc = 1239,841984 eV nm (CODATA 2018: h c = 1,239841984e-6 eV m).

pub const NAMEN: [&str; 6] = ["Caesium", "Kalium", "Natrium", "Zink", "Kupfer", "Platin"];
pub const AUSTRITT_EV: [f64; 6] = [2.14, 2.29, 2.36, 4.33, 4.65, 5.65];
pub const HC_EV_NM: f64 = 1239.841984;
/// Bezugswellenlaenge der Stromnormierung (Strom 1 = Laser 400 nm, I = 1, Caesium)
pub const NM_REF: f64 = 400.0;
