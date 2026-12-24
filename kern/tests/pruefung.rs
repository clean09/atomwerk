//! Prueffaelle des Atomwerk-Kerns (siehe Pruefkriterium): Erhaltungssaetze, Q-Werte, Halbwertszeiten,
//! Zerfallskette, Szenenlaeufe, Elektronenkonfigurationen, Determinismus.
use kern::atom;
use kern::erhaltung;
use kern::kinematik;
use kern::koerper::*;
use kern::nuklide;
use kern::quark::QuarkSim;
use kern::reaktion;
use kern::spaltung;
use kern::szenen;
use kern::teilchen;
use kern::typen::*;
use kern::welt::Welt;
use std::collections::BTreeMap;
use kern::zerfall;

fn kern(z: i32, n: i32) -> Art { Art::Kern { z, n } }
fn rel(a: f64, b: f64) -> f64 { ((a - b) / b).abs() }

// ---------------------------------------------------------------- 1
#[test]
fn t1_erhaltung_aller_zerfallskanaele() {
    let mut rng = Zufall::neu(7);
    let (mut kanaele, mut zahlen_fehler, mut energie_fehler, mut q_negativ, mut q_neg_gemessen, mut luecke) = (0, 0, 0, 0, 0, 0);
    for r in nuklide::alle() {
        let (z, n) = (r.z as i32, r.n as i32);
        let ne = z;
        for k in zerfall::kanaele(z, n, ne) {
            kanaele += 1;
            let eltern = Produkt::kern_e(z, n, ne);
            let mut prod = k.produkte.clone();
            if k.art == zerfall::ZArt::Spaltung || k.anr.is_some() { /* Anregung bei erster Pruefung auf Minimum */ }
            if prod.iter().any(|p| p.anregung < 0.0) { prod[0].anregung = 0.0; }
            let ein = [eltern.posten(V3 { e: eltern.masse(), x: 0.0, y: 0.0 })];
            let aus0: Vec<Posten> = prod.iter().map(|p| p.posten(V3::default())).collect();
            if erhaltung::pruefe_zahlen(&ein, &aus0).is_err() { zahlen_fehler += 1; println!("Zahlenfehler {} {} {:?}", z, n, k.art); }
            if k.q < 0.0 { q_negativ += 1; if !k.luecke { q_neg_gemessen += 1; } }
            if k.luecke { luecke += 1; }
            // Energie und Impuls: Zerfall im Ruhesystem mit der vollen Koerpermasse
            let msum: f64 = prod.iter().map(|p| p.masse()).sum();
            let w = eltern.masse();
            if w >= msum {
                let m: Vec<f64> = prod.iter().map(|p| p.masse()).collect();
                let v = kinematik::zerlege(&m, V3 { e: w, x: 0.0, y: 0.0 }, &mut rng).expect("zerlege");
                let aus: Vec<Posten> = prod.iter().zip(v.iter()).map(|(p, v)| p.posten(*v)).collect();
                if erhaltung::pruefe(&ein, &aus, 0.0).is_err() { energie_fehler += 1; }
            }
        }
    }
    println!("Zerfallskanaele geprueft: {}; Zahlenfehler {}; Energie/Impuls-Fehler {}; Q<0: {} (davon alle Massen gemessen: {}); Kanaele mit modellierter Masse: {}", kanaele, zahlen_fehler, energie_fehler, q_negativ, q_neg_gemessen, luecke);
    assert!(kanaele > 3000);
    assert_eq!(zahlen_fehler, 0, "Ladung/Baryonen-/Leptonenzahl verletzt");
    assert_eq!(energie_fehler, 0);
    // Ausnahmen aus Datenluecken (Messwerte mit grossen Unsicherheiten) duerfen nur wenige sein
    assert!((q_neg_gemessen as f64) < 0.03 * kanaele as f64, "zu viele Q<0 bei gemessenen Massen: {}", q_neg_gemessen);
}

#[test]
fn t1_erhaltung_aller_teilchenzerfaelle() {
    let mut rng = Zufall::neu(8);
    let (mut kanaele, mut ausnahmen) = (0, 0);
    for t in teilchen::katalog() {
        // Hadronen: Farbneutralitaet (Dreiklang oder Quark-Antiquark)
        if t.klasse == teilchen::Klasse::Hadron { assert!(teilchen::farbneutral(&t.quarks), "{} nicht farbneutral", t.key); }
        let eltern = Produkt::neu(Art::aus_id(t.id));
        for zf in &t.zerfaelle {
            kanaele += 1;
            let prod: Vec<Produkt> = zf.produkte.iter().map(|&p| Produkt::neu(Art::aus_id(p))).collect();
            let ein = [eltern.posten(V3 { e: eltern.masse(), x: 0.0, y: 0.0 })];
            let aus0: Vec<Posten> = prod.iter().map(|p| p.posten(V3::default())).collect();
            assert!(erhaltung::pruefe_zahlen(&ein, &aus0).is_ok(), "{} -> {:?} verletzt Erhaltung", t.key, zf.produkte);
            let m: Vec<f64> = prod.iter().map(|p| p.masse()).collect();
            let msum: f64 = m.iter().sum();
            if eltern.masse() < msum { ausnahmen += 1; println!("Q<0: {} -> {:?}", t.key, zf.produkte.iter().map(|p| teilchen::get(*p).key.clone()).collect::<Vec<_>>()); continue; }
            let v = kinematik::zerlege(&m, V3 { e: eltern.masse(), x: 0.0, y: 0.0 }, &mut rng).unwrap();
            let aus: Vec<Posten> = prod.iter().zip(v.iter()).map(|(p, v)| p.posten(*v)).collect();
            assert!(erhaltung::pruefe(&ein, &aus, 0.0).is_ok());
        }
    }
    println!("Teilchen-Zerfallskanaele: {}, Q<0: {}", kanaele, ausnahmen);
    assert!(kanaele > 100);
    assert_eq!(ausnahmen, 0);
}

// ---------------------------------------------------------------- 2
fn finde_kanal(a: Art, b: Art, ecm: f64, produkte: &[&str]) -> Option<f64> {
    reaktion::vorschau(a, b, ecm).into_iter().find(|k| produkte.iter().all(|p| k.produkte.iter().any(|x| x == p)) && k.produkte.len() == produkte.len()).map(|k| k.q)
}
fn nah(wert: f64, soll: f64, name: &str) { assert!(rel(wert, soll) < 0.005, "{}: {} statt {} (>0,5 %)", name, wert, soll); println!("Q {} = {:.4} (Literatur {})", name, wert, soll); }

#[test]
fn t2_q_werte() {
    let (d, t, he3) = (kern(1, 1), kern(1, 2), kern(2, 1));
    nah(finde_kanal(d, t, 0.5, &["⁴He", "n"]).expect("d+t -> a+n"), 17.589, "d+t->a+n");
    nah(finde_kanal(d, d, 0.5, &["³He", "n"]).expect("d+d -> 3He+n"), 3.269, "d+d->3He+n");
    nah(finde_kanal(d, d, 0.5, &["³H", "p"]).expect("d+d -> t+p"), 4.033, "d+d->t+p");
    nah(finde_kanal(kern(1, 0), kern(1, 0), 0.5, &["²H", "e⁺", "νₑ"]).expect("p+p"), 0.420, "p+p->d e+ nu");
    nah(reaktion::q_atom(&[(2, 1), (2, 1)], &[(2, 2), (1, 0), (1, 0)], 0.0), 12.860, "3He+3He->a+2p");
    nah(reaktion::q_atom(&[(2, 2), (2, 2), (2, 2)], &[(6, 6)], 0.0), 7.275, "3a->12C");
    let _ = he3;
    let u238 = zerfall::kanaele(92, 146, 92);
    nah(u238.iter().find(|k| k.art == zerfall::ZArt::Alpha).unwrap().q, 4.270, "alpha-Zerfall 238U");
    nah(zerfall::kanaele(0, 1, 0)[0].q, 0.782, "n -> p e nu");
    nah(zerfall::kanaele(6, 8, 6)[0].q, 0.156, "14C beta-");
}

#[test]
fn t2_spaltung_u235() {
    let mut rng = Zufall::neu(11);
    let sn = nuklide::trennung_n(92, 144);
    let (mut summe, mut min, mut max) = (0.0, f64::INFINITY, 0.0f64);
    for _ in 0..1000 {
        let (p1, p2, _tke) = spaltung::produkte(92, 144, sn, 0, &mut rng).expect("Fragmente");
        let (a, b) = match (p1.art, p2.art) { (Art::Kern { z: z1, n: n1 }, Art::Kern { z: z2, n: n2 }) => ((z1, n1), (z2, n2)), _ => panic!() };
        assert_eq!(a.0 + b.0, 92, "Z nicht erhalten");
        assert_eq!(a.0 + a.1 + b.0 + b.1, 236, "A nicht erhalten");
        let q = reaktion::q_atom(&[(92, 143), (0, 1)], &[a, b], 0.0);
        summe += q; min = min.min(q); max = max.max(q);
    }
    let mittel = summe / 1000.0;
    println!("Spaltung 235U+n: Q im Mittel {:.1} MeV (min {:.1}, max {:.1})", mittel, min, max);
    assert!(mittel > 170.0 && mittel < 215.0, "mittlere Spaltenergie {}", mittel);
}

#[test]
fn t2_spaltung_in_der_kammer() {
    // Neutron trifft 235U: Teilchenzahlen in der Kammer bleiben exakt, es entstehen Spaltneutronen
    let mut spaltungen = 0;
    for seed in 0..30u64 {
        let mut w = Welt::neu(seed);
        w.kraefte = false;
        w.zerfall_s_pro_schritt = 1e-13;
        w.dt = 1.0;
        w.fuege_hinzu(kern(92, 143), 100.0, 100.0, 0.0, 0.0, 0.0, 0);
        w.schiesse(kern(0, 1), 60.0, 100.0, 0.0, 1.0, 0);
        w.referenz_neu();
        for _ in 0..1500 { w.schritt(); spaltungen += w.ereignisse.iter().filter(|e| e.art == "Spaltung").count(); }
        assert!(w.zahlen_erhalten());
    }
    println!("Spaltungen in 30 Laeufen: {}", spaltungen);
    assert!(spaltungen > 0);
}

// ---------------------------------------------------------------- 3
fn halbwertszeit_test(z: i32, n: i32, ne: i32) {
    let hl = nuklide::hl_tabelle(z, n).unwrap();
    let mut w = Welt::neu(5);
    w.kraefte = false;
    w.breite = 1e5;
    w.hoehe = 1e5;
    let mut r = Zufall::neu(99);
    for _ in 0..10000 { w.fuege_hinzu(kern(z, n), r.gleich() * 1e5, r.gleich() * 1e5, 0.0, 0.0, 0.0, ne); }
    w.referenz_neu();
    w.zerfall_s_pro_schritt = hl;
    w.dt = 0.001;
    w.schritt();
    let uebrig = w.koerper.iter().filter(|k| k.art == kern(z, n)).count();
    println!("{} Kerne {}: uebrig nach einer Halbwertszeit ({:.4e} s): {} von 10000", nuklide::kurzname(z, n), z, hl, uebrig);
    assert!((uebrig as f64 - 5000.0).abs() < 250.0, "Zerfallsstatistik: {} uebrig", uebrig);
    assert!(w.zahlen_erhalten());
}
#[test]
fn t3_halbwertszeit_14c() { halbwertszeit_test(6, 8, 0); }
#[test]
fn t3_halbwertszeit_neutron() { halbwertszeit_test(0, 1, 0); }

// ---------------------------------------------------------------- 4
#[test]
fn t4_uran_kette_endet_bei_blei() {
    for seed in 1..=3u64 {
        let mut w = Welt::neu(seed);
        w.zerfall_s_pro_schritt = 3e14;
        w.dt = 2.0;
        w.fuege_hinzu(kern(92, 146), 200.0, 200.0, 0.0, 0.0, 0.0, 92);
        w.referenz_neu();
        let (mut alpha, mut beta) = (0, 0);
        for _ in 0..20000 {
            w.schritt();
            for e in &w.ereignisse {
                if e.prozess == "kernzerfall" {
                    if e.aus.iter().any(|a| a.1 == "⁴He") { alpha += 1; }
                    if e.aus.iter().any(|a| a.1 == "e⁻") { beta += 1; }
                }
            }
        }
        let blei = w.koerper.iter().any(|k| k.art == kern(82, 124));
        println!("Kette 238U (Startwert {}): alpha {}, beta- {}, endet bei 206Pb: {}", seed, alpha, beta, blei);
        assert!(blei, "Kette endet nicht bei 206Pb");
        assert_eq!(alpha, 8);
        assert_eq!(beta, 6);
        assert!(w.zahlen_erhalten());
    }
}

