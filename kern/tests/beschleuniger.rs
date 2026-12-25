//! Pruefungen des Teilchenbeschleunigers (kern/src/beschleuniger.rs) gegen Lehrbuch- und PDG-Werte:
//! (1) σ(e⁺e⁻ → μ⁺μ⁻) bei 10 GeV = 0,869 nb, (2) Z-Peak σ_had ≈ 41,5 nb (PDG 41,48 nb, Born), (3) Schwellen,
//! (4) Energie-/Impulserhaltung und Quantenzahlen jedes Ereignisses, (5) Zerfallslaengen exponentiell mit Mittel βγcτ,
//! (6) invariante Masse μ⁺μ⁻ aus Z = 91,19 GeV, (7) fester Strahl √s = √(2Em + 2m²), (8) R-Verhaeltnis in den Stufen.
use kern::beschleuniger::*;
use kern::teilchen;

fn sorte_key(t: &Teil) -> String { t.sorte.key() }

// (1) Punktquerschnitt mit γ- und Z-Austausch bei √s = 10 GeV
#[test]
fn eins_sigma_mumu() {
    let s = sigma_mumu(10.0);
    println!("σ(μμ, 10 GeV) = {s:.5} nb (Punkt {:.5})", sigma_punkt(10.0));
    assert!((s / 0.869 - 1.0).abs() < 0.01);
    // 1/s-Gesetz
    assert!((sigma_mumu(5.0) / sigma_mumu(2.5) - 0.25).abs() < 0.01);
}

// (2) Z-Resonanz: Maximum von σ_had (Born, ohne Abstrahlung im Anfangszustand) ~ 41,5 nb
#[test]
fn zwei_z_peak() {
    let mut best = (0.0, 0.0);
    for k in 0..4001 {
        let w = 89.0 + 4.0 * k as f64 / 4000.0;
        let s = sigma_had(w);
        if s > best.1 { best = (w, s); }
    }
    println!("Maximum σ_had = {:.3} nb bei {:.3} GeV; σ_μμ dort {:.4} nb", best.1, best.0, sigma_mumu(best.0));
    assert!((best.1 / 41.5 - 1.0).abs() < 0.05);
    assert!((best.0 - MZ).abs() < 0.1);
    // Verhaeltnis Hadronen zu Myonen am Peak R_ℓ = Γ_had/Γ_μμ = 20,77
    let rl = sigma_had(MZ) / sigma_mumu(MZ);
    println!("R_l = {rl:.3}");
    assert!((rl / 20.77 - 1.0).abs() < 0.02);
}

// (3) Schwellen: kein W-Paar unter 2 M_W, kein ZH unter M_Z + M_H, kein τ-Paar unter 2 m_τ, kein tt̄ unter 2 m_t
#[test]
fn drei_schwellen() {
    assert_eq!(sigma_ww(2.0 * MW - 0.01), 0.0);
    assert!(sigma_ww(2.0 * MW + 0.3) > 0.0);
    assert!((sigma_ww(161.3) * 1e3 - 3.69).abs() < 0.01);
    assert_eq!(sigma_zh(MZ + MH - 0.01), 0.0);
    let zh = sigma_zh(250.0) * 1e3;
    println!("σ(ZH, 250 GeV) = {zh:.4} pb");
    assert!(zh > 0.2 && zh < 0.26);
    assert_eq!(sigma_ferm(&FERMIONEN[2], 2.0 * MTAU - 0.001), 0.0);
    assert!(sigma_ferm(&FERMIONEN[2], 2.0 * MTAU + 0.01) > 0.0);
    assert_eq!(sigma_ferm(&FERMIONEN[11], 2.0 * MT - 0.01), 0.0);
    // Ereignisse knapp unter der W-Schwelle enthalten nie ein W
    let mut b = Beschleuniger::neu(3);
    b.einstellen(0, 2.0 * MW - 0.05, false);
    for _ in 0..3000 {
        assert!(b.stoss());
        assert!(!b.ev.teile.iter().any(|t| { let k = sorte_key(t); k == "W+" || k == "W-" }));
    }
    // knapp darueber mit Anreicherung: W-Paare kommen vor
    b.einstellen(0, 2.0 * MW + 1.0, false);
    b.anreichern = true;
    let mut ww = 0;
    for _ in 0..400 { b.stoss(); if b.ev.quelle == Some(Quelle::WW) { ww += 1; } }
    println!("WW bei 2 M_W + 1 GeV (angereichert): {ww} von 400");
    assert!(ww > 0);
}

