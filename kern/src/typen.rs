//! Grundtypen: Konstanten, Herkunft, Zufall, JSON-Schreiber, Vektoren.

// ---- Konstanten (Einheiten: MeV, fm, s; c = 1) ----
pub const U_MEV: f64 = 931.494_102_42; // atomare Masseneinheit
pub const M_E: f64 = 0.510_998_95;
pub const M_P: f64 = 938.272_088_16;
pub const M_N: f64 = 939.565_420_52;
pub const HBARC: f64 = 197.326_980_4; // MeV fm
pub const ALPHA: f64 = 1.0 / 137.035_999_084;
pub const E2: f64 = ALPHA * HBARC; // e^2 in MeV fm (Gauss)
pub const HBAR_S: f64 = 6.582_119_569e-22; // MeV s
pub const FMC_S: f64 = 3.335_640_951_981_52e-24; // Sekunden pro fm/c
pub const R_E: f64 = 2.817_940_326_2; // klassischer Elektronenradius in fm
pub const SIGMA_SAITE: f64 = 900.0; // MeV/fm  (0,9 GeV/fm)

/// Woher stammt eine Zahl oder Regel?
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Herkunft {
    /// Messwert (IAEA, PDG, NIST)
    Gemessen,
    /// exaktes Naturgesetz (Erhaltungssatz, Kinematik, Rydberg ...)
    Gesetz,
    /// Naeherung, mit Namen
    Modell(&'static str),
}
impl Herkunft {
    pub fn text(&self) -> String {
        match self {
            Herkunft::Gemessen => "Gemessen".into(),
            Herkunft::Gesetz => "Gesetz".into(),
            Herkunft::Modell(n) => format!("Modell: {}", n),
        }
    }
    pub fn json(&self) -> String {
        match self {
            Herkunft::Gemessen => "{\"art\":\"Gemessen\"}".into(),
            Herkunft::Gesetz => "{\"art\":\"Gesetz\"}".into(),
            Herkunft::Modell(n) => format!("{{\"art\":\"Modell\",\"name\":{}}}", jstr(n)),
        }
    }
    /// schwaechere der beiden Herkuenfte (Modell schlaegt Gemessen)
    pub fn mit(self, o: Herkunft) -> Herkunft {
        match (self, o) {
            (Herkunft::Modell(n), _) => Herkunft::Modell(n),
            (_, Herkunft::Modell(n)) => Herkunft::Modell(n),
            (Herkunft::Gemessen, _) | (_, Herkunft::Gemessen) => Herkunft::Gemessen,
            _ => Herkunft::Gesetz,
        }
    }
}

// ---- Zufall: splitmix64 (klein, deterministisch) ----
#[derive(Clone, Debug)]
pub struct Zufall {
    s: u64,
}
impl Zufall {
    pub fn neu(start: u64) -> Self {
        let mut z = Zufall { s: start ^ 0x9E37_79B9_7F4A_7C15 };
        z.u64();
        z
    }
    pub fn u64(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// gleichverteilt in [0,1)
    pub fn gleich(&mut self) -> f64 {
        (self.u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// gleichverteilt in (0,1]
    pub fn gleich_pos(&mut self) -> f64 {
        1.0 - self.gleich()
    }
    pub fn normal(&mut self) -> f64 {
        let (a, b) = (self.gleich_pos(), self.gleich());
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
    /// exponentialverteilt mit Mittelwert m
    pub fn expo(&mut self, m: f64) -> f64 {
        -m * self.gleich_pos().ln()
    }
    pub fn winkel(&mut self) -> f64 {
        self.gleich() * 2.0 * std::f64::consts::PI
    }
    /// Index nach Gewichten
    pub fn wahl(&mut self, w: &[f64]) -> usize {
        let s: f64 = w.iter().sum();
        if !(s > 0.0) {
            return 0;
        }
        let mut r = self.gleich() * s;
        for (i, x) in w.iter().enumerate() {
            if r < *x {
                return i;
            }
            r -= *x;
        }
        w.len() - 1
    }
    pub fn zustand(&self) -> u64 {
        self.s
    }
}

// ---- Vierervektor in 2D-Kammer: (E, px, py) ----
#[derive(Clone, Copy, Debug, Default)]
pub struct V3 {
    pub e: f64,
    pub x: f64,
    pub y: f64,
}
impl V3 {
    pub fn m2(&self) -> f64 {
        self.e * self.e - self.x * self.x - self.y * self.y
    }
    pub fn masse(&self) -> f64 {
        self.m2().max(0.0).sqrt()
    }
    pub fn plus(&self, o: &V3) -> V3 {
        V3 { e: self.e + o.e, x: self.x + o.x, y: self.y + o.y }
    }
    /// Lorentz-Boost mit Geschwindigkeit (bx,by) (in c)
    pub fn boost(&self, bx: f64, by: f64) -> V3 {
        let b2 = bx * bx + by * by;
        if b2 < 1e-300 {
            return *self;
        }
        let g = 1.0 / (1.0 - b2).sqrt();
        let bp = bx * self.x + by * self.y;
        let g2 = (g - 1.0) / b2;
        V3 {
            e: g * (self.e + bp),
            x: self.x + g2 * bp * bx + g * bx * self.e,
            y: self.y + g2 * bp * by + g * by * self.e,
        }
    }
}

// ---- JSON ----
pub fn jstr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
pub fn jnum(x: f64) -> String {
    if x.is_finite() {
        if x == x.trunc() && x.abs() < 1e15 {
            format!("{}", x as i64)
        } else {
            format!("{:e}", x).replace("e0", "")
        }
    } else if x == f64::INFINITY {
        "1e308".into()
    } else {
        "null".into()
    }
}
/// Liste aus fertigen JSON-Teilen
pub fn jarr(teile: &[String]) -> String {
    format!("[{}]", teile.join(","))
}
/// deutsche Zahl mit Komma
pub fn dez(x: f64, n: usize) -> String {
    format!("{:.*}", n, x).replace('.', ",")
}
pub fn hoch(n: i64) -> String {
    let t = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    n.to_string().chars().map(|c| if c == '-' { '⁻' } else { t[c.to_digit(10).unwrap() as usize] }).collect()
}