// ---------------------------------------------------------------- 5
#[test]
fn t5_szenen_zehntausend_schritte() {
    for s in szenen::liste() {
        if s.typ == "quark" {
            let mut q = QuarkSim::neu(teilchen::id("p"), 3);
            for _ in 0..400 { q.gluon(); assert!(q.farbneutral(), "Farbneutralitaet verletzt"); }
            for _ in 0..60 { q.ziehe(0, 0.05); if !q.fertig.is_empty() { break; } }
            assert!(!q.fertig.is_empty(), "Saite ist nicht gerissen");
            let j = q.json();
            assert!(j.contains("\"ladung_gesamt\":1") && j.contains("\"baryonenzahl_gesamt\":1"), "{}", j);
            println!("Szene {}: Meson {} entstanden", s.id, q.fertig[0].name);
            continue;
        }
        let mut w = Welt::neu(42);
        szenen::lade(&mut w, s.id).unwrap();
        let mut ereignisse = 0u64;
        for _ in 0..10000 { w.schritt(); ereignisse += w.ereignisse.len() as u64; }
        let de = w.energie_abweichung();
        println!("Szene {:<22} Koerper {:>4}, Ereignisse {:>6}, entwichen {:>4}, Energieabweichung {:+.3e} MeV, verworfene Kanaele {}", s.id, w.koerper.len(), ereignisse, w.entw_anzahl, de, w.verworfen);
        assert!(w.zahlen_erhalten(), "Ladung/Baryonen/Leptonen in {} verletzt", s.id);
        // Ereignisse selbst sind exakt (siehe dt_fusion: ~1e-6 MeV). Der Rest ist Bahnfehler der Integration bei engen
        // Coulomb-Begegnungen (schwankt um null, kein Trend); Grenze 0,1 MeV auf 10.000 Schritte, in PHYSIK.md genannt.
        assert!(de.abs() < 0.1, "Energieabweichung in {}: {}", s.id, de);
    }
}

// ---------------------------------------------------------------- 6
#[test]
fn t6_elektronenkonfigurationen() {
    let soll: [&str; 36] = [
        "1s1", "1s2", "[He] 2s1", "[He] 2s2", "[He] 2s2 2p1", "[He] 2s2 2p2", "[He] 2s2 2p3", "[He] 2s2 2p4", "[He] 2s2 2p5", "[He] 2s2 2p6",
        "[Ne] 3s1", "[Ne] 3s2", "[Ne] 3s2 3p1", "[Ne] 3s2 3p2", "[Ne] 3s2 3p3", "[Ne] 3s2 3p4", "[Ne] 3s2 3p5", "[Ne] 3s2 3p6",
        "[Ar] 4s1", "[Ar] 4s2", "[Ar] 3d1 4s2", "[Ar] 3d2 4s2", "[Ar] 3d3 4s2", "[Ar] 3d5 4s1", "[Ar] 3d5 4s2", "[Ar] 3d6 4s2", "[Ar] 3d7 4s2", "[Ar] 3d8 4s2",
        "[Ar] 3d10 4s1", "[Ar] 3d10 4s2", "[Ar] 3d10 4s2 4p1", "[Ar] 3d10 4s2 4p2", "[Ar] 3d10 4s2 4p3", "[Ar] 3d10 4s2 4p4", "[Ar] 3d10 4s2 4p5", "[Ar] 3d10 4s2 4p6",
    ];
    for z in 1..=36 { assert_eq!(atom::konfiguration_kurz(z, false), soll[(z - 1) as usize], "Z = {}", z); }
    assert_eq!(atom::konfiguration_kurz(24, false), "[Ar] 3d5 4s1"); // Cr
    assert_eq!(atom::konfiguration_kurz(29, false), "[Ar] 3d10 4s1"); // Cu
    assert_eq!(atom::konfiguration_kurz(47, false), "[Kr] 4d10 5s1"); // Ag
    assert_eq!(atom::konfiguration_kurz(79, false), "[Xe] 4f14 5d10 6s1"); // Au
    assert_eq!(atom::konfiguration_kurz(92, false), "[Rn] 5f3 6d1 7s2"); // U
    for z in 1..=118 { let s: i32 = atom::konfiguration(z).iter().map(|b| b.2 as i32).sum(); assert_eq!(s, z, "Elektronenzahl Z={}", z); }
}

#[test]
fn t6_spektrallinien() {
    let (_, lyman) = atom::linie_h_artig(1, M_P, 2, 1);
    let (_, halpha) = atom::linie_h_artig(1, M_P, 3, 2);
    let halpha_luft = atom::luft_wellenlaenge(halpha);
    println!("Lyman-alpha {:.3} nm (Vakuum), H-alpha {:.3} nm (Vakuum) / {:.3} nm (Luft)", lyman, halpha, halpha_luft);
    assert!((lyman - 121.57).abs() < 0.02);
    assert!((halpha_luft - 656.3).abs() < 0.05);
    assert!((atom::ionisierungsenergie(1).0 - 13.598).abs() < 0.01);
}

#[test]
fn t6_orbitale_und_huelle() {
    let mut r = Zufall::neu(3);
    let p = atom::orbital_punkte(1, 1, 0, 0, 2000, &mut r);
    let mittel: f64 = p.chunks(3).map(|c| ((c[0] * c[0] + c[1] * c[1] + c[2] * c[2]) as f64).sqrt()).sum::<f64>() / 2000.0;
    // <r> des 1s-Orbitals = 1,5 a0 = 79,4 pm
    assert!((mittel - 79.4).abs() < 4.0, "mittlerer Radius {}", mittel);
    let j = atom::huelle_json(26, 30, 26);
    assert!(j.contains("3d6 4s2") || j.contains("3d⁶"));
}

// ---------------------------------------------------------------- 7
fn lauf(seed: u64, szene: &str, schritte: usize) -> (String, String, Vec<String>) {
    let mut w = Welt::neu(seed);
    szenen::lade(&mut w, szene).unwrap();
    let mut ev = Vec::new();
    for _ in 0..schritte { w.schritt(); for e in &w.ereignisse { ev.push(e.gleichung.clone()); } }
    let zustand: String = w.koerper.iter().map(|k| format!("{}:{:.9e},{:.9e},{:.9e};", k.id, k.x, k.y, k.px)).collect();
    (w.bilanz_json(), zustand, ev)
}
#[test]
fn t7_gleicher_startwert_gleicher_verlauf() {
    for szene in ["dt_fusion", "pp_kette", "u238_kette", "rutherford", "neutron_beta"] {
        let a = lauf(77, szene, 2500);
        let b = lauf(77, szene, 2500);
        assert_eq!(a, b, "Szene {} nicht reproduzierbar", szene);
    }
    let a = lauf(1, "pp_kette", 2500);
    let c = lauf(2, "pp_kette", 2500);
    assert_ne!(a.1, c.1, "anderer Startwert muss anderen Verlauf geben");
}

// ---------------------------------------------------------------- Zusaetze
#[test]
fn zusatz_bindungskurve_und_fuehrung() {
    let k = szenen::bindungskurve();
    assert!(k.len() > 250);
    let max = k.iter().max_by(|a, b| a.3.partial_cmp(&b.3).unwrap()).unwrap();
    println!("Maximum der Bindungskurve: A={} Z={} B/A={:.3}", max.0, max.1, max.3);
    assert!(max.0 >= 56 && max.0 <= 64);
    for id in ["pp_kette", "cno", "triple_alpha"] {
        let f = szenen::fuehrung(id).expect(id);
        assert!(f.contains("erklaerung") && f.contains("q_mev"));
    }
    let pp = szenen::fuehrung("pp_kette").unwrap();
    assert!(pp.contains("0,42 MeV"), "{}", pp);
}

#[test]
fn zusatz_w_boson_sichtbar() {
    let mut w = Welt::neu(9);
    w.w_sichtbar = true;
    w.zerfall_s_pro_schritt = 3000.0;
    w.fuege_hinzu(kern(0, 1), 100.0, 100.0, 0.0, 0.0, 0.0, 0);
    w.referenz_neu();
    let mut texte = Vec::new();
    for _ in 0..5 { w.schritt(); for e in &w.ereignisse { texte.push(format!("{} | {:?}", e.gleichung, e.austausch)); } }
    println!("{:?}", texte);
    assert!(texte.iter().any(|t| t.contains("W⁻")));
    assert!(w.zahlen_erhalten());
}

#[test]
fn zusatz_kettenreaktion_kennzahl() {
    let mut w = Welt::neu(42);
    szenen::lade(&mut w, "kettenreaktion_u235").unwrap();
    for _ in 0..3000 { w.schritt(); }
    let j = w.kettenreaktion_json();
    println!("{}", j);
    assert!(j.contains("k_gesamt"));
}

// ---------------------------------------------------------------- Licht und Atomniveaus
use kern::niveaus;

fn photon() -> Art { Art::aus_key("gamma") }
fn el() -> Art { Art::aus_key("e-") }

#[test]
fn licht_a_linienwellenlaengen() {
    let km = nuklide::masse_k(1, 0);
    let (_, lyman) = atom::linie_h_artig(1, km, 2, 1);
    let (_, halpha) = atom::linie_h_artig(1, km, 3, 2);
    let halpha_luft = atom::luft_wellenlaenge(halpha);
    let na = atom::HC_EV_NM / niveaus::anregung_ev(11, 12, 11, 1);
    let na_luft = atom::luft_wellenlaenge(na);
    let hg = atom::HC_EV_NM / niveaus::anregung_ev(80, 122, 80, 1);
    let hg_luft = atom::luft_wellenlaenge(hg);
    let hg2 = atom::HC_EV_NM / niveaus::anregung_ev(80, 122, 80, 2);
    println!("Lyman-alpha {:.4} nm (Vakuum), H-alpha {:.4} nm (Luft), Na {:.3} nm (Luft), Hg {:.3} nm (Luft) / {:.3} nm (Vakuum), Hg 6 1P1 {:.3} nm (Vakuum)", lyman, halpha_luft, na_luft, hg_luft, hg, hg2);
    assert!((lyman - 121.57).abs() < 0.01);
    assert!((halpha_luft - 656.28).abs() < 0.01);
    assert!((na_luft - 589.3).abs() < 0.5);
    assert!((hg_luft - 253.65).abs() < 0.05);
    assert!((hg2 - 184.95).abs() < 0.05);
}

/// Alle Ereignisse mit diesem Prozess aus einer Weltrunde sammeln
fn zaehle(w: &Welt, prozess: &str) -> usize { w.ereignisse.iter().filter(|e| e.prozess == prozess).count() }

#[test]
fn licht_b_absorption_und_emission() {
    let mut w = Welt::neu(5);
    w.breite = 100.0; w.hoehe = 100.0; w.dt = 0.5; w.zerfall_s_pro_schritt = 1e-9;
    let h = w.fuege_hinzu(kern(1, 0), 50.0, 50.0, 0.0, 0.0, 0.0, 1);
    w.schiesse(photon(), 5.0, 50.5, 0.0, 10.2e-6, 0);
    w.referenz_neu();
    let (mut abs_n, mut em_n, mut emissions_ev) = (0, 0, 0.0);
    let mut max_de = 0.0f64;
    let mut stufe_nach_abs = -1;
    for _ in 0..1500 {
        w.schritt();
        abs_n += zaehle(&w, "absorption");
        em_n += zaehle(&w, "emission");
        if zaehle(&w, "absorption") > 0 { stufe_nach_abs = w.koerper.iter().find(|k| k.id == h).map(|k| k.atom_n).unwrap_or(-1); }
        for e in w.ereignisse.iter().filter(|e| e.prozess == "emission") { emissions_ev = e.q * 1e6; }
        max_de = max_de.max(w.energie_abweichung().abs());
        assert!(w.zahlen_erhalten());
    }
    println!("Absorption {}, Emission {}, Stufe nach Absorption {}, Emissionsenergie {:.4} eV, max. Energieabweichung {:.2e} MeV, Detektor {:?}", abs_n, em_n, stufe_nach_abs, emissions_ev, max_de, w.detektor.iter().map(|d| d.json()).collect::<Vec<_>>());
    assert_eq!(abs_n, 1);
    assert_eq!(stufe_nach_abs, 2);
    assert_eq!(em_n, 1);
    let atom = w.koerper.iter().find(|k| k.art == kern(1, 0)).expect("Atom fehlt");
    assert_eq!(atom.atom_n, 0, "Atom nicht im Grundzustand");
    assert!(max_de < 1e-6, "Energieabweichung {}", max_de);
    assert_eq!(w.detektor.len(), 1);
    let ev = w.detektor[0].e_mev * 1e6;
    assert!((ev - 10.2).abs() < 0.03, "Detektor-Energie {} eV", ev);
}

#[test]
fn licht_c_lebensdauer_n2() {
    let mut w = Welt::neu(11);
    w.kraefte = false;
    w.breite = 1e5; w.hoehe = 1e5; w.dt = 0.5;
    let n = 1500;
    let mut r = Zufall::neu(3);
    for _ in 0..n {
        let id = w.fuege_hinzu(kern(1, 0), r.gleich() * 1e5, r.gleich() * 1e5, 0.0, 0.0, 0.0, 1);
        assert!(w.setze_atomstufe(id, 2));
    }
    w.referenz_neu();
    let dz = 5e-11;
    w.zerfall_s_pro_schritt = dz;
    let (mut summe, mut anzahl) = (0.0, 0);
    for _ in 0..700 {
        w.schritt();
        for e in w.ereignisse.iter().filter(|e| e.prozess == "emission") { summe += e.zeit_zerfall + 0.5 * dz; anzahl += 1; }
    }
    let tau = summe / anzahl as f64;
    println!("Lebensdauer n=2: {:.4e} s aus {} Zerfaellen (Soll {:.4e} s)", tau, anzahl, 1.0 / 4.6986e8);
    assert!(anzahl as f64 > 0.95 * n as f64);
    assert!((tau * 4.6986e8 - 1.0).abs() < 0.10);
    assert!(w.zahlen_erhalten());
    assert!(w.energie_abweichung().abs() < 1e-6);
}

