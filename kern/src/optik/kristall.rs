//! Kalkspat (Calcit, einachsig negativ): Brechzahlen n_o (ordentlich) und n_e (ausserordentlich, Hauptwert).
//! Quelle: G. Ghosh, Opt. Commun. 163, 95-102 (1999), Raumtemperatur, Gueltigkeit 204..2172 nm,
//! Form n^2 = 1 + C1 + C2 l^2/(l^2 - C3) + C4 l^2/(l^2 - C5), l in Mikrometer (Koeffizienten aus der Datenbank refractiveindex.info).
//! Pruefwerte: n_o(589) = 1,6584, n_e(589) = 1,4861. **Darstellungsgrenze**: ausserhalb 204..2172 nm wird festgehalten.

const O: [f64; 5] = [0.73358749, 0.96464345, 1.94325203e-2, 1.82831454, 120.0];
const E: [f64; 5] = [0.35859695, 0.82427830, 1.06689543e-2, 0.14429128, 120.0];

fn formel(c: &[f64; 5], nm: f64) -> f64 {
    let l = nm.clamp(204.0, 2172.0) * 1e-3;
    let l2 = l * l;
    (1.0 + c[0] + c[1] * l2 / (l2 - c[2]) + c[3] * l2 / (l2 - c[4])).sqrt()
}

/// (n_o, n_e) bei Wellenlaenge nm
pub fn calcit(nm: f64) -> (f64, f64) { (formel(&O, nm), formel(&E, nm)) }
