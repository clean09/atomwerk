//! Zufalls-Belastungstest: wild setzen, schiessen, Regler verstellen. Der Kern darf dabei nie abstuerzen.
use kern::api::Atomwerk;
use kern::koerper::Art;
use kern::teilchen;

struct Lcg(u64);
impl Lcg { fn f(&mut self) -> f64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 33) as f64) / ((1u64 << 31) as f64) } }

fn lauf(seed: u64, ops: usize) {
    let mut r = Lcg(seed);
    let mut a = Atomwerk::neu(1);
    a.kammer(400.0, 400.0);
    let keys: Vec<Art> = teilchen::katalog().iter().filter(|t| t.klasse != teilchen::Klasse::Quark && t.key != "g").map(|t| Art::aus_key(&t.key)).collect();
    let kerne = [(1, 0), (0, 1), (1, 1), (1, 2), (2, 1), (2, 2), (6, 6), (8, 8), (26, 30), (92, 143), (92, 146), (94, 145), (3, 4), (4, 4), (4, 3), (118, 176), (0, 4), (10, 2)];
    let mut wahl = |r: &mut Lcg| -> Art { if r.f() < 0.6 { let (z, n) = kerne[(r.f() * kerne.len() as f64) as usize % kerne.len()]; Art::Kern { z, n } } else { keys[(r.f() * keys.len() as f64) as usize % keys.len()] } };
    for i in 0..ops {
        let x = r.f();
        // Licht: Na-, Hg-, H-Atome (auch angeregt) sowie Photonen und Elektronen im eV-Bereich
        if r.f() < 0.10 {
            let (z, n, ne) = [(11, 12, 11), (80, 122, 80), (1, 0, 1), (2, 2, 1), (1, 1, 1), (10, 10, 10), (2, 2, 2), (18, 22, 18)][(r.f() * 8.0) as usize % 8];
            let id = a.hinzu(Art::Kern { z, n }, r.f() * 400.0, r.f() * 400.0, 0.0, 0.0, 0.0, ne);
            if r.f() < 0.6 { a.atomstufe(id, (r.f() * 15.0) as i32); }
            let e = 10f64.powf(-6.5 + r.f() * 2.5);
            let teil = if r.f() < 0.6 { Art::aus_key("gamma") } else { Art::aus_key("e-") };
            a.schiesse(teil, r.f() * 400.0, r.f() * 400.0, r.f() * 6.28, e, 0);
        }
        if x < 0.35 { let art = wahl(&mut r); let ne = if r.f() < 0.3 { (r.f() * 5.0) as i32 } else { 0 }; a.hinzu(art, r.f() * 400.0, r.f() * 400.0, 0.0, 0.0, 0.0, ne); }
        else if x < 0.6 { let art = wahl(&mut r); let e = 10f64.powf(-4.0 + r.f() * 7.0); a.schiesse(art, r.f() * 400.0, r.f() * 400.0, r.f() * 6.28, e, 0); }
        else if x < 0.68 { let t = if r.f() < 0.3 { 0.0 } else { 10f64.powf(-10.0 + r.f() * 13.3) }; a.temperatur(t); }
        else if x < 0.72 { a.magnetfeld((r.f() - 0.5) * 20.0); }
        else if x < 0.76 { a.welt.verstaerkung = 10f64.powf(r.f() * 6.0); }
        else if x < 0.80 { a.zeitfaktoren(2.0, 10f64.powf(-20.0 + r.f() * 40.0)); }
        else if x < 0.83 { a.welt.wand_fest = r.f() < 0.5; }
        else if x < 0.84 { a.leeren(); }
        else if x < 0.88 { a.feld((r.f() - 0.5) * 400.0); }
        else { a.schritt(10); let _ = a.ereignisse_json(); let _ = a.detektor_json(); a.exportiere(); let _ = a.bilanz_json(); }
        if a.welt.koerper.len() > 400 { a.leeren(); }
        let _ = i;
    }
}

#[test]
fn stress_zufall() {
    for seed in 1..=2u64 { println!("seed {}", seed); lauf(seed, 250); }
}