#[test]
fn licht_d_franck_hertz() {
    let (mut angeregt, mut durch) = (0, 0);
    let hg = kern(80, 122);
    for seed in 1..=24u64 {
        let mut w = Welt::neu(seed);
        w.kraefte = false; w.dt = 20.0; w.breite = 400.0; w.hoehe = 400.0;
        let _a = w.fuege_hinzu(hg, 190.0, 200.0, 0.0, 0.0, 0.0, 80);
        let _e = w.schiesse(el(), 150.0, 200.5, 0.0, 6.0e-6, 0);
        w.referenz_neu();
        let mut ereignis = false;
        for _ in 0..400 {
            w.schritt();
            if w.ereignisse.iter().any(|x| x.prozess == "stossanregung") {
                ereignis = true;
                let ek = w.koerper.iter().find(|k| k.art == el()).map(|k| (k.energie() - M_E) * 1e6);
                let ek = ek.expect("Elektron fehlt");
                assert!((6.0 - ek - 4.8865).abs() < 0.03, "Elektronenverlust {} eV", 6.0 - ek);
                let at = w.koerper.iter().find(|k| k.art == hg).expect("Atom fehlt");
                assert_eq!(at.atom_n, 1);
                assert!(at.name().contains("angeregt 4,89 eV"), "{}", at.name());
                break;
            }
        }
        if ereignis { angeregt += 1; } else {
            // kein Stoss: Elektron unveraendert
            let ek = w.koerper.iter().find(|k| k.art == el()).map(|k| (k.energie() - M_E) * 1e6).expect("Elektron fehlt");
            assert!((ek - 6.0).abs() < 1e-3, "Elektron ohne Stoss hat {} eV", ek);
            durch += 1;
        }
        assert!(w.zahlen_erhalten());
        assert!(w.energie_abweichung().abs() < 1e-6, "Energieabweichung {}", w.energie_abweichung());
    }
    println!("Franck-Hertz bei 6 eV: {} angeregt (Verlust 4,8865 eV), {} ohne Stoss", angeregt, durch);
    assert!(angeregt >= 3 && durch >= 3);
}

#[test]
fn licht_e_neue_szenen() {
    for id in ["h_spektrum", "absorption_h", "franck_hertz", "natrium"] {
        let mut w = Welt::neu(42);
        szenen::lade(&mut w, id).unwrap();
        let (mut abs_n, mut em_n, mut st_n) = (0, 0, 0);
        for _ in 0..10000 {
            w.schritt();
            abs_n += zaehle(&w, "absorption");
            em_n += zaehle(&w, "emission");
            st_n += zaehle(&w, "stossanregung");
        }
        let de = w.energie_abweichung();
        println!("Szene {:<14} Stossanregungen {:>4}, Emissionen {:>4}, Absorptionen {:>4}, Detektor {:>4}, Energieabweichung {:+.3e} MeV, verworfen {}", id, st_n, em_n, abs_n, w.detektor.len(), de, w.verworfen);
        assert!(w.zahlen_erhalten(), "Erhaltung in {}", id);
        assert!(de.abs() < 0.1, "Energieabweichung in {}: {}", id, de);
        assert_eq!(w.verworfen, 0, "verworfene Kanaele in {}", id);
        assert!(st_n > 0, "keine Stossanregung in {}", id);
    }
}

// ---------------------------------------------------------------- Gasentladung
fn linie_luft(z: i32, n: i32, von: i32, nach: i32) -> f64 {
    atom::luft_wellenlaenge(atom::HC_EV_NM / niveaus::uebergang_ev(z, n, z, nach, von))
}

#[test]
fn gas_a_linienwellenlaengen() {
    // Neon: 1s5-2p9 (640,22), 1s2-2p1 (585,25), 1s5-2p10 (703,24); Stufen: 1s5 = 1, 1s2 = 4, 2p10 = 5, 2p9 = 6, 2p1 = 14
    let (ne640, ne585, ne703) = (linie_luft(10, 10, 6, 1), linie_luft(10, 10, 14, 4), linie_luft(10, 10, 5, 1));
    // Helium: 3 3D (8) -> 2 3P (3), 3 1D (9) -> 2 1P (4)
    let (he587, he667) = (linie_luft(2, 2, 8, 3), linie_luft(2, 2, 9, 4));
    // Argon: 1s5 (1) -> 4p J=3 (5)
    let ar811 = linie_luft(18, 22, 5, 1);
    println!("Ne {:.3} {:.3} {:.3}; He {:.3} {:.3}; Ar {:.3} nm (Luft)", ne640, ne585, ne703, he587, he667, ar811);
    for (w, soll) in [(ne640, 640.22), (ne585, 585.25), (ne703, 703.24), (he587, 587.56), (he667, 667.82), (ar811, 811.53)] {
        assert!((w - soll).abs() < 0.05, "{} statt {}", w, soll);
    }
    // Resonanzlinien: Ne 1s4/1s2 74,37 / 73,59 nm, Ar 1s4/1s2 106,67 / 104,82 nm, He 2 1P 58,43 nm (Vakuum)
    for (z, n, st, soll) in [(10, 10, 2, 74.372), (10, 10, 4, 73.590), (18, 22, 2, 106.666), (18, 22, 4, 104.822), (2, 2, 4, 58.433)] {
        let nm = atom::HC_EV_NM / niveaus::anregung_ev(z, n, z, st);
        assert!((nm - soll).abs() < 0.01, "Z={} Stufe {}: {} statt {}", z, st, nm, soll);
    }
    // alle Tabellen: Energien steigen, Niveaus liegen unter der Ionisierungsenergie, Zweige zeigen nach unten
    for z in [2, 10, 18] {
        let t = niveaus::tabelle(z).unwrap();
        let ion = atom::ionisierungsenergie(z).0;
        for (i, s) in t.iter().enumerate() {
            assert!(s.ev < ion, "Z={} {} liegt ueber der Ionisierungsenergie", z, s.name);
            if i > 0 { assert!(s.ev >= t[i - 1].ev, "Z={} Energien nicht sortiert", z); }
            for a in &s.aeste { assert!((a.0 as usize) < i + 1 && a.1 > 0.0); }
        }
    }
}

/// Laeuft eine Roehrenszene und sammelt die Emissionen: (Wellenlaenge Luft in 0,1 nm -> Anzahl, VUV-Anzahl, Stossionisationen)
fn roehre_lauf(id: &str, schritte: usize, volt: Option<f64>) -> (Welt, BTreeMap<i64, usize>, usize, usize, usize) {
    let mut w = Welt::neu(42);
    szenen::lade(&mut w, id).unwrap();
    if let Some(v) = volt { w.spannung = v; }
    w.referenz_neu();
    let (mut linien, mut vuv, mut ion, mut anreg) = (BTreeMap::new(), 0, 0, 0);
    for _ in 0..schritte {
        w.schritt();
        for e in &w.ereignisse {
            match e.prozess {
                "emission" => {
                    let ev = e.q * 1e6;
                    let nm = atom::HC_EV_NM / ev;
                    if nm < 200.0 { vuv += 1; } else {
                        let luft = atom::luft_wellenlaenge(nm);
                        *linien.entry((luft * 10.0).round() as i64).or_insert(0) += 1;
                    }
                }
                "stossionisation" => ion += 1,
                "stossanregung" => anreg += 1,
                _ => {}
            }
        }
    }
    (w, linien, vuv, ion, anreg)
}

#[test]
fn gas_b_neonroehre() {
    let (w, linien, vuv, ion, anreg) = roehre_lauf("roehre_ne", 20000, None);
    let sichtbar: BTreeMap<i64, usize> = linien.iter().filter(|(k, _)| **k >= 3800 && **k <= 7800).map(|(k, v)| (*k, *v)).collect();
    let haeufigste = sichtbar.iter().max_by_key(|(_, v)| **v).map(|(k, v)| (*k as f64 / 10.0, *v)).unwrap();
    println!("Neonroehre: {} sichtbare Linien, VUV {}, Ionisationen {}, Anregungen {}, haeufigste {:.1} nm ({}x), Strom {} Elektronen, neutralisiert {}, Energieabweichung {:+.3e} MeV, verworfen {}",
        sichtbar.len(), vuv, ion, anreg, haeufigste.0, haeufigste.1, w.strom_zaehler, w.neutralisiert, w.energie_abweichung(), w.verworfen);
    println!("Linien: {:?}", sichtbar.iter().map(|(k, v)| format!("{:.1}:{}", *k as f64 / 10.0, v)).collect::<Vec<_>>());
    assert!(sichtbar.len() >= 5, "nur {} sichtbare Linien", sichtbar.len());
    assert!(vuv > 0, "keine VUV-Photonen");
    assert!(haeufigste.0 >= 580.0 && haeufigste.0 <= 710.0, "haeufigste Linie {} nm", haeufigste.0);
    assert!(w.zahlen_erhalten());
    assert!(w.energie_abweichung().abs() < 0.1);
    assert_eq!(w.verworfen, 0);
}

#[test]
fn gas_c_ohne_feld_keine_anregung() {
    let (w, linien, vuv, ion, anreg) = roehre_lauf("roehre_ne", 8000, Some(0.0));
    println!("0 V: Anregungen {}, Ionisationen {}, Linien {}, VUV {}", anreg, ion, linien.len(), vuv);
    assert_eq!(anreg + ion, 0);
    assert!(linien.is_empty() && vuv == 0);
    assert!(w.zahlen_erhalten());
    assert!(w.energie_abweichung().abs() < 1e-6);
}

#[test]
fn gas_d_stossionisation_exakt() {
    for (z, n, ev) in [(10, 10, 30.0), (2, 2, 40.0), (18, 22, 25.0), (1, 0, 20.0), (11, 12, 8.0), (80, 122, 15.0)] {
        let mut ionisiert = 0;
        for seed in 1..=12u64 {
            let mut w = Welt::neu(seed);
            w.kraefte = false; w.dt = 40.0; w.breite = 400.0; w.hoehe = 400.0;
            w.fuege_hinzu(kern(z, n), 200.0, 200.0, 0.0, 0.0, 0.0, z);
            w.schiesse(el(), 160.0, 200.5, 0.0, ev * 1e-6, 0);
            w.referenz_neu();
            for _ in 0..400 {
                w.schritt();
                if w.ereignisse.iter().any(|e| e.prozess == "stossionisation") {
                    ionisiert += 1;
                    let ionen = w.koerper.iter().filter(|k| k.art == kern(z, n) && k.elektronen == z - 1).count();
                    let el_n = w.koerper.iter().filter(|k| k.art == el()).count();
                    assert_eq!((ionen, el_n), (1, 2), "Z={}: Ion + 2 e- erwartet", z);
                    break;
                }
            }
            assert!(w.zahlen_erhalten());
            assert!(w.energie_abweichung().abs() < 1e-9, "Z={}: Energieabweichung {}", z, w.energie_abweichung());
        }
        println!("Stossionisation Z={} bei {} eV: {} von 12 Laeufen", z, ev, ionisiert);
        assert!(ionisiert >= 2, "Z={}: kaum Ionisationen", z);
    }
}

#[test]
fn gas_e_alle_roehrenszenen() {
    for id in ["roehre_ne", "roehre_he", "roehre_ar", "roehre_h", "roehre_hg", "roehre_na", "roehre_mix", "leuchtstoff"] {
        let mut w = Welt::neu(7);
        szenen::lade(&mut w, id).unwrap();
        let (mut em, mut anr, mut ion) = (0, 0, 0);
        let mut linien: BTreeMap<i64, usize> = BTreeMap::new();
        for _ in 0..10000 {
            w.schritt();
            for e in &w.ereignisse {
                match e.prozess {
                    "emission" => { em += 1; *linien.entry((atom::luft_wellenlaenge(atom::HC_EV_NM / (e.q * 1e6)) * 10.0).round() as i64).or_insert(0) += 1; }
                    "stossanregung" => anr += 1,
                    "stossionisation" => ion += 1,
                    _ => {}
                }
            }
        }
        let top = linien.iter().filter(|(k, _)| **k >= 3800 && **k <= 7800).max_by_key(|(_, v)| **v).map(|(k, v)| format!("{:.1} nm ({}x)", *k as f64 / 10.0, v)).unwrap_or_default();
        let vuv: usize = linien.iter().filter(|(k, _)| **k < 3800).map(|(_, v)| *v).sum();
        println!("Szene {:<12} Emissionen {:>4} (UV {:>3}), Anregungen {:>4}, Ionisationen {:>3}, Strom {:>3}, haeufigste sichtbare Linie {}, Energieabweichung {:+.2e} MeV, verworfen {}",
            id, em, vuv, anr, ion, w.strom_zaehler, top, w.energie_abweichung(), w.verworfen);
        assert!(w.zahlen_erhalten(), "Erhaltung in {}", id);
        assert!(w.energie_abweichung().abs() < 0.1);
        assert!(anr > 0, "keine Anregung in {}", id);
    }
}