fn pruefe_erhaltung(b: &mut Beschleuniger, n: usize, name: &str) -> f64 {
    let mut maxabw: f64 = 0.0;
    for _ in 0..n {
        if !b.stoss() { continue; }
        let ev = &b.ev;
        let mut s = V4::default();
        let (mut q3, mut b3, mut l) = (0, 0, [0i32; 3]);
        for t in ev.teile.iter().filter(|t| t.final_()) {
            s = s.plus(&t.p);
            q3 += t.q3;
            b3 += t.sorte.b3();
            let ll = t.sorte.lepton();
            for k in 0..3 { l[k] += ll[k]; }
        }
        let d = s.minus(&ev.anfang);
        let abw = d.e.abs().max(d.x.abs()).max(d.y.abs()).max(d.z.abs()) / ev.anfang.e;
        if abw > 1e-9 || q3 != ev.q3_anfang || b3 != ev.b3_anfang || l != [0, 0, 0] {
            panic!("{name}: Erhaltung verletzt: rel {abw:e}, Ladung {q3}/{}, Baryon {b3}/{}, Leptonen {l:?}; {}", ev.q3_anfang, ev.b3_anfang, ev.gleichung);
        }
        maxabw = maxabw.max(abw);
    }
    println!("{name}: {n} Ereignisse, groesste relative Abweichung {maxabw:e}");
    maxabw
}

// (4) Energie- und Impulserhaltung (< 1e-9 relativ), Ladung, Baryonen- und Leptonenzahlen in jedem Ereignis
#[test]
fn vier_erhaltung() {
    let mut b = Beschleuniger::neu(11);
    let faelle: [(u32, f64, bool, bool, &str); 16] = [
        (0, 0.0012, false, false, "e+e- 1,2 MeV"),
        (0, 0.78, false, false, "e+e- 0,78 GeV (ρ, ω)"),
        (0, 1.019461, false, false, "e+e- φ"),
        (0, 3.0969, false, false, "e+e- J/ψ"),
        (0, 3.6861, false, false, "e+e- ψ(2S)"),
        (0, 10.5794, false, false, "e+e- Υ(4S)"),
        (0, 29.0, false, false, "e+e- 29 GeV"),
        (0, 91.1876, false, false, "e+e- Z"),
        (0, 250.0, false, true, "e+e- 250 GeV angereichert"),
        (0, 500.0, false, true, "e+e- 500 GeV angereichert (tt̄)"),
        (0, 100.0, true, false, "e+e- fester Strahl 100 GeV"),
        (1, 13000.0, false, false, "pp 13 TeV"),
        (1, 13000.0, false, true, "pp 13 TeV angereichert"),
        (2, 1960.0, false, true, "pp̄ 1,96 TeV angereichert"),
        (2, 3.0, false, false, "pp̄ 3 GeV"),
        (1, 7000.0, true, false, "pp fester Strahl 7 TeV"),
    ];
    let mut groesste: f64 = 0.0;
    for (m, e, fest, anr, name) in faelle {
        b.einstellen(m, e, fest);
        b.anreichern = anr;
        let n = if m == 0 { 400 } else { 150 };
        groesste = groesste.max(pruefe_erhaltung(&mut b, n, name));
    }
    println!("insgesamt groesste Abweichung {groesste:e}");
}

// (5) Zerfallslaengen: K_S aus φ → K_S K_L; Mittel von L/(βγ) = cτ (±3 %), Verteilung exponentiell
#[test]
fn fuenf_zerfallslaenge() {
    let mut b = Beschleuniger::neu(5);
    b.einstellen(0, 1.019461, false);
    let ks = teilchen::finde("K_S").unwrap();
    let ctau = 299_792_458.0 * ks.lebensdauer;
    let mut x = Vec::new();
    let mut weg = Vec::new();
    while x.len() < 20000 {
        b.stoss();
        for t in &b.ev.teile {
            if t.sorte.key() == "K_S" && t.weg.is_finite() {
                let bg = t.p.p() / t.m;
                x.push(t.weg / (bg * ctau));
                weg.push(t.weg);
            }
        }
    }
    let n = x.len() as f64;
    let mittel = x.iter().sum::<f64>() / n;
    let ueber1 = x.iter().filter(|&&v| v > 1.0).count() as f64 / n;
    let ueber2 = x.iter().filter(|&&v| v > 2.0).count() as f64 / n;
    let mw = weg.iter().sum::<f64>() / n;
    println!("K_S: {} Stueck, <L/(βγcτ)> = {mittel:.4}, P(>1) = {ueber1:.4} (e⁻¹ = 0,3679), P(>2) = {ueber2:.4} (0,1353); mittlere Strecke {:.2} cm, cτ = {:.3} cm", x.len(), mw * 100.0, ctau * 100.0);
    assert!((mittel - 1.0).abs() < 0.03);
    assert!((ueber1 - (-1f64).exp()).abs() < 0.01);
    assert!((ueber2 - (-2f64).exp()).abs() < 0.01);
    // Myon fliegt raus, π⁰ zerfaellt sofort
    let pi0 = teilchen::finde("pi0").unwrap();
    assert!(299_792_458.0 * pi0.lebensdauer < 1e-7);
}

