// Datenwerkzeug: liest die IAEA-CSV und erzeugt kern/src/daten/nuklide_tabelle.rs
use std::fs;

fn f(s: &str) -> String {
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() => format!("{:?}", v),
        _ => "f64::NAN".to_string(),
    }
}
fn s(x: &str) -> String {
    format!("{:?}", x.trim())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ein = args.get(1).cloned().unwrap_or("daten/roh/ground_states.csv".into());
    let aus = args.get(2).cloned().unwrap_or("kern/src/daten/nuklide_tabelle.rs".into());
    let text = fs::read_to_string(&ein).expect("CSV nicht lesbar");
    let mut zeilen = text.lines();
    let kopf: Vec<&str> = zeilen.next().unwrap().split(',').collect();
    let idx = |n: &str| kopf.iter().position(|k| *k == n).unwrap_or_else(|| panic!("Spalte {} fehlt", n));
    let (iz, inn, isym, irad, iab, ijp) = (idx("z"), idx("n"), idx("symbol"), idx("radius"), idx("abundance"), idx("jp"));
    let (ihl, ihls) = (idx("half_life"), idx("half_life_sec"));
    let (d1, p1, d2, p2, d3, p3) = (idx("decay_1"), idx("decay_1_%"), idx("decay_2"), idx("decay_2_%"), idx("decay_3"), idx("decay_3_%"));
    let (iqb, iqa, iqec, isn, isp, ibi, ime) = (idx("qbm"), idx("qa"), idx("qec"), idx("sn"), idx("sp"), idx("binding"), idx("massexcess"));
    let mut zeilen_aus: Vec<(u32, u32, String)> = Vec::new();
    for z in zeilen {
        if z.trim().is_empty() { continue; }
        let c: Vec<&str> = z.split(',').collect();
        let zz: u32 = c[iz].trim().parse().unwrap();
        let nn: u32 = c[inn].trim().parse().unwrap();
        let hl = c[ihl].trim();
        let stabil = hl == "STABLE";
        let hls = if stabil { "f64::INFINITY".to_string() } else { f(c[ihls]) };
        let rec = format!(
            "RohNuklid{{z:{},n:{},symbol:{},radius:{},haeufigkeit:{},jp:{},hl:{},stabil:{},z1:{},p1:{},z2:{},p2:{},z3:{},p3:{},qbm:{},qa:{},qec:{},sn:{},sp:{},bindung:{},me:{}}}",
            zz, nn, s(c[isym]), f(c[irad]), f(c[iab]), s(c[ijp]), hls, stabil,
            s(c[d1]), f(c[p1]), s(c[d2]), f(c[p2]), s(c[d3]), f(c[p3]),
            f(c[iqb]), f(c[iqa]), f(c[iqec]), f(c[isn]), f(c[isp]), f(c[ibi]), f(c[ime])
        );
        zeilen_aus.push((zz, nn, rec));
    }
    zeilen_aus.sort_by_key(|t| (t.0, t.1));
    let mut o = String::new();
    o.push_str("// ERZEUGT von daten/werkzeug aus IAEA LiveChart (ground_states.csv). Nicht von Hand aendern.\n");
    o.push_str("use super::RohNuklid;\n");
    o.push_str(&format!("pub static NUKLIDE: [RohNuklid; {}] = [\n", zeilen_aus.len()));
    for (_, _, r) in &zeilen_aus { o.push_str("    "); o.push_str(r); o.push_str(",\n"); }
    o.push_str("];\n");
    fs::write(&aus, o).expect("Schreiben fehlgeschlagen");
    println!("{} Nuklide nach {} geschrieben", zeilen_aus.len(), aus);
}