#[test]
fn gas_f_kathode_und_anode() {
    // Ne+ an der Kathode: Ion wird neutral, Ladung/Leptonenzahl/Energie bleiben ueber das Elektrodenreservoir exakt
    let mut w = Welt::neu(3);
    w.kraefte = false; w.wand_fest = true; w.dt = 40.0; w.breite = 600.0; w.hoehe = 200.0; w.spannung = 60.0;
    w.fuege_hinzu(kern(10, 10), 300.0, 100.0, 0.0, 0.0, 0.0, 10);
    let ion = w.fuege_hinzu(kern(10, 10), 3.0, 50.0, -100.0, 0.0, 0.0, 9);
    w.setze_roehre(true);
    w.referenz_neu();
    for _ in 0..60 { w.schritt(); }
    let k = w.koerper.iter().find(|k| k.id == ion).unwrap();
    println!("Ion nach Kathode: Ladung {}, Elektronen {}, neutralisiert {}, Energieabweichung {:+.3e}", k.ladung3(), k.elektronen, w.neutralisiert, w.energie_abweichung());
    assert_eq!(k.ladung3(), 0);
    assert_eq!(w.neutralisiert, 1);
    assert!(w.zahlen_erhalten());
    assert!(w.energie_abweichung().abs() < 1e-6);
    // Elektron an der Anode: kehrt an der Kathode zurueck, Strom zaehlt, Energie ueber die Spannungsquelle im Soll
    let mut w = Welt::neu(4);
    w.kraefte = false; w.wand_fest = true; w.dt = 40.0; w.breite = 600.0; w.hoehe = 200.0; w.spannung = 60.0;
    let e = w.schiesse(el(), 595.0, 100.0, 0.0, 50e-6, 0);
    w.setze_roehre(true);
    w.referenz_neu();
    for _ in 0..20 { w.schritt(); }
    let k = w.koerper.iter().find(|k| k.id == e).expect("Elektron fehlt");
    println!("Elektron nach Anode: x = {:.1}, Strom {}, Energieabweichung {:+.3e}", k.x, w.strom_zaehler, w.energie_abweichung());
    assert!(w.strom_zaehler >= 1 && k.x < 300.0);
    assert!(w.zahlen_erhalten());
    assert!(w.energie_abweichung().abs() < 1e-6);
}

// ---------------------------------------------------------------- Erweiterung: Hg sichtbar, Penning, Elektronenzahl, Neon-Ausbeute
/// Sichtbare Photonen (380 bis 780 nm, Luft) und alle Emissionen einer Roehrenszene nach `schritte` Schritten
fn sichtbar_zaehlen(id: &str, schritte: usize, seed: u64) -> (Welt, BTreeMap<i64, usize>, usize) {
    let mut w = Welt::neu(seed);
    szenen::lade(&mut w, id).unwrap();
    let (mut linien, mut sichtbar) = (BTreeMap::new(), 0);
    for _ in 0..schritte {
        w.schritt();
        for e in w.ereignisse.iter().filter(|e| e.prozess == "emission") {
            let luft = atom::luft_wellenlaenge(atom::HC_EV_NM / (e.q * 1e6));
            *linien.entry((luft * 10.0).round() as i64).or_insert(0usize) += 1;
            if (380.0..=780.0).contains(&luft) { sichtbar += 1; }
        }
    }
    (w, linien, sichtbar)
}

#[test]
fn neu_a_hg_sichtbare_linienwellenlaengen() {
    // Stufen: 1 = 6 3P1, 2 = 6 1P1, 3 = 6 3P0, 4 = 6 3P2, 5 = 7 3S1, 6 = 7 1S0, 7 = 6 1D2, 8 = 6 3D2 (NIST ASD, Hg I, Luftwellenlaenge)
    let soll = [((5, 3), 404.66), ((5, 1), 435.83), ((5, 4), 546.07), ((8, 2), 576.96), ((7, 2), 579.07), ((6, 1), 407.78)];
    for ((hoch, tief), nm) in soll {
        let l = linie_luft(80, 122, hoch, tief);
        println!("Hg {} -> {}: {:.3} nm (Luft), Soll {}", hoch, tief, l, nm);
        assert!((l - nm).abs() < 0.05, "Hg {} -> {}: {} statt {}", hoch, tief, l, nm);
    }
    // bestehende Linien unveraendert
    assert!((linie_luft(80, 122, 1, 0) - 253.65).abs() < 0.05);
    assert!((atom::HC_EV_NM / niveaus::anregung_ev(80, 122, 80, 2) - 184.95).abs() < 0.05);
    // Tabelle: Zweige zeigen auf existierende, energetisch tiefere Niveaus
    let t = niveaus::tabelle(80).unwrap();
    for (i, s) in t.iter().enumerate() { for a in &s.aeste { assert!((a.0 as usize) <= t.len() && s.ev > niveaus::anregung_ev(80, 122, 80, a.0) && a.1 > 0.0, "Hg {} Zweig {}", s.name, a.0); let _ = i; } }
    assert!(niveaus::ist_metastabil(80, 80, 3) && niveaus::ist_metastabil(80, 80, 4) && !niveaus::ist_metastabil(80, 80, 1));
}

#[test]
fn neu_b_hg_roehre_sichtbar() {
    let (w, linien, sichtbar) = sichtbar_zaehlen("roehre_hg", 20000, 42);
    let namen = [(4046, "404,66"), (4078, "407,78"), (4358, "435,83"), (5461, "546,07"), (5770, "576,96"), (5791, "579,07")];
    let mut gefunden = Vec::new();
    for (k, n) in namen { let c: usize = linien.iter().filter(|(l, _)| (**l - k).abs() <= 1).map(|(_, v)| *v).sum(); if c > 0 { gefunden.push(format!("{} nm: {}x", n, c)); } }
    let uv: usize = linien.iter().filter(|(l, _)| (**l - 2536).abs() <= 2).map(|(_, v)| *v).sum();
    println!("Hg-Roehre 20000 Schritte: sichtbare Photonen {}, Linien {:?}, 253,65 nm: {}x, Alle Linien {:?}, Strom {}, Energieabweichung {:+.2e}, verworfen {}", sichtbar, gefunden, uv, linien, w.strom_zaehler, w.energie_abweichung(), w.verworfen);
    assert!(gefunden.len() >= 3, "nur {} sichtbare Hg-Linien: {:?}", gefunden.len(), gefunden);
    assert!(uv > 0, "keine 253,7-nm-Emission");
    assert!(uv > sichtbar, "UV muss weiter ueberwiegen");
    assert!(w.zahlen_erhalten() && w.energie_abweichung().abs() < 0.1 && w.verworfen == 0);
}

#[test]
fn neu_c_penning() {
    // Ne in 1s5 (16,62 eV) neben Ar im Grundzustand (I = 15,76 eV) -> Ne + Ar+ + e-, Elektron bekommt den Ueberschuss
    for (stufe, e_exc) in [(1, 16.6192), (3, 16.7154)] {
        let mut w = Welt::neu(3);
        w.kraefte = false; w.dt = 20.0; w.breite = 400.0; w.hoehe = 400.0; w.wand_fest = true;
        let ne = w.fuege_hinzu(kern(10, 10), 200.0, 200.0, 0.0, 0.0, 0.0, 10);
        let ar = w.fuege_hinzu(kern(18, 22), 212.0, 200.0, 0.0, 0.0, 0.0, 18);
        assert!(w.setze_atomstufe(ne, stufe));
        w.referenz_neu();
        let mut ek = None;
        for _ in 0..50 {
            w.schritt();
            if w.ereignisse.iter().any(|e| e.prozess == "penning") {
                ek = w.koerper.iter().find(|k| k.art == el()).map(|k| (k.energie() - M_E) * 1e6);
                let ionen = w.koerper.iter().filter(|k| k.art == kern(18, 22) && k.elektronen == 17).count();
                let neon = w.koerper.iter().filter(|k| k.art == kern(10, 10) && k.elektronen == 10 && k.atom_n == 0).count();
                assert_eq!((ionen, neon), (1, 1), "Ar+ und Ne im Grundzustand erwartet");
                break;
            }
        }
        let _ = ar;
        let ek = ek.expect("kein Penning-Ereignis");
        let soll = e_exc - 15.7596;
        println!("Penning Ne Stufe {}: Elektron {:.4} eV (Soll {:.4}), Energieabweichung {:+.3e} MeV", stufe, ek, soll, w.energie_abweichung());
        assert!((ek - soll).abs() < 0.02, "Elektronenenergie {} statt {}", ek, soll);
        assert!(w.zahlen_erhalten());
        assert!(w.energie_abweichung().abs() < 1e-9, "Energieabweichung {}", w.energie_abweichung());
        assert_eq!(w.verworfen, 0);
    }
    // He 2 3S (19,82 eV) + Ar: ebenfalls moeglich; He 2 3S + Ne nicht (19,82 eV < 21,56 eV)
    for (z, n, zp, np, geht) in [(2, 2, 18, 22, true), (2, 2, 10, 10, false)] {
        let mut w = Welt::neu(5);
        w.kraefte = false; w.dt = 20.0; w.breite = 400.0; w.hoehe = 400.0; w.wand_fest = true;
        let he = w.fuege_hinzu(kern(z, n), 200.0, 200.0, 0.0, 0.0, 0.0, z);
        w.fuege_hinzu(kern(zp, np), 210.0, 200.0, 0.0, 0.0, 0.0, zp);
        assert!(w.setze_atomstufe(he, 1));
        w.referenz_neu();
        let mut p = 0;
        for _ in 0..50 { w.schritt(); p += zaehle(&w, "penning"); }
        println!("He 2 3S + Z={}: Penning {} (erwartet {})", zp, p, geht);
        assert_eq!(p > 0, geht);
        assert!(w.zahlen_erhalten() && w.energie_abweichung().abs() < 1e-9);
    }
    // roehre_mix: Penning kommt vor
    let mut w = Welt::neu(42);
    szenen::lade(&mut w, "roehre_mix").unwrap();
    let (mut pen, mut anr) = (0, 0);
    for _ in 0..20000 { w.schritt(); pen += zaehle(&w, "penning"); anr += zaehle(&w, "stossanregung"); }
    println!("roehre_mix 20000 Schritte: Penning-Ereignisse {}, Anregungen {}, Energieabweichung {:+.3e}, verworfen {}", pen, anr, w.energie_abweichung(), w.verworfen);
    assert!(pen > 0, "kein Penning in roehre_mix");
    assert!(w.zahlen_erhalten() && w.energie_abweichung().abs() < 0.1);
}

#[test]
fn neu_d_elektronenzahl_einstellbar() {
    use kern::api::Atomwerk;
    let lauf = |soll: u32| {
        let mut a = Atomwerk::neu(42);
        a.szene_laden("roehre_ne");
        let neu = a.roehre_elektronen(soll);
        a.schritt(5000);
        let frei = a.welt.koerper.iter().filter(|k| k.art == el()).count();
        let (strom, de) = (a.welt.strom_zaehler, a.welt.energie_abweichung());
        println!("Soll {}: neu eingespeist {}, frei nach 5000 Schritten {}, Strom {}, zustand: {}, Energieabweichung {:+.3e}, Erhaltung {}", soll, neu, frei, strom, a.zustand_json().contains(&format!("\"elektronen_soll\":{}", soll)), de, a.welt.zahlen_erhalten());
        assert!(a.zustand_json().contains(&format!("\"elektronen_soll\":{}", soll)));
        assert!(a.welt.zahlen_erhalten() && de.abs() < 0.1 && a.welt.verworfen == 0);
        (frei, strom)
    };
    let (f12, s12) = lauf(12);
    let (f40, s40) = lauf(40);
    assert!((f12 as i64 - 12).abs() <= 2, "Soll 12: {}", f12);
    assert!((f40 as i64 - 40).abs() <= 2, "Soll 40: {}", f40);
    assert!(s40 > s12, "Strom bei 40 ({}) nicht hoeher als bei 12 ({})", s40, s12);
    // Absenken: ueberzaehlige Elektronen gehen an der Anode ab
    let mut a = Atomwerk::neu(7);
    a.szene_laden("roehre_ne");
    a.roehre_elektronen(40);
    a.schritt(2000);
    a.roehre_elektronen(10);
    a.schritt(6000);
    let frei = a.welt.koerper.iter().filter(|k| k.art == el()).count();
    println!("40 -> 10: frei {}", frei);
    assert!((frei as i64 - 10).abs() <= 2, "nach Absenken auf 10: {}", frei);
}

#[test]
fn neu_e_neon_sichtbare_ausbeute() {
    // Vorher (urspruengliche Physik, Mittel ueber Seed 1..20, je 10 000 Schritte): 27,0 (Seed 1..5: 19, 28, 17, 16, 35; Seed 42: 46)
    let (w, _l, s42) = sichtbar_zaehlen("roehre_ne", 10000, 42);
    let mut summe = 0;
    let mut je = Vec::new();
    for seed in 1..=20u64 { let (_, _, s) = sichtbar_zaehlen("roehre_ne", 10000, seed); summe += s; je.push(s); }
    let mittel = summe as f64 / 20.0;
    println!("Neonroehre: sichtbare Photonen je 10000 Schritte: Seed 42: {} (vorher 46); Mittel Seed 1..20: {:.1} (vorher 27,0), je Seed {:?}", s42, mittel, je);
    assert!(mittel >= 54.0, "Mittel {} < 54 (doppelt so viel wie vorher)", mittel);
    assert!(w.zahlen_erhalten() && w.energie_abweichung().abs() < 0.1 && w.verworfen == 0);
}