// (6) invariante Masse der Myonen aus Z-Zerfaellen (pp, 13 TeV) und am Z-Peak in e⁺e⁻
#[test]
fn sechs_z_masse() {
    let mut b = Beschleuniger::neu(7);
    b.einstellen(1, 13000.0, false);
    b.erzwungen = Some(Quelle::Zpp);
    let mut m = Vec::new();
    while m.len() < 600 {
        b.stoss();
        let z = &b.ev.teile[0];
        if z.sorte.key() != "Z" { continue; }
        let k: Vec<&Teil> = z.kinder.iter().map(|&i| &b.ev.teile[i as usize]).collect();
        if k.len() == 2 && k[0].sorte.key().starts_with("mu") {
            m.push(k[0].p.plus(&k[1].p).masse());
        }
    }
    m.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = m[m.len() / 2];
    println!("Z → μμ (pp 13 TeV): {} Paare, Median der invarianten Masse {median:.3} GeV", m.len());
    assert!((median / 91.19 - 1.0).abs() < 0.005);
    // e⁺e⁻ am Peak: die Myonen tragen genau √s
    b.einstellen(0, MZ, false);
    b.erzwungen = Some(Quelle::Ferm(1));
    for _ in 0..50 {
        b.stoss();
        let mu: Vec<&Teil> = b.ev.teile.iter().filter(|t| t.sorte.key().starts_with("mu") && t.mutter >= 0 && b.ev.teile[t.mutter as usize].virt).collect();
        assert_eq!(mu.len(), 2);
        assert!((mu[0].p.plus(&mu[1].p).masse() - MZ).abs() < 1e-9);
    }
    // Histogramm der Myonpaare hat sein Maximum beim Z
    b.einstellen(1, 13000.0, false);
    b.erzwungen = Some(Quelle::Zpp);
    b.leeren();
    for _ in 0..3000 { b.stoss(); }
    let (kmax, _) = b.hist[0].iter().enumerate().max_by_key(|x| *x.1).unwrap();
    let mitte = 10f64.powf(HIST_LO + (HIST_HI - HIST_LO) * (kmax as f64 + 0.5) / HIST_N as f64);
    println!("Histogramm μμ: Maximum bei {mitte:.1} GeV");
    assert!((mitte / 91.19 - 1.0).abs() < 0.04);
}

// (7) fester Strahl
#[test]
fn sieben_fester_strahl() {
    let w = sqrts_fest(7000.0, MP);
    println!("p (7 TeV) auf ruhendes p: √s = {w:.3} GeV; LHC-Collider: 14000 GeV");
    assert!((w - (2.0 * 7000.0 * MP + 2.0 * MP * MP).sqrt()).abs() < 1e-12);
    assert!((w - 114.6).abs() < 0.1);
    let e = energie_fest(14000.0, MP);
    println!("fuer √s = 14 TeV am festen Ziel: E = {:.4e} GeV", e);
    assert!((sqrts_fest(e, MP) / 14000.0 - 1.0).abs() < 1e-12);
    assert!((e / 1.0445e8 - 1.0).abs() < 1e-3);
    // e⁺ (1 GeV) auf ruhende Elektronen: √s ≈ 32 MeV
    assert!((sqrts_fest(1.0, ME) - 0.031_977).abs() < 1e-5);
    // Ereignis im Labor: Gesamtimpuls = Strahlimpuls
    let mut b = Beschleuniger::neu(9);
    let ww = b.einstellen(1, 7000.0, true);
    assert!((ww - w).abs() < 1e-9);
    b.stoss();
    let a = b.ev.anfang;
    println!("Laborsystem: E = {:.3} GeV, p_z = {:.3} GeV", a.e, a.z);
    assert!((a.e - (7000.0 + MP)).abs() < 1e-6 * a.e);
    assert!((a.z - (7000.0f64 * 7000.0 - MP * MP).sqrt()).abs() < 1e-6 * a.e);
}