// ---------------------------------------------------------------- Helium-Neon: resonanter Energieuebertrag (stossuebertrag)
#[test]
fn hene_a_uebertrag_energie_erhalten() {
    // He 2 3S (Stufe 1, 19,820 eV) neben Ne in Ruhe -> He + Ne 2s2 (Stufe 15, 19,780 eV); Luecke 0,040 eV wird Bewegungsenergie
    let mut w = Welt::neu(11);
    w.zerfall_s_pro_schritt = 1e-9;
    w.kraefte = false; w.dt = 20.0; w.breite = 400.0; w.hoehe = 400.0; w.wand_fest = true;
    let he = w.fuege_hinzu(kern(2, 2), 200.0, 200.0, 0.0, 0.0, 0.0, 2);
    w.fuege_hinzu(kern(10, 10), 212.0, 200.0, 0.0, 0.0, 0.0, 10);
    assert!(w.setze_atomstufe(he, 1));
    w.referenz_neu();
    let mut gefunden = false;
    for _ in 0..50 {
        w.schritt();
        if let Some(e) = w.ereignisse.iter().find(|e| e.prozess == "stossuebertrag") {
            gefunden = true;
            println!("He 2 3S -> Ne: {} (q = {:.4} eV)", e.gleichung, e.q * 1e6);
            assert!((e.q * 1e6 - 0.0398).abs() < 0.002, "Energieluecke {} eV", e.q * 1e6);
            let ekin: f64 = w.koerper.iter().filter(|k| k.art.ist_kern()).map(|k| (k.energie() - k.masse()) * 1e6).sum();
            assert!((ekin - e.q * 1e6).abs() < 1e-4, "Bewegungsenergie {} eV statt {}", ekin, e.q * 1e6);
            break;
        }
    }
    assert!(gefunden, "kein Uebertrag He 2 3S -> Ne 2s2");
    let ne_stufe: Vec<i32> = w.koerper.iter().filter(|k| k.art == kern(10, 10)).map(|k| k.atom_n).collect();
    let he_stufe: Vec<i32> = w.koerper.iter().filter(|k| k.art == kern(2, 2)).map(|k| k.atom_n).collect();
    assert!(he_stufe == vec![0] && (ne_stufe == vec![15] || ne_stufe[0] > 4), "He {:?}, Ne {:?}", he_stufe, ne_stufe);
    println!("Energieabweichung {:+.3e} MeV, verworfen {}", w.energie_abweichung(), w.verworfen);
    assert!(w.zahlen_erhalten());
    assert!(w.energie_abweichung().abs() < 1e-9, "Energieabweichung {}", w.energie_abweichung());
    assert_eq!(w.verworfen, 0);
    // Danach strahlt Ne 2s2 ins Infrarot (1152 nm u. a.), dann 2p -> 1s im Roten
    let mut em = 0;
    for _ in 0..3000 { w.schritt(); em += zaehle(&w, "emission"); }
    assert!(em >= 2, "Ne strahlt nicht ({} Emissionen)", em);
    assert!(w.energie_abweichung().abs() < 1e-9);
}

#[test]
fn hene_b_fehlbetrag_braucht_bewegung() {
    // He 2 1S (Stufe 2, 20,616 eV) -> Ne 3s2 (Stufe 16, 20,663 eV): 0,047 eV fehlen. In Ruhe: kein Uebertrag.
    // Mit 0,2 eV Relativbewegung: Uebertrag, die Bewegungsenergie sinkt genau um den Fehlbetrag.
    for (e_rel_ev, geht) in [(0.0, false), (0.2, true)] {
        let mut w = Welt::neu(13);
        w.kraefte = false; w.dt = 20.0; w.breite = 400.0; w.hoehe = 400.0; w.wand_fest = true;
        let m_he = Art::Kern { z: 2, n: 2 };
        let he = w.fuege_hinzu(m_he, 200.0, 200.0, 0.0, 0.0, 0.0, 2);
        w.fuege_hinzu(kern(10, 10), 212.0, 200.0, 0.0, 0.0, 0.0, 10);
        assert!(w.setze_atomstufe(he, 2));
        if e_rel_ev > 0.0 {
            let i = w.pos(he).unwrap();
            let m = w.koerper[i].masse();
            let p = (2.0 * m * e_rel_ev * 1e-6).sqrt(); // He laeuft auf das ruhende Ne zu (fast die ganze Energie ist Schwerpunktsenergie)
            assert!(w.setze_impuls(he, p, 0.0));
        }
        w.referenz_neu();
        let ekin0: f64 = w.koerper.iter().map(|k| k.energie() - k.masse()).sum::<f64>() * 1e6;
        let mut q = None;
        for _ in 0..50 {
            w.schritt();
            if let Some(e) = w.ereignisse.iter().find(|e| e.prozess == "stossuebertrag") { q = Some(e.q * 1e6); break; }
        }
        println!("He 2 1S + Ne, Relativenergie {} eV: Uebertrag {:?}", e_rel_ev, q);
        assert_eq!(q.is_some(), geht);
        if let Some(q) = q {
            assert!((q + 0.0470).abs() < 0.002, "Fehlbetrag {} eV", q);
            assert!(w.koerper.iter().any(|k| k.art == kern(10, 10) && k.atom_n == 16) || zaehle(&w, "emission") > 0);
            let ekin1: f64 = w.koerper.iter().filter(|k| k.art.ist_kern()).map(|k| k.energie() - k.masse()).sum::<f64>() * 1e6;
            assert!((ekin1 - (ekin0 + q)).abs() < 1e-4, "Bewegungsenergie {} statt {}", ekin1, ekin0 + q);
        }
        assert!(w.zahlen_erhalten());
        assert!(w.energie_abweichung().abs() < 1e-9, "Energieabweichung {}", w.energie_abweichung());
        assert_eq!(w.verworfen, 0);
    }
}

#[test]
fn hene_c_roehre() {
    // Szene roehre_hene: Uebertraege kommen vor, Neon leuchtet (auch die Linien aus 3s2/2s2), Energie bleibt erhalten
    let mut w = Welt::neu(42);
    szenen::lade(&mut w, "roehre_hene").unwrap();
    let (mut ueb, mut ne_em, mut aus_s) = (0, 0, 0);
    let mut linien: BTreeMap<i64, usize> = BTreeMap::new();
    for _ in 0..20000 {
        w.schritt();
        for e in &w.ereignisse {
            if e.prozess == "stossuebertrag" { ueb += 1; }
            if e.prozess == "emission" && e.ein.iter().any(|x| x.1.contains("Ne")) {
                ne_em += 1;
                let nm = atom::luft_wellenlaenge(atom::HC_EV_NM / (e.q * 1e6));
                *linien.entry((nm * 10.0).round() as i64).or_insert(0) += 1;
                if [543.37, 593.93, 604.61, 611.80, 629.37, 632.82, 635.19, 640.11, 730.48, 886.53, 1029.54, 1062.07, 1084.45, 1140.91, 1152.27, 1160.15, 1176.68].iter().any(|l| (nm - l).abs() < 0.05) { aus_s += 1; }
            }
        }
    }
    let top: Vec<String> = linien.iter().map(|(k, v)| format!("{:.1} nm x{}", *k as f64 / 10.0, v)).collect();
    println!("roehre_hene 20000 Schritte: Uebertraege {}, Ne-Emissionen {}, davon aus 2s2/3s2 {}, Energieabweichung {:+.3e}, verworfen {}\n  {}", ueb, ne_em, aus_s, w.energie_abweichung(), w.verworfen, top.join(", "));
    assert!(ueb > 0, "kein Energieuebertrag in roehre_hene");
    assert!(ne_em > 0, "Neon leuchtet nicht");
    assert!(w.zahlen_erhalten() && w.energie_abweichung().abs() < 0.1);
}

// Keine Kerne jenseits der Kernkarte: U + U verschmilzt auch bei hoher Energie nicht (Quasispaltung, Modell)
#[test]
fn t_keine_ueberschweren_kerne() {
    for ecm in [10.0, 800.0, 2000.0] {
        let k = reaktion::vorschau(kern(92, 146), kern(92, 146), ecm);
        assert!(k.iter().all(|x| x.produkte.iter().all(|p| !p.contains("?"))), "U+U bei {} MeV: {:?}", ecm, k.iter().map(|x| x.produkte.clone()).collect::<Vec<_>>());
    }
    // Ca-48 + Cf-249 -> Og-297*: Z = 118 bleibt moeglich (so wurde Oganesson erzeugt)
    let k = reaktion::vorschau(kern(20, 28), kern(98, 151), 260.0);
    assert!(!k.is_empty(), "Ca-48 + Cf-249 sollte reagieren koennen");
}

// ---------------------------------------------------------------- heisse Kammer (Korrekturen 2026-12-10)
/// Reglermaximum der Oberflaeche: 10^3,3 keV = 1995 keV, kT = 2,0 MeV (2,3e10 K)
const KT_MAX_KEV: f64 = 1995.26;

fn zufall_lcg(r: &mut u64) -> f64 { *r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((*r >> 33) as f64) / ((1u64 << 31) as f64) }

#[test]
fn heiss_a_kein_he2_compound() {
    use kern::compound;
    use kern::regelwerk::Kontext;
    // ²He hat keinen gemessenen Zustand (AME2020/NUBASE2020): kein Compoundkern, nur die schwache Fusion p+p -> d e+ nu
    assert!(!nuklide::massen_gemessen(2, 0));
    assert!(nuklide::massen_gemessen(3, 2), "⁵Li steht in AME2020");
    let mut w = Welt::neu(1);
    w.fuege_hinzu(kern(1, 0), 10.0, 10.0, 0.0, 0.0, 0.0, 0);
    w.fuege_hinzu(kern(1, 0), 12.0, 10.0, 0.0, 0.0, 0.0, 0);
    w.fuege_hinzu(kern(2, 2), 14.0, 10.0, 0.0, 0.0, 0.0, 0);
    let (p1, p2, al) = (w.koerper[0].clone(), w.koerper[1].clone(), w.koerper[2].clone());
    let ctx = Kontext { verstaerkung: 1.0, roehre: false };
    let mut rng = Zufall::neu(3);
    for ecm in [0.01, 1.0, 10.0, 50.0, 200.0] {
        let k = w.regelwerk.paar(&p1, &p2, ecm, &ctx, &mut rng);
        assert!(!k.iter().any(|c| c.art == "Fusion"), "p+p bei {} MeV bildet ²He*", ecm);
        assert!(k.iter().any(|c| c.art == "Fusion (schwach)"), "p+p -> d e+ nu fehlt bei {} MeV", ecm);
        let qs = k.iter().find(|c| c.art == "Fusion (schwach)").unwrap().q;
        assert!((qs - 0.420).abs() < 0.002, "Q(p+p -> d e+ nu) = {} (AME2020: 0,420 MeV)", qs);
    }
    // p + ⁴He -> ⁵Li* bleibt (gemessene Resonanz, Q = -1,965 MeV)
    let k = w.regelwerk.paar(&p1, &al, 10.0, &ctx, &mut rng);
    let f = k.iter().find(|c| c.art == "Fusion").expect("p + ⁴He -> ⁵Li* fehlt");
    assert!((f.q + 1.965).abs() < 0.01, "Q(p + ⁴He -> ⁵Li) = {}", f.q);
    // Abregung: ³He* darf kein Neutron abgeben (Tochter ²He), ³H* kein Proton (Tochter Dineutron)
    let mut r2 = Zufall::neu(9);
    for _ in 0..2000 {
        if let Some(o) = compound::waehle(2, 1, 40.0, &mut r2) { assert!(o.weg != compound::Weg::Neutron, "³He* -> ²He + n"); }
        if let Some(o) = compound::waehle(1, 2, 40.0, &mut r2) { assert!(o.weg != compound::Weg::Proton, "³H* -> 2n + p"); }
    }
    println!("p+p: nur schwache Fusion (Q = 0,420 MeV); p + ⁴He -> ⁵Li* Q = {:.3} MeV", f.q);
}

#[test]
fn heiss_b_virtuelles_w_zerfaellt_sofort() {
    // Nackte ⁹⁴Sr-Kerne (Beta-minus, T1/2 = 75 s) mit sichtbarem W und Coulombkraft: Das virtuelle W entsteht in der
    // Coulombmulde des Tochterkerns. Es darf dort nicht haengen bleiben (frueher: Wartezustand uhr = 1e-300).
    let mut w = Welt::neu(5);
    w.breite = 400.0; w.hoehe = 400.0; w.dt = 2.0; w.wand_fest = true; w.w_sichtbar = true; w.kraefte = true;
    w.zerfall_s_pro_schritt = 1000.0;
    for (x, y) in [(150.0, 150.0), (250.0, 150.0), (150.0, 250.0), (250.0, 250.0), (200.0, 200.0), (120.0, 300.0)] {
        w.fuege_hinzu(kern(38, 56), x, y, 0.0, 0.0, 0.0, 0);
    }
    w.referenz_neu();
    let mut alter: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    let (mut max_alter, mut w_erzeugt, mut w_zerfallen) = (0u32, 0usize, 0usize);
    for _ in 0..400 {
        w.schritt();
        for e in &w.ereignisse {
            w_erzeugt += e.aus.iter().filter(|x| x.1.contains("virtuell")).count();
            if e.ein.iter().any(|x| x.1.contains("virtuell")) {
                w_zerfallen += 1;
                assert!(e.aus.iter().any(|x| x.1 == "e⁻"), "virtuelles W⁻ muss in e⁻ zerfallen: {}", e.gleichung);
            }
        }
        let jetzt: Vec<u32> = w.koerper.iter().filter(|k| k.virt > 0.0).map(|k| k.id).collect();
        alter.retain(|id, _| jetzt.contains(id));
        for id in jetzt { let a = alter.entry(id).or_insert(0); *a += 1; max_alter = max_alter.max(*a); }
        assert!(w.zahlen_erhalten(), "Ladung/Baryonen-/Leptonenzahl verletzt");
    }
    let abw = w.energie_abweichung();
    println!("virtuelle W: erzeugt {}, zerfallen {}, laengste Lebenszeit {} Schritte, uebrig {}, Energieabweichung {:.2e} MeV",
        w_erzeugt, w_zerfallen, max_alter, w.koerper.iter().filter(|k| k.virt > 0.0).count(), abw);
    assert!(w_erzeugt >= 6, "zu wenige Betazerfaelle: {}", w_erzeugt);
    assert!(max_alter <= 1, "virtuelles W lebt {} Schritte", max_alter);
    assert_eq!(w_erzeugt, w_zerfallen + w.koerper.iter().filter(|k| k.virt > 0.0).count());
    assert!(abw.abs() < 1e-3, "Energie: {}", abw);
}

#[test]
fn heiss_c_temperatur_bucht_waermebad() {
    // Temperaturregler: Die zugefuehrte Energie kommt aus dem Waermebad. Sie steht im Soll (keine Referenz-Ruecksetzung)
    // und zaehlt nicht als "frei geworden".
    let mut w = Welt::neu(11);
    w.breite = 200.0; w.hoehe = 200.0; w.dt = 2.0;
    let mut r = 77u64;
    for _ in 0..30 { let (x, y) = (zufall_lcg(&mut r) * 200.0, zufall_lcg(&mut r) * 200.0); w.fuege_hinzu(kern(1, 0), x, y, 0.0, 0.0, 0.0, 0); }
    w.referenz_neu();
    let e0: f64 = w.koerper.iter().map(|k| k.energie()).sum();
    w.setze_temperatur(KT_MAX_KEV);
    let e1: f64 = w.koerper.iter().map(|k| k.energie()).sum();
    assert!((w.waermebad - (e1 - e0)).abs() < 1e-9 && w.waermebad > 10.0, "Waermebad {} statt {}", w.waermebad, e1 - e0);
    assert!(w.energie_abweichung().abs() < 1e-9);
    assert!(w.kernenergie_frei().abs() < 1e-9);
    // reines heisses Protonengas: kein Compoundkern (²He), Zaehler bleibt bei 0
    // Seit dem thermischen Photonenbad koennen Badphotonen am Proton e+e- -Paare bilden (je Paar 2 m_e c^2 = 1,022 MeV
    // Ruhemasse aus Bewegungsenergie): Der Zaehler ist dann genau -1,022 MeV je vorhandenem Positron, sonst 0.
    // Seit dem Paarplasma (Breit-Wheeler im Bad) gibt es mehr Paarelektronen; faengt ein Proton eins ein, wird die
    // Bindungsenergie des Wasserstoffatoms (13,6 eV) frei: auch sie zaehlt mit.
    let mut he2 = 0;
    for _ in 0..1500 { w.schritt(); he2 += w.ereignisse.iter().filter(|e| e.aus.iter().chain(e.ein.iter()).any(|x| x.1.starts_with("²He"))).count(); }
    let positronen = w.koerper.iter().filter(|k| k.art == Art::aus_key("e+")).count() as f64;
    let bindung: f64 = w.koerper.iter().filter(|k| k.art.ist_kern() && k.elektronen > 0).map(|k| masse_von(k.art, 0.0, 0) + k.elektronen as f64 * M_E - kern::welt::ruhe_grund(k)).sum();
    println!("Protonengas kT = 2 MeV, 1500 Schritte: frei {:.6} MeV, Positronen {}, Atom-Bindung {:.2e} MeV, Waermebad {:.1} MeV, Abweichung {:.2e} MeV, Bad-Paare {:?}", w.kernenergie_frei(), positronen, bindung, w.waermebad, w.energie_abweichung(), w.bad_paare);
    assert_eq!(he2, 0, "²He im reinen p-Gas");
    assert!((w.kernenergie_frei() + 2.0 * M_E * positronen - bindung).abs() < 1e-6, "Zaehler im reinen p-Gas: {} bei {} Positronen", w.kernenergie_frei(), positronen);
    assert!(w.energie_abweichung().abs() < 0.05);
}

/// Heisse Kammer wie in der Beobachtung (freie Kammer, Regler ganz rechts, W sichtbar, Zeitraffer)
fn heisse_kammer(seed: u64, schwer: bool, w_sichtbar: bool) -> Welt {
    let mut w = Welt::neu(seed);
    w.breite = 400.0; w.hoehe = 400.0; w.dt = 2.0; w.wand_fest = true; w.w_sichtbar = w_sichtbar; w.zerfall_s_pro_schritt = 1.0;
    let mut r = 12345u64;
    let setze = |w: &mut Welt, art: Art, anz: usize, r: &mut u64| for _ in 0..anz { let (x, y) = (zufall_lcg(r) * 400.0, zufall_lcg(r) * 400.0); w.fuege_hinzu(art, x, y, 0.0, 0.0, 0.0, 0); };
    setze(&mut w, kern(1, 0), 40, &mut r);
    setze(&mut w, kern(2, 2), 15, &mut r);
    setze(&mut w, kern(1, 1), 8, &mut r);
    setze(&mut w, kern(0, 1), 10, &mut r);
    setze(&mut w, Art::aus_key("e-"), 10, &mut r);
    if schwer { setze(&mut w, kern(92, 143), 6, &mut r); }
    w.referenz_neu();
    w.setze_temperatur(KT_MAX_KEV);
    w
}

#[test]
fn heiss_d_kammer_20000_schritte() {
    let mut w = heisse_kammer(21, false, true);
    let b0 = w.bilanz_ist();
    let (mut he2, mut max_virt_alter, mut reale_w) = (0usize, 0u32, 0usize);
    let mut alter: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    let mut max_abw: f64 = 0.0;
    let mut max_koerper = 0;
    let w_art = [Art::aus_key("W-"), Art::aus_key("W+")];
    for _ in 0..20000 {
        w.schritt();
        for e in &w.ereignisse {
            if e.aus.iter().chain(e.ein.iter()).any(|x| x.1.starts_with("²He")) { he2 += 1; }
        }
        let jetzt: Vec<u32> = w.koerper.iter().filter(|k| k.virt > 0.0).map(|k| k.id).collect();
        alter.retain(|id, _| jetzt.contains(id));
        for id in jetzt { let a = alter.entry(id).or_insert(0); *a += 1; max_virt_alter = max_virt_alter.max(*a); }
        reale_w += w.koerper.iter().filter(|k| k.virt == 0.0 && w_art.contains(&k.art)).count();
        max_abw = max_abw.max(w.energie_abweichung().abs());
        max_koerper = max_koerper.max(w.koerper.len());
    }
    let frei = w.kernenergie_frei();
    let baryonen = b0.baryon3 / 3;
    println!("heisse Kammer 20000 Schritte: Koerper max {}, jetzt {}, ²He-Ereignisse {}, reale W {}, virt. W max. Alter {} Schritte, |ist-soll| max {:.3} MeV, frei {:.2} MeV (Grenze {} MeV), Waermebad {:.1} MeV, Ereignisse {}",
        max_koerper, w.koerper.len(), he2, reale_w, max_virt_alter, max_abw, frei, 8.8 * baryonen as f64, w.waermebad, w.ereignis_zaehler);
    assert_eq!(he2, 0, "²He entstanden");
    assert_eq!(reale_w, 0, "reale W unterhalb der Schwelle (80,4 GeV)");
    assert!(max_virt_alter <= 1, "virtuelles W lebt {} Schritte", max_virt_alter);
    assert!(w.zahlen_erhalten());
    assert!(max_abw < 1.0, "Energiebilanz: |ist-soll| = {} MeV", max_abw);
    // frei gewordene Kernenergie kann hoechstens die Bindungsenergie aller Nukleonen sein (Fe/Ni: 8,8 MeV je Nukleon)
    assert!(frei.abs() < 8.8 * baryonen as f64, "Zaehler {} MeV unmoeglich", frei);
}

#[test]
fn heiss_e_uran_energie_haelt() {
    // Mit nackten U-235-Kernen lief die Energie frueher weg (+876 MeV in 4000 Schritten): grober Integrator
    // (Teilschritt >= dt/40) und gefangene Elektronen in der Coulombmulde.
    let mut w = heisse_kammer(31, true, true);
    let mut max_abw: f64 = 0.0;
    let t0 = std::time::Instant::now();
    // Positronen im Gleichgewicht (Paarplasma, siehe nse_e): Mittel ueber die zweite Haelfte
    let (ep, em) = (Art::aus_key("e+"), Art::aus_key("e-"));
    let (mut sp, mut sd, mut n, mut max_koerper) = (0.0, 0.0, 0.0, 0usize);
    for i in 0..SCHRITTE_URAN {
        w.schritt(); max_abw = max_abw.max(w.energie_abweichung().abs()); max_koerper = max_koerper.max(w.koerper.len());
        if i >= SCHRITTE_URAN / 2 { let p = w.koerper.iter().filter(|k| k.art == ep).count() as f64; sp += p; sd += w.koerper.iter().filter(|k| k.art == em).count() as f64 - p; n += 1.0; }
    }
    let max_ekin = w.koerper.iter().map(|k| k.energie() - k.masse()).fold(0.0, f64::max);
    let (np, delta) = (sp / n, sd / n);
    let soll = positronen_vorhersage(KT_MAX_KEV / 1000.0, w.bad_volumen(), delta);
    println!("Uran heiss {} Schritte ({:.0} s): |ist-soll| max {:.3} MeV, Koerper {} (max {}), frei {:.1} MeV, Waermebad {:.1} MeV, max Ekin {:.1} MeV; Positronen im Mittel {:.2} (Fermi-Dirac {:.2} bei {:.2} e- Ueberschuss), Bad-Paare {:?}",
        SCHRITTE_URAN, t0.elapsed().as_secs_f64(), max_abw, w.koerper.len(), max_koerper, w.kernenergie_frei(), w.waermebad, max_ekin, np, soll, delta, w.bad_paare);
    assert!(w.zahlen_erhalten());
    assert!(max_abw < 1.0, "Energiebilanz mit Uran: {} MeV", max_abw);
    assert!(w.koerper.len() < 400, "Kammer zu voll: {} Koerper", w.koerper.len());
    assert!((np / soll - 1.0).abs() < 0.3, "Positronen {} statt {} (Fermi-Dirac)", np, soll);
}
/// 1500 Schritte. Frueher wuchs die Kammer dabei auf ~1050 Koerper (Abdampfen von n, p, alpha; Gammas, Neutrinos, e+e-);
/// seit schwarzer Wand und Ueberdruckventil (BAD_KOERPER_MAX) bleibt sie bei rund 300 bis 320 (gemessen 2026-12-23).
const SCHRITTE_URAN: usize = 1500;

// ---------------------------------------------------------------- Thermisches Photonenbad (NSE)
fn deuteriumgas(seed: u64, kt_kev: f64) -> Welt {
    let mut w = Welt::neu(seed);
    w.breite = 400.0; w.hoehe = 400.0; w.dt = 2.0;
    let mut r = 4242u64 ^ seed;
    for _ in 0..40 { let (x, y) = (zufall_lcg(&mut r) * 400.0, zufall_lcg(&mut r) * 400.0); w.fuege_hinzu(kern(1, 1), x, y, 0.0, 0.0, 0.0, 0); }
    // Fusion aus: Die Abnahme von d kommt dann nur vom Photonenbad
    w.regelwerk.schalte("fusion", false);
    w.referenz_neu();
    w.setze_temperatur(kt_kev);
    w
}

#[test]
fn nse_a_deuterium_zerfaellt_bei_1_5_mev() {
    let mut w = deuteriumgas(5, 1500.0);
    let rate = w.bad_rate(1, 1);
    let d0 = w.koerper.iter().filter(|k| k.art == kern(1, 1)).count();
    let mut max_rel: f64 = 0.0;
    let mut photo = 0;
    const N: usize = 1500;
    for _ in 0..N {
        w.schritt();
        photo += w.ereignisse.iter().filter(|e| e.prozess == "photodesintegration").count();
        max_rel = max_rel.max((w.energie_abweichung() / w.soll.e).abs());
    }
    let d1 = w.koerper.iter().filter(|k| k.art == kern(1, 1)).count();
    let (np, nn) = (w.koerper.iter().filter(|k| k.art == kern(1, 0)).count(), w.koerper.iter().filter(|k| k.art == kern(0, 1)).count());
    println!("NSE kT = 1,5 MeV: Rate d {:.3e} je fm/c (Lebensdauer {:.2e} s echt, {:.0} fm/c mit Zeitraffer), d {} -> {} nach {} Schritten, p {}, n {}, Photoabsorptionen {}, Badphotonen {} (Soll {:.1}), |ist-soll|/soll max {:.2e}, Waermebad {:.1} MeV, frei {:.2} MeV",
        rate, 1.0 / rate * FMC_S, 1.0 / (rate * kern::welt::BAD_ZEITRAFFER), d0, d1, N, np, nn, photo, w.bad_photonen.len(), w.bad_soll(), max_rel, w.waermebad, w.kernenergie_frei());
    assert!(w.zahlen_erhalten());
    assert!((d1 as f64) < 0.5 * d0 as f64, "Deuterium kaum zerlegt: {} -> {}", d0, d1);
    assert!(np > 0 && nn > 0);
    assert!(max_rel < 1e-6, "Energiebilanz relativ {}", max_rel);
    // Zerlegen kostet Bindungsenergie (2,2246 MeV je Deuteron): frei geworden ist negativ
    assert!(photo > 0 && w.kernenergie_frei() < 0.0);
}