// (8) R-Verhaeltnis: Stufen 2 (u, d, s), 10/3 (c), 11/3 (b), jeweils mal (1 + α_s/π)
#[test]
fn acht_r_stufen() {
    for &(w, soll, tol) in &[(2.5, 2.0 * (1.0 + alpha_s(2.5) / std::f64::consts::PI), 0.03), (6.0, 10.0 / 3.0 * (1.0 + alpha_s(6.0) / std::f64::consts::PI), 0.06), (35.0, 11.0 / 3.0 * (1.0 + alpha_s(35.0) / std::f64::consts::PI), 0.05)] {
        let r = r_verhaeltnis(w);
        println!("R({w} GeV) = {r:.3}, Quark-Modell {soll:.3}");
        assert!((r / soll - 1.0).abs() < tol);
    }
    // J/ψ-Spitze deutlich ueber dem Untergrund
    assert!(r_verhaeltnis(3.0969) > 50.0 * r_verhaeltnis(3.0));
}

// (9) gemessenes R aus Ereigniszahlen stimmt mit der Rechnung (Zaehlstatistik)
#[test]
fn neun_r_messung() {
    let mut b = Beschleuniger::neu(13);
    b.einstellen(0, 5.0, false);
    for _ in 0..6000 { b.stoss(); }
    let p = &b.r_punkte[0];
    let r = p.n_had as f64 / p.n_mumu as f64 * sigma_mumu(5.0) / sigma_punkt(5.0);
    let f = r * (1.0 / p.n_had as f64 + 1.0 / p.n_mumu as f64).sqrt();
    println!("R gemessen bei 5 GeV: {r:.3} ± {f:.3} (Rechnung {:.3}); {} Hadronen, {} μμ", r_verhaeltnis(5.0), p.n_had, p.n_mumu);
    assert!((r - r_verhaeltnis(5.0)).abs() < 3.5 * f);
}

// (10) σ_tot und σ_el am LHC
#[test]
fn zehn_pp_wirkungsquerschnitte() {
    // ATLAS: arXiv:1408.5778 (7 TeV), arXiv:2207.12246 (13 TeV).
    // 2 % Spielraum fuer den Fit, etwas mehr als die jeweilige Messunsicherheit.
    for (w, messwert) in [(7_000.0, 95.35), (13_000.0, 104.7)] {
        let total_mb = sigma_pp_tot(w, false) / 1e6; // nb → mb
        assert!(
            (total_mb / messwert - 1.0).abs() < 0.02,
            "σ_tot bei {w} GeV: {total_mb} mb, ATLAS: {messwert} mb"
        );
    }

    // ATLAS bei 7 TeV (arXiv:1408.5778): σ_el/σ_tot = 0,252 ± 0,004.
    // Die vereinfachte Interpolation darf um 1,5 Prozentpunkte abweichen.
    let anteil = elastisch_anteil(7_000.0);
    assert!((anteil - 0.252).abs() < 0.015, "σ_el/σ_tot bei 7 TeV: {anteil}");

    // TOTEM bei 13 TeV (arXiv:1712.06153): σ_el = 31,0 ± 1,7 mb.
    let elastisch_mb = sigma_pp_tot(13_000.0, false) / 1e6 * elastisch_anteil(13_000.0);
    assert!((elastisch_mb - 31.0).abs() < 1.7, "σ_el bei 13 TeV: {elastisch_mb} mb");
}

// (11) Unter 5 GeV bleibt der Fit konstant. Der Unterschied pp̄ − pp nimmt mit der Energie ab.
#[test]
fn elf_pp_und_antiprotonen() {
    for anti in [false, true] {
        let bei_fuenf = sigma_pp_tot(5.0, anti);
        assert_eq!(sigma_pp_tot(3.0, anti), bei_fuenf);
        assert_eq!(sigma_pp_tot(4.99, anti), bei_fuenf);
        assert_ne!(sigma_pp_tot(5.01, anti), bei_fuenf);
    }
    assert!(sigma_pp_tot(5.0, true) > sigma_pp_tot(5.0, false));
    let pp = sigma_pp_tot(13_000.0, false);
    let p_pbar = sigma_pp_tot(13_000.0, true);
    assert!((p_pbar / pp - 1.0).abs() < 0.001, "pp: {pp} nb, pp̄: {p_pbar} nb");
}