#[test]
fn nse_b_keine_photodesintegration_bei_20_kev() {
    let mut w = deuteriumgas(6, 20.0);
    let mut r = 99u64;
    for _ in 0..5 { let (x, y) = (zufall_lcg(&mut r) * 400.0, zufall_lcg(&mut r) * 400.0); w.fuege_hinzu(kern(26, 30), x, y, 0.0, 0.0, 0.0, 0); w.fuege_hinzu(kern(2, 2), y, x, 0.0, 0.0, 0.0, 0); }
    w.referenz_neu();
    w.setze_temperatur(20.0);
    let (rd, rfe) = (w.bad_rate(1, 1), w.bad_rate(26, 30));
    let mut photo = 0;
    for _ in 0..1500 { w.schritt(); photo += w.ereignisse.iter().filter(|e| e.prozess == "photodesintegration").count(); }
    println!("NSE kT = 20 keV: Rate d {:.2e}, Fe-56 {:.2e} je fm/c, Badphotonen Soll {:.2e}, Photoabsorptionen {}", rd, rfe, w.bad_soll(), photo);
    assert_eq!(photo, 0);
    assert!(rd * kern::welt::BAD_ZEITRAFFER * 1e9 < 1e-6 && rfe * kern::welt::BAD_ZEITRAFFER * 1e9 < 1e-6);
    assert_eq!(w.koerper.iter().filter(|k| k.art == kern(1, 1)).count(), 40);
}

#[test]
fn nse_c_planck_spektrum_im_bad() {
    // Anzahldichte (CODATA hbar c): kT = 1 MeV -> 2 zeta(3)/pi^2 / 197,327^3 fm^-3 = 3,17e-8 fm^-3
    let n1 = kern::welt::photonen_dichte(1.0);
    assert!(rel(n1, 3.1700e-8) < 2e-3, "n_gamma {}", n1);
    let mut w = Welt::neu(8);
    w.breite = 1000.0; w.hoehe = 1000.0;
    let (mut summe, mut anzahl) = (0.0, 0usize);
    for _ in 0..30 {
        w.setze_temperatur(2000.0);
        for k in w.koerper.iter().filter(|k| w.bad_photonen.contains(&k.id)) { summe += k.energie(); anzahl += 1; }
    }
    let mittel = summe / anzahl as f64 / 2.0;
    // Einstrahlung der Wand: 1500 Schritte, Spektrum der neu eingestrahlten Photonen
    let mut w2 = Welt::neu(9);
    w2.breite = 1000.0; w2.hoehe = 1000.0; w2.dt = 2.0;
    // nur die Wand-Bilanz pruefen (exakt): ohne Paarplasma, denn die Bahnen der e+- (Coulomb-Teilschritte) bringen
    // einen Integrationsfehler von ~1e-4 MeV mit; das Paarplasma prueft nse_e
    w2.regelwerk.schalte("breit_wheeler", false);
    w2.setze_temperatur(1500.0);
    let mut e_ein = Vec::new();
    for _ in 0..1500 { let vor: std::collections::BTreeSet<u32> = w2.bad_photonen.clone(); w2.schritt(); for k in &w2.koerper { if w2.bad_photonen.contains(&k.id) && !vor.contains(&k.id) { e_ein.push(k.energie()); } } }
    let m2 = e_ein.iter().sum::<f64>() / e_ein.len().max(1) as f64 / 1.5;
    println!("Photonenbad kT = 2 MeV: {} Photonen, <E> = {:.3} kT (Planck 2,701 kT); Wand-Einstrahlung kT = 1,5 MeV: {} Photonen, <E> = {:.3} kT, im Bad {} (Soll {:.1}), Waermebad {:.2} MeV, |ist-soll| {:.1e}",
        anzahl, mittel, e_ein.len(), m2, w2.bad_photonen.len(), w2.bad_soll(), w2.waermebad, w2.energie_abweichung());
    assert!(anzahl > 1000);
    assert!((mittel / 2.701 - 1.0).abs() < 0.1, "<E>/kT = {}", mittel);
    assert!(e_ein.len() > 100 && (m2 / 2.701 - 1.0).abs() < 0.1, "Einstrahlung <E>/kT = {}", m2);
    assert!(w2.energie_abweichung().abs() < 1e-6);
}


// ---------------------------------------------------------------- Paarplasma: gamma gamma <-> e+ e- im Photonenbad
/// Fermi-Dirac-Vorhersage fuer die Positronenzahl im Kammervolumen v bei kT, wenn delta = N(e-) - N(e+) freie Elektronen
/// ueberzaehlig sind: mu aus V (n-(mu) - n+(mu)) = delta (Bisektion), dann N+ = V n+(mu) = V n(-mu)
fn positronen_vorhersage(kt: f64, v: f64, delta: f64) -> f64 {
    use kern::welt::fermi_dichte;
    let (mut a, mut b) = (-20.0 * kt, 20.0 * kt);
    for _ in 0..80 { let m = 0.5 * (a + b); if v * (fermi_dichte(kt, m) - fermi_dichte(kt, -m)) < delta { a = m; } else { b = m; } }
    v * fermi_dichte(kt, -0.5 * (a + b))
}

#[test]
fn nse_d_breit_wheeler_querschnitt() {
    use kern::prozesse::photo::{breit_wheeler_fm2, dirac_annihilation_fm2};
    let s0 = 4.0 * M_E * M_E;
    // Schwelle: sigma -> pi r_e^2 beta
    let s = s0 / (1.0 - 1e-4); let beta = (1.0 - s0 / s).sqrt();
    assert!(rel(breit_wheeler_fm2(s), std::f64::consts::PI * R_E * R_E * beta) < 2e-3, "Schwelle {}", breit_wheeler_fm2(s));
    assert_eq!(breit_wheeler_fm2(0.999 * s0), 0.0);
    // Maximum 1,70e-25 cm^2 = 17,0 fm^2 bei s = 1,97 * 4 m^2 (beta = 0,70)
    let (mut best, mut bs) = (0.0, 0.0);
    for i in 1..20000 { let s = s0 * (1.0 + i as f64 * 5e-4); let v = breit_wheeler_fm2(s); if v > best { best = v; bs = s / s0; } }
    println!("Breit-Wheeler: Maximum {:.4} fm^2 = {:.4e} cm^2 bei s = {:.3} * 4 m^2 (beta {:.3}); s = 2*4m^2: {:.3} fm^2, 10*4m^2: {:.3} fm^2",
        best, best * 1e-26, bs, (1.0 - 1.0 / bs).sqrt(), breit_wheeler_fm2(2.0 * s0), breit_wheeler_fm2(10.0 * s0));
    assert!((best * 1e-26 / 1.70e-25 - 1.0).abs() < 0.01 && (bs - 1.97).abs() < 0.03);
    // Formelwerte (direkt aus der Breit-Wheeler-Formel gerechnet): s = 2 * 4 m^2 -> 17,003 fm^2; 10 * 4 m^2 -> 7,331 fm^2
    assert!(rel(breit_wheeler_fm2(2.0 * s0), 17.0027) < 1e-3 && rel(breit_wheeler_fm2(10.0 * s0), 7.3315) < 1e-3);
    // Hochenergie-Grenzfall: sigma -> 4 pi r_e^2 (m^2/s) (ln(s/m^2) - 1)
    let s = 1e6 * s0; let asym = 4.0 * std::f64::consts::PI * R_E * R_E * M_E * M_E / s * ((s / (M_E * M_E)).ln() - 1.0);
    assert!(rel(breit_wheeler_fm2(s), asym) < 1e-3, "Hochenergie {} gegen {}", breit_wheeler_fm2(s), asym);
    // Dirac-Vernichtung, langsamer Grenzfall: sigma * v_rel -> pi r_e^2 c (v_rel = 2 beta_cm)
    let s = s0 / (1.0 - 1e-6); let b = (1.0 - s0 / s).sqrt();
    assert!(rel(dirac_annihilation_fm2(s) * 2.0 * b, std::f64::consts::PI * R_E * R_E) < 1e-3);
    // Dirac in der Laborform (Positron mit Lorentzfaktor g gegen ruhendes Elektron): sigma = pi r_e^2/(g+1) [ (g^2+4g+1)/(g^2-1) ln(g + sqrt(g^2-1)) - (g+3)/sqrt(g^2-1) ]
    for g in [1.5f64, 3.0, 10.0, 100.0] {
        let w = (g * g - 1.0).sqrt();
        let lab = std::f64::consts::PI * R_E * R_E / (g + 1.0) * ((g * g + 4.0 * g + 1.0) / (g * g - 1.0) * (g + w).ln() - (g + 3.0) / w);
        let s = 2.0 * M_E * M_E * (1.0 + g);
        assert!(rel(dirac_annihilation_fm2(s), lab) < 1e-6, "Dirac gamma = {g}: {} gegen {}", dirac_annihilation_fm2(s), lab);
    }
    // thermische Paarbildungsrate bei kT = 2 MeV gegen unabhaengige Doppelintegration (Python/scipy, 240x240 Energien,
    // Winkel adaptiv): R = 1/2 ∫∫ n n <sigma (1 - cos)> c = 1,093e-13 fm^-3 (fm/c)^-1; Fermi-Dirac-Dichte 1,879e-7 fm^-3
    let r = kern::welt::PaarRate::berechnen(2.0);
    println!("kT = 2 MeV: R0 = {:.4e} fm^-4, Blockade {:.3}, n0 = {:.4e} fm^-3, K = {:.3} fm^2 (= <sigma v>), Gamma(5 MeV) = {:.3e} je fm/c",
        r.r0, r.blockade, r.n0, r.k_ann, r.gamma_bei(5.0));
    assert!(rel(r.r0, 1.0928e-13) < 0.01, "R0 {}", r.r0);
    assert!(rel(r.n0, 1.8787e-7) < 3e-3, "n0 {}", r.n0);
    assert!(r.blockade > 0.3 && r.blockade < 0.9);
}

#[test]
fn nse_e_positronen_im_gleichgewicht() {
    // reines Protonen-Elektronen-Gas bei kT = 2 MeV: Breit-Wheeler aus dem Bad und Vernichtung ins Bad stellen die
    // Fermi-Dirac-Paardichte ein (Fusion aus, damit nur das Paarplasma arbeitet)
    let mut w = Welt::neu(41);
    w.breite = 400.0; w.hoehe = 400.0; w.dt = 2.0; w.wand_fest = true;
    let mut r = 515u64;
    for _ in 0..30 { let (x, y) = (zufall_lcg(&mut r) * 400.0, zufall_lcg(&mut r) * 400.0); w.fuege_hinzu(kern(1, 0), x, y, 0.0, 0.0, 0.0, 0); }
    for _ in 0..12 { let (x, y) = (zufall_lcg(&mut r) * 400.0, zufall_lcg(&mut r) * 400.0); w.fuege_hinzu(Art::aus_key("e-"), x, y, 0.0, 0.0, 0.0, 0); }
    w.regelwerk.schalte("fusion", false);
    w.referenz_neu();
    w.setze_temperatur(KT_MAX_KEV);
    let (ep, em) = (Art::aus_key("e+"), Art::aus_key("e-"));
    let (mut summe_p, mut summe_d, mut n, mut max_abw) = (0.0, 0.0, 0.0, 0.0f64);
    const N: usize = 900;
    for i in 0..N {
        w.schritt();
        max_abw = max_abw.max(w.energie_abweichung().abs());
        if i >= 300 {
            let p = w.koerper.iter().filter(|k| k.art == ep).count() as f64; let m = w.koerper.iter().filter(|k| k.art == em).count() as f64;
            summe_p += p; summe_d += m - p; n += 1.0;
        }
    }
    let (np, delta) = (summe_p / n, summe_d / n);
    let kt = KT_MAX_KEV / 1000.0; let v = w.bad_volumen();
    let soll = positronen_vorhersage(kt, v, delta); let soll0 = v * kern::welt::fermi_dichte(kt, 0.0);
    println!("Paarplasma kT = {} MeV, V = {:.2e} fm^3: Positronen im Mittel {:.2} (Fermi-Dirac mit Ueberschuss {:.2} e-: {:.2}, ohne Ueberschuss (mu = 0): {:.2}), Bad-Paare gebildet {}, vernichtet {}, |ist-soll| max {:.2e} MeV, Koerper {}",
        kt, v, np, delta, soll, soll0, w.bad_paare.0, w.bad_paare.1, max_abw, w.koerper.len());
    assert!(w.zahlen_erhalten());
    assert!(max_abw < 0.05, "Energiebilanz {}", max_abw);
    assert!(w.bad_paare.0 > 50 && w.bad_paare.1 > 50, "zu wenige Paarprozesse: {:?}", w.bad_paare);
    assert!((np / soll - 1.0).abs() < 0.3, "Positronen {} statt {}", np, soll);
}

// ---------------------------------------------------------------- Supernova (r-Prozess), s-Prozess, Radiokarbon
use kern::nukleosynthese as nuk;

fn r_lauf(lg: f64, t9: f64, tau_strom: f64, dauer: f64) -> nuk::Netz {
    let mut nz = nuk::Netz::neu(26, 30);
    nz.lg_nn = lg; nz.t9 = t9; nz.tau_strom = tau_strom;
    while nz.t < dauer - 1e-9 { nz.schritt(5e-4); }
    nz
}
fn spitze(h: &[f64], lo: usize, hi: usize) -> usize { (lo..=hi).max_by(|&a, &b| h[a].partial_cmp(&h[b]).unwrap()).unwrap() }

#[test]
fn nova_a_r_prozess_macht_gold() {
    // Supernova/Verschmelzung (Modell): n_n = 10^24 cm^-3, T9 = 1,2, Materie stroemt mit tau = 0,6 s aus dem Neutronenbad
    let mut nz = r_lauf(24.0, 1.2, 0.6, 3.0);
    let schwer = nz.besetzt(1e-6).iter().map(|&(z, n, _)| z + n).max().unwrap();
    let (db, dz, de) = nz.bilanz();
    println!("nach 3 s: {} % im Bad, <A> = {:.1}, schwerster Kern A = {}, {:.1} Neutronen je Saatkern, {:.0} MeV frei, Bilanz {:.1e} {:.1e} {:.1e}",
        100.0 * nz.anteil_im_bad(), nz.mittel_a(), schwer, nz.neutronen_netto, nz.energie_frei, db, dz, de);
    assert!(schwer > 190, "r-Prozess erreicht nur A = {}", schwer);
    nz.neutronen_an = false;
    nuk::zerfall_bis(&mut nz, 3e15);
    let h = nz.haeufigkeit_a();
    let au = nz.nach_zerfall(79, 118);
    let (s1, s2, s3) = (spitze(&h, 70, 100), spitze(&h, 115, 145), spitze(&h, 180, 205));
    let (db, dz, de) = nz.bilanz();
    println!("nach 10^8 Jahren: Au-197 {:.2e} je Saatkern (gemessen ist jetzt der Kern selbst: {:.2e}), Spitzen bei A = {}, {}, {}; Elektronen {:.1}, Spaltungen {:.2e}, Bilanz {:.1e} {:.1e} {:.1e} MeV",
        au, nz.haeufigkeit(79, 118), s1, s2, s3, nz.elektronen, nz.spaltungen, db, dz, de);
    assert!(au > 1e-4 && (nz.haeufigkeit(79, 118) - au).abs() < 1e-3 * au, "kein Gold nach dem Rueckzerfall");
    assert!((76..=84).contains(&s1) && (126..=134).contains(&s2) && (190..=200).contains(&s3), "Spitzen bei {} {} {}", s1, s2, s3);
    assert!(db.abs() < 1e-8 && dz.abs() < 1e-8 && de.abs() < 1e-5, "Bilanz verletzt");
}

#[test]
fn nova_b_wartepunkte_n82_n126() {
    // feste Dichte, kein Ausstroemen: Momentaufnahme des Pfads im (n,γ)⇄(γ,n)-Gleichgewicht
    let nz = r_lauf(24.0, 1.2, 0.0, 1.2);
    let mut hn = vec![0.0; 260];
    for (_, n, y) in nz.besetzt(0.0) { hn[n as usize] += y; }
    let pn = |n: usize| (hn[n] / ((hn[n - 6] + hn[n + 6]) / 2.0)).log10();
    let pfad = nz.pfad();
    let bei = |z: i32| pfad.iter().find(|p| p.0 == z).map(|p| p.1).unwrap_or(-1);
    println!("Haeufung bei N = 50: {:.2}, N = 82: {:.2}, N = 126: {:.2} (log10 gegen N ± 6); Pfad Z 28..30: {:?}, Z 44..48: {:?}, Z 66..72: {:?}",
        pn(50), pn(82), pn(126), (28..=30).map(bei).collect::<Vec<_>>(), (44..=48).map(bei).collect::<Vec<_>>(), (66..=72).map(bei).collect::<Vec<_>>());
    assert!(pn(82) > 0.3 && pn(126) > 0.3, "keine Wartepunkte");
    assert!((44..=48).any(|z| bei(z) == 82) && (66..=72).any(|z| bei(z) == 126) && (28..=30).any(|z| bei(z) == 50));
    // weit auf der neutronenreichen Seite: Cd am Pfad hat >= 82 Neutronen (stabil: hoechstens 68)
    assert!(bei(48) >= 82);
}

#[test]
fn nova_c_s_prozess_bleibt_am_tal() {
    // s-Prozess (Modell): n_n = 10^8 cm^-3, kT = 26 keV, 3000 Jahre (Neutronenbelichtung ~2,3 mb⁻¹)
    let mut nz = nuk::Netz::neu(26, 30);
    nz.lg_nn = 8.0; nz.t9 = 0.3;
    let tal = nz.tal();
    let jahr = 3.15576e7;
    let mut dt: f64 = 1e5;
    while nz.t < 3e3 * jahr { nz.schritt(dt.min(3e3 * jahr - nz.t)); dt = (dt * 1.2).min(1e8); }
    let mut weit = 0.0f64; let mut max_ab = 0;
    for (z, n, y) in nz.besetzt(1e-4) {
        // Elemente ohne stabiles Isotop (Tc, Pm): Tal der Nachbarn
        let mut ab = tal.iter().filter(|t| t.0 == z).map(|t| (t.1 - n).abs()).min().unwrap_or(99);
        if ab == 99 { ab = tal.iter().filter(|t| (t.0 - z).abs() == 1).map(|t| (t.1 - n).abs()).min().unwrap_or(99); }
        if ab > max_ab { max_ab = ab; }
        if ab > 2 { weit += y; }
    }
    let (db, dz, de) = nz.bilanz();
    let h = nz.haeufigkeit_a();
    println!("s-Prozess: <A> = {:.1}, {:.1} Neutronen je Saatkern, groesster Abstand zum Tal {} Neutronen, Anteil weiter als 2: {:.1e}, α {:.2e}, Bilanz {:.1e} {:.1e} {:.1e}; Spitzen A = {} {} {}",
        nz.mittel_a(), nz.neutronen_netto, max_ab, weit, nz.alphas, db, dz, de, spitze(&h, 80, 100), spitze(&h, 125, 150), spitze(&h, 195, 215));
    assert!(nz.mittel_a() > 62.0 && max_ab <= 3 && weit < 1e-3);
    assert!(db.abs() < 1e-8 && dz.abs() < 1e-8 && de.abs() < 1e-6);
}

#[test]
fn nova_d_reproduzierbar() {
    let a = r_lauf(26.0, 1.0, 0.4, 0.3);
    let b = r_lauf(26.0, 1.0, 0.4, 0.3);
    assert!(a.y == b.y && a.y_aus == b.y_aus && a.energie_frei == b.energie_frei);
}

#[test]
fn c14_a_zerfall_exponentiell() {
    use kern::radiokarbon as rk;
    let mut rng = Zufall::neu(14);
    let zeiten = rk::zerfallszeiten(400_000, &mut rng);
    // Restkerne nach k·1000 Jahren, Ausgleichsgerade durch ln N(t)
    let (mut sx, mut sy, mut sxx, mut sxy, mut m) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for k in 0..=20 {
        let t = 1000.0 * k as f64;
        let rest = zeiten.len() - zeiten.partition_point(|&x| x <= t);
        let y = (rest as f64).ln();
        sx += t; sy += y; sxx += t * t; sxy += t * y; m += 1.0;
    }
    let steigung = (m * sxy - sx * sy) / (m * sxx - sx * sx);
    let t_halb = -std::f64::consts::LN_2 / steigung;
    // Zerfaelle je Zeitfenster: Verhaeltnis aufeinanderfolgender Fenster = 2^(-Δt/T½)
    let fenster = |a: f64, b: f64| (zeiten.partition_point(|&x| x <= b) - zeiten.partition_point(|&x| x <= a)) as f64;
    let q = fenster(5700.0, 11400.0) / fenster(0.0, 5700.0);
    println!("C-14: T½ aus Monte Carlo {:.0} a (Soll 5700), Zerfaelle im 2. gegen 1. Halbwertszeit-Fenster {:.4} (Soll 0,5); Q(14N(n,p)) = {:.4} MeV, Q(β⁻) = {:.4} MeV, A0 = {:.4} Bq/g",
        t_halb, q, rk::q_entstehung(), rk::q_zerfall(), rk::aktivitaet_heute());
    assert!((t_halb / 5700.0 - 1.0).abs() < 0.02 && (q - 0.5).abs() < 0.02);
    assert!((rk::q_entstehung() - 0.626).abs() < 0.001 && (rk::q_zerfall() - 0.1565).abs() < 0.001);
    assert!((rk::aktivitaet_heute() - 0.226).abs() < 0.005, "spezifische Aktivitaet {}", rk::aktivitaet_heute());
}

#[test]
fn c14_b_altersformel_und_messfehler() {
    use kern::radiokarbon as rk;
    let a0 = rk::aktivitaet_heute();
    assert!((rk::alter_aus(a0, a0 / 2.0) - 5700.0).abs() < 1e-9 && (rk::alter_aus(a0, a0 / 8.0) - 17100.0).abs() < 1e-9);
    // Messung: Alter wird im Mittel getroffen, Fehler schrumpft mit 1/sqrt(Messdauer)
    let mut rng = Zufall::neu(5);
    let (wahr, masse) = (9000.0, 4.0);
    let mut lauf = |dauer: f64| { let v: Vec<rk::Messung> = (0..200).map(|_| rk::messen(wahr, masse, dauer, &mut rng)).collect(); v };
    let kurz = lauf(1800.0); let lang = lauf(4.0 * 1800.0);
    let mittel = |v: &[rk::Messung]| v.iter().map(|m| m.alter_a).sum::<f64>() / v.len() as f64;
    let streu = |v: &[rk::Messung]| { let mu = mittel(v); (v.iter().map(|m| (m.alter_a - mu).powi(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt() };
    let sig = |v: &[rk::Messung]| v.iter().map(|m| m.alter_fehler_a).sum::<f64>() / v.len() as f64;
    println!("C-14-Messung {} a, {} g: 30 min -> {:.0} ± {:.0} a (Streuung {:.0}), 2 h -> {:.0} ± {:.0} a (Streuung {:.0}); Impulse {} bzw. {}",
        wahr, masse, mittel(&kurz), sig(&kurz), streu(&kurz), mittel(&lang), sig(&lang), streu(&lang), kurz[0].impulse, lang[0].impulse);
    assert!((mittel(&lang) - wahr).abs() < 3.0 * streu(&lang) / (200f64).sqrt() + 20.0);
    assert!((sig(&kurz) / sig(&lang) - 2.0).abs() < 0.15, "Fehler skaliert nicht mit 1/sqrt(T)");
    assert!((streu(&kurz) / sig(&kurz) - 1.0).abs() < 0.2, "angegebener Fehler passt nicht zur Streuung");
}

#[test]
fn c14_c_kammer_macht_c14() {
    // Szene "radiokarbon": n + ¹⁴N → ¹⁴C + p in der echten Kammer, danach β⁻ zurueck zu ¹⁴N; Erhaltungssaetze streng
    let mut w = Welt::neu(3);
    szenen::lade(&mut w, "radiokarbon").unwrap();
    let (mut c14, mut zerfall) = (0, 0);
    for _ in 0..6000 {
        w.schritt();
        for e in &w.ereignisse {
            if e.aus.iter().any(|x| x.1.starts_with("¹⁴C")) && e.ein.iter().any(|x| x.1.starts_with("¹⁴N") || x.1.starts_with("¹⁵N")) { c14 += 1; }
            if e.ein.iter().any(|x| x.1.starts_with("¹⁴C")) && e.aus.iter().any(|x| x.1.starts_with("¹⁴N")) { zerfall += 1; }
            if std::env::var("AW_ZEIG").is_ok() { println!("{} {:?} -> {:?} q {:.3}", e.prozess, e.ein, e.aus, e.q); }
        }
    }
    println!("Radiokarbon-Kammer: {} mal ¹⁴C gebildet, {} Zerfaelle, Energieabweichung {:.1e} MeV, Zahlen erhalten {}", c14, zerfall, w.energie_abweichung(), w.zahlen_erhalten());
    assert!(c14 >= 1 && w.zahlen_erhalten() && w.energie_abweichung().abs() < 1e-3);
}

#[test]
fn welt_reproduzierbar_heisse_kammer() {
    // Gleicher Startwert -> gleicher Verlauf, auch mit Waermebad und mehr als 120 Koerpern (Raster der Kontaktsuche)
    let lauf = || { let mut w = heisse_kammer(8, true, false); let mut n = 0; for _ in 0..300 { w.schritt(); n = n.max(w.koerper.len()); }
        (w.bilanz_json(), w.koerper.iter().map(|k| (k.id, k.x.to_bits(), k.y.to_bits())).collect::<Vec<_>>(), n) };
    let (a, b) = (lauf(), lauf());
    println!("heisse Kammer: bis {} Koerper, gleich: {}", a.2, a == b);
    assert!(a.2 > 120 && a == b, "heisse Kammer nicht wiederholbar");
}
