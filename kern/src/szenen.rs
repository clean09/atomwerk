//! Fertige Versuche, gefuehrte Schrittfolgen der Sternreaktionen und die Bindungsenergiekurve.
use crate::koerper::*;
use crate::nuklide::*;
use crate::teilchen;
use crate::typen::*;
use crate::welt::Welt;
use std::f64::consts::PI;

pub struct SzeneInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub typ: &'static str,
    pub beschreibung: &'static str,
}

pub fn liste() -> Vec<SzeneInfo> {
    vec![
        SzeneInfo { id: "dt_fusion", name: "D-T-Fusion", typ: "welt", beschreibung: "Ein Deuteron trifft auf ein ruhendes Triton: Compoundkern ⁵He*, dann fliegt ein Neutron mit 14 MeV davon (Q = 17,59 MeV)." },
        SzeneInfo { id: "pp_kette", name: "pp-Kette der Sonne", typ: "welt", beschreibung: "Heisses Protonengas: p+p→d (schwache WW, Darstellungstrick: Wahrscheinlichkeit stark angehoben), d+p→³He+γ, ³He+³He→⁴He+2p." },
        SzeneInfo { id: "triple_alpha", name: "Triple-Alpha-Prozess", typ: "welt", beschreibung: "Heisses Heliumgas: zwei Alphateilchen bilden kurzlebiges ⁸Be, ein drittes macht daraus ¹²C." },
        SzeneInfo { id: "cno", name: "CNO-Zyklus", typ: "welt", beschreibung: "Protonen auf Kohlenstoff, Stickstoff und Sauerstoff: Katalysezyklus, am Ende entsteht ⁴He (Darstellungstrick: Zerfallsuhr und Reaktionswahrscheinlichkeit angehoben)." },
        SzeneInfo { id: "kettenreaktion_u235", name: "Kettenreaktion ²³⁵U", typ: "welt", beschreibung: "Ein Neutron spaltet ²³⁵U, die Spaltneutronen treffen weitere Kerne." },
        SzeneInfo { id: "rutherford", name: "Rutherford-Streuung", typ: "welt", beschreibung: "Alphateilchen (5 MeV) fliegen an einem Goldkern vorbei, Ablenkung nach dem Coulomb-Gesetz." },
        SzeneInfo { id: "u238_kette", name: "Zerfallskette ²³⁸U", typ: "welt", beschreibung: "Ein ²³⁸U-Atom zerfaellt ueber alpha- und beta-Schritte bis zum stabilen ²⁰⁶Pb (Zerfallsuhr stark beschleunigt)." },
        SzeneInfo { id: "neutron_beta", name: "Betazerfall des Neutrons", typ: "welt", beschreibung: "n → p + W⁻* → p + e⁻ + ν̄ₑ, mit sichtbarem virtuellem W-Boson." },
        SzeneInfo { id: "paarbildung", name: "Paarbildung und Annihilation", typ: "welt", beschreibung: "Ein 4-MeV-Photon wird im Feld eines Bleikerns zum Paar e⁻e⁺; das Positron zerstrahlt mit Elektronen zu zwei Photonen (Magnetfeld kruemmt die Bahnen)." },
        SzeneInfo { id: "annihilation_pp", name: "Proton-Antiproton-Annihilation", typ: "welt", beschreibung: "p und p̄ zerstrahlen zu Pionen, diese zerfallen weiter (π→μν)." },
        SzeneInfo { id: "confinement", name: "Confinement im Proton", typ: "quark", beschreibung: "Ein Quark wird aus dem Proton gezogen: die Gluonensaite reisst, ein Quark-Antiquark-Paar entsteht, es bleibt ein Meson und ein Baryon." },
        SzeneInfo { id: "h_spektrum", name: "Wasserstoff-Spektrum", typ: "welt", beschreibung: "Heißes Wasserstoffgas leuchtet nur in bestimmten Farben: das Linienspektrum. Elektronen regen die Atome an, sie senden beim Zurückfallen Photonen aus (Lyman, Balmer). Darstellungstricks: Zeitraffer 2·10⁻¹¹ s je Schritt, Wirkradius 30 fm, Coulomb-Kräfte aus." },
        SzeneInfo { id: "absorption_h", name: "Absorption in Wasserstoff", typ: "welt", beschreibung: "Weißes Licht fällt durch Wasserstoffgas: Photonen, die genau zu einem Übergang passen (Lyman, durch die Wärme auch Balmer), werden verschluckt. Im Spektrum fehlen diese Farben. Lampe: Photonen per Schuss von links (γ, Energie in MeV)." },
        SzeneInfo { id: "franck_hertz", name: "Franck-Hertz-Versuch", typ: "welt", beschreibung: "Elektronen fliegen durch Quecksilberdampf. Ab 4,89 eV können sie ein Atom anregen und verlieren dann genau diese Energie; das Atom sendet UV-Licht (253,65 nm) aus. Weitere Elektronen per Schuss von links." },
        SzeneInfo { id: "natrium", name: "Natrium-Dampf", typ: "welt", beschreibung: "Warmer Natriumdampf leuchtet gelb: Elektronenstöße regen 3s → 3p an, die D-Linie (589 nm) kommt nach rund 16 ns zurück." },
        SzeneInfo { id: "roehre_ne", name: "Neonröhre", typ: "welt", beschreibung: "Gasentladung in Neon (Leuchtreklame): Die Röhrenspannung (60 V) beschleunigt Elektronen, sie regen Ne 2p⁵3s und 2p⁵3p an, ionisieren ab 21,56 eV, und die Atome senden die roten und orangen Linien (585–703 nm) aus; das 3s-Niveau strahlt VUV (74/74 nm) oder bleibt metastabil. Darstellungstricks: Spannung als Energiegewinn über die Kammerbreite, Zeitraffer, Wirkradius 30 fm, Elektroden schließen den Stromkreis, Coulomb-Kräfte aus." },
        SzeneInfo { id: "roehre_he", name: "Heliumröhre", typ: "welt", beschreibung: "Gasentladung in Helium (80 V): gelbe Linie 587,6 nm (3³D→2³P), rot 667,8 und 706,5 nm, grün-blau 501,6, 471,3 und 447,1 nm; 2³S und 2¹S bleiben metastabil, 2¹P strahlt 58,4 nm." },
        SzeneInfo { id: "roehre_ar", name: "Argonröhre", typ: "welt", beschreibung: "Gasentladung in Argon (50 V): Linien im Rot und Nahinfrarot (696,5 bis 811,5 nm) und blaue Linien (415,9; 420,1 nm); die Resonanzlinien 104,8 und 106,7 nm sind VUV." },
        SzeneInfo { id: "roehre_h", name: "Wasserstoffröhre", typ: "welt", beschreibung: "Gasentladung in atomarem Wasserstoff (60 V): Elektronenstöße regen an und ionisieren (13,6 eV); Balmer-Linien (H-α rot) und Lyman-Linien (UV). Nur Atome, keine Moleküle (Modell)." },
        SzeneInfo { id: "roehre_hg", name: "Quecksilberröhre", typ: "welt", beschreibung: "Gasentladung in Quecksilberdampf (30 V): überwiegend UV bei 253,65 nm (6³P₁) und 184,95 nm (6¹P₁), dazu die sichtbaren Linien 404,66 / 407,78 (violett), 435,83 (blau), 546,07 (grün), 576,96 und 579,07 nm (gelb) aus 7³S₁, 7¹S₀, 6¹D₂ und 6³D₂ (NIST); 6³P₀ und 6³P₂ bleiben metastabil; ab 10,44 eV Ionisation." },
        SzeneInfo { id: "roehre_na", name: "Natriumröhre", typ: "welt", beschreibung: "Gasentladung in Natriumdampf (20 V, wie die gelbe Straßenlampe): D-Linie 589 nm; ab 5,14 eV Ionisation." },
        SzeneInfo { id: "roehre_mix", name: "Neon-Argon-Röhre", typ: "welt", beschreibung: "Gasentladung in einer Neon-Argon-Mischung (60 V) wie in Leuchtreklamen: rote Neonlinien, dazu Argon. Die Penning-Ionisation Ne* (1s₅ 16,62 eV; 1s₃ 16,72 eV) + Ar → Ne + Ar⁺ + e⁻ ist modelliert (16,6 eV > 15,76 eV); das Elektron bekommt den Überschuss von rund 0,9 eV. Darstellungstrick: die Atome ruhen, der Stoß findet statt, wenn ein Metastabiles innerhalb des Wirkradius (30 fm) neben einem Argonatom entsteht." },
        SzeneInfo { id: "roehre_hene", name: "Helium-Neon-Röhre", typ: "welt", beschreibung: "Gasentladung wie im Helium-Neon-Laser (80 V, He : Ne etwa 10 : 1): Elektronen regen vor allem Helium in die metastabilen Niveaus 2³S (19,82 eV) und 2¹S (20,62 eV) an. Stößt ein solches Heliumatom an ein Neonatom, gibt es seine Energie fast verlustfrei ab: 2³S → Ne 2s₂ (19,78 eV), 2¹S → Ne 3s₂ (20,66 eV). Aus 3s₂ kommt die rote Laserlinie 632,8 nm, dazu 543,4 nm (grün) und weitere; aus 2s₂ Infrarot (1152 nm). Die Energielücke von 0,04 eV wird Bewegungsenergie; für 2¹S → 3s₂ fehlen 0,05 eV, die aus der Wärmebewegung kommen müssen. Darstellungstricks: die Atome tragen den Impuls eines Gases von 400 K, bewegen sich im Bild aber praktisch nicht; der Übertrag wirkt schon bei 80 fm Abstand (echte Metastabile wandern Mikrosekunden lang zum Partner); kein Spiegel, also keine Laserverstärkung, nur spontane Emission." },
        SzeneInfo { id: "leuchtstoff", name: "Leuchtstoffröhre (Quecksilber)", typ: "welt", beschreibung: "Quecksilberentladung wie im Kern einer Leuchtstofflampe (25 V, unter der Ionisationsschwelle): überwiegend UV bei 253,65 nm, dazu wenige sichtbare Hg-Linien (Modell). Der Leuchtstoff an der Wand, der das UV in sichtbares Licht umwandelt, folgt später in der Oberfläche." },
        SzeneInfo { id: "s_prozess", name: "Neutroneneinfang (s-Prozess)", typ: "welt", beschreibung: "Neutronen werden von ⁵⁶Fe eingefangen (n,γ). Danach Zerfallsuhr hochdrehen, um ⁵⁹Fe → ⁵⁹Co zu sehen." },
        SzeneInfo { id: "r_prozess", name: "Supernova: r-Prozess", typ: "welt", beschreibung: "Eisenkerne (⁵⁶Fe) in einem Schwarm schneller Neutronen: In der Kammer siehst du einzelne Einfänge (n,γ). Wie daraus in Sekunden Gold wird, rechnet das Netz der Spielwiese (alle Kerne von Fe bis Pu, Zeitraffer). Darstellungstrick: Die Kammer zeigt nur wenige Neutronen, im Stern sind es 10²⁰ bis 10³⁰ je cm³." },
        SzeneInfo { id: "radiokarbon", name: "Radiokarbon: ¹⁴N + n → ¹⁴C + p", typ: "welt", beschreibung: "Stickstoffatome der Luft und Neutronen aus der kosmischen Strahlung: ¹⁴N + n → ¹⁴C + p (Q = 0,626 MeV). Darstellungstrick: Die Neutronen fliegen mit 0,5 MeV statt abgebremst (thermisch), damit sie in der Kammer vorankommen. Das ¹⁴C zerfällt β⁻ mit T½ = 5700 a zurück zu ¹⁴N (Zerfallsuhr im Zeitraffer)." },
    ]
}

pub fn liste_json() -> String {
    jarr(&liste().iter().map(|s| format!("{{\"id\":{},\"name\":{},\"typ\":{},\"beschreibung\":{},\"gefuehrt\":{}}}", jstr(s.id), jstr(s.name), jstr(s.typ), jstr(s.beschreibung), fuehrung(s.id).is_some())).collect::<Vec<_>>())
}

fn kern(z: i32, n: i32) -> Art { Art::Kern { z, n } }

/// Szene laden. Rueckgabe: Typ der Szene ("welt" oder "quark") oder Fehler.
pub fn lade(w: &mut Welt, id: &str) -> Result<&'static str, String> {
    let seed = w.start;
    w.leeren();
    w.setze_startwert(seed);
    w.breite = 400.0;
    w.hoehe = 400.0;
    w.dt = 0.5;
    w.zerfall_s_pro_schritt = 0.0;
    w.verstaerkung = 1.0;
    w.b_feld = 0.0;
    w.thermisch = false;
    w.temperatur_kev = 0.0;
    w.kraefte = true;
    w.w_sichtbar = false;
    w.wand_fest = false;
    w.reflektor = false;
    w.spannung = 0.0;
    w.roehre = false;
    w.elektronen_soll = 0;
    let mut r = Zufall::neu(seed ^ 0xA70);
    match id {
        "dt_fusion" => {
            for i in 0..3 {
                let y = 150.0 + 50.0 * i as f64;
                w.fuege_hinzu(kern(1, 2), 220.0, y, 0.0, 0.0, 0.0, 0);
                w.schiesse(kern(1, 1), 180.0, y + 0.3, 0.0, 0.8, 0);
            }
        }
        "pp_kette" => {
            w.breite = 60.0; w.hoehe = 60.0; w.dt = 2.0; w.verstaerkung = 1e20; w.zerfall_s_pro_schritt = 1e-14;
            for _ in 0..16 { w.fuege_hinzu(kern(1, 0), r.gleich() * 60.0, r.gleich() * 60.0, 0.0, 0.0, 0.0, 0); }
            for _ in 0..3 { w.fuege_hinzu(kern(1, 1), r.gleich() * 60.0, r.gleich() * 60.0, 0.0, 0.0, 0.0, 0); }
            w.setze_temperatur(100.0);
        }
        "triple_alpha" => {
            w.breite = 60.0; w.hoehe = 60.0; w.dt = 2.0; w.verstaerkung = 1e3;
            for _ in 0..14 { w.fuege_hinzu(kern(2, 2), r.gleich() * 60.0, r.gleich() * 60.0, 0.0, 0.0, 0.0, 0); }
            w.setze_temperatur(300.0);
        }
        "cno" => {
            w.breite = 90.0; w.hoehe = 90.0; w.dt = 2.0; w.verstaerkung = 20.0; w.zerfall_s_pro_schritt = 100.0;
            for _ in 0..3 { w.fuege_hinzu(kern(6, 6), r.gleich() * 90.0, r.gleich() * 90.0, 0.0, 0.0, 0.0, 0); }
            for _ in 0..14 { w.fuege_hinzu(kern(1, 0), r.gleich() * 90.0, r.gleich() * 90.0, 0.0, 0.0, 0.0, 0); }
            w.setze_temperatur(600.0);
        }
        "kettenreaktion_u235" => {
            w.breite = 150.0; w.hoehe = 150.0; w.dt = 2.0; w.zerfall_s_pro_schritt = 1e-13;
            for i in 0..5 { for j in 0..5 {
                w.fuege_hinzu(kern(92, 143), 15.0 + 30.0 * i as f64 + 6.0 * r.gleich(), 15.0 + 30.0 * j as f64 + 6.0 * r.gleich(), 0.0, 0.0, 0.0, 92);
            } }
            w.schiesse(kern(0, 1), -20.0, 75.0 + 3.0, 0.0, 1.0, 0);
        }
        "rutherford" => {
            w.breite = 600.0; w.hoehe = 600.0; w.dt = 2.0;
            w.fuege_hinzu(kern(79, 118), 300.0, 300.0, 0.0, 0.0, 0.0, 0);
            for (i, b) in [-60.0, -35.0, -18.0, 10.0, 28.0, 55.0].iter().enumerate() {
                w.schiesse(kern(2, 2), 20.0 - 40.0 * i as f64, 300.0 + b, 0.0, 5.0, 0);
            }
        }
        "u238_kette" => {
            w.dt = 2.0; w.zerfall_s_pro_schritt = 3e14;
            w.fuege_hinzu(kern(92, 146), 200.0, 200.0, 0.0, 0.0, 0.0, 92);
        }
        "neutron_beta" => {
            w.zerfall_s_pro_schritt = 100.0; w.w_sichtbar = true;
            for i in 0..3 { w.fuege_hinzu(kern(0, 1), 100.0 + 100.0 * i as f64, 200.0, 0.0, 0.0, 0.0, 0); }
        }
        "paarbildung" => {
            w.dt = 0.25; w.b_feld = 0.05;
            w.fuege_hinzu(kern(82, 126), 200.0, 200.0, 0.0, 0.0, 0.0, 82);
            let e = Art::aus_key("e-");
            for (x, y) in [(215.0, 225.0), (240.0, 190.0), (180.0, 235.0), (260.0, 215.0)] { w.fuege_hinzu(e, x, y, 0.0, 0.0, 0.0, 0); }
            w.schiesse(Art::aus_key("gamma"), 20.0, 201.0, 0.0, 4.0, 0);
        }
        "annihilation_pp" => {
            w.zerfall_s_pro_schritt = 3e-9; w.dt = 0.25;
            w.schiesse(kern(1, 0), 150.0, 200.0, 0.0, 5.0, 0);
            w.schiesse(Art::aus_key("p~"), 250.0, 200.5, PI, 5.0, 0);
        }
        "r_prozess" => {
            // Darstellungstrick: wenige Neutronen statt 10^24 cm^-3, Zeitraffer der Zerfallsuhr (das Netz rechnet die echte Dichte)
            w.breite = 220.0; w.hoehe = 220.0; w.dt = 2.0; w.zerfall_s_pro_schritt = 1e-12; w.wand_fest = true;
            for i in 0..4 { for j in 0..4 { w.fuege_hinzu(kern(26, 30), 35.0 + 50.0 * i as f64 + 6.0 * r.gleich(), 35.0 + 50.0 * j as f64 + 6.0 * r.gleich(), 0.0, 0.0, 0.0, 26); } }
            for _ in 0..24 {
                let (x, y, phi) = (220.0 * r.gleich(), 220.0 * r.gleich(), std::f64::consts::TAU * r.gleich());
                w.schiesse(kern(0, 1), x, y, phi, 0.5, 0);
            }
        }
        "radiokarbon" => {
            // Luftstickstoff als Atome, langsame Neutronen (kosmische Strahlung, abgebremst). Zerfallsuhr erst klein (sonst zerfallen die
            // freien Neutronen, T½ = 10 min), die Spielwiese dreht sie fuer den C-14-Zerfall hoch.
            w.breite = 200.0; w.hoehe = 200.0; w.dt = 2.0; w.zerfall_s_pro_schritt = 1e-9; w.wand_fest = true;
            for i in 0..4 { for j in 0..4 { w.fuege_hinzu(kern(7, 7), 30.0 + 46.0 * i as f64 + 5.0 * r.gleich(), 30.0 + 46.0 * j as f64 + 5.0 * r.gleich(), 0.0, 0.0, 0.0, 7); } }
            // Darstellungstrick: 0,5 MeV statt thermisch (sonst kriechen sie), auf die Reihen gezielt
            let ys: Vec<f64> = w.koerper.iter().filter(|k| k.art == kern(7, 7)).map(|k| k.y).collect();
            for (j, y) in ys.iter().step_by(2).enumerate() { w.schiesse(kern(0, 1), -10.0 - 25.0 * j as f64, *y, 0.0, 0.5, 0); }
        }
        "s_prozess" => {
            w.breite = 150.0; w.hoehe = 150.0; w.dt = 2.0; w.zerfall_s_pro_schritt = 1e-13;
            for i in 0..4 { for j in 0..3 { w.fuege_hinzu(kern(26, 30), 20.0 + 35.0 * i as f64, 25.0 + 40.0 * j as f64, 0.0, 0.0, 0.0, 26); } }
            for j in 0..6 { w.schiesse(kern(0, 1), -10.0 - 10.0 * j as f64, 20.0 + 20.0 * j as f64, 0.0, 0.2, 0); }
        }
        "h_spektrum" => {
            // Darstellungstricks: Coulomb-Kraefte aus (Elektronen wuerden sich in 300 fm sonst wegsprengen), Zeitraffer, Wirkradius 30 fm
            w.breite = 300.0; w.hoehe = 300.0; w.dt = 20.0; w.zerfall_s_pro_schritt = 2e-11; w.kraefte = false; w.wand_fest = true;
            for _ in 0..20 { w.fuege_hinzu(kern(1, 0), r.gleich() * 300.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 1); }
            for _ in 0..10 { w.fuege_hinzu(Art::aus_key("e-"), r.gleich() * 300.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 0); }
            w.setze_temperatur(0.010); // kT = 10 eV
        }
        "absorption_h" => {
            w.breite = 300.0; w.hoehe = 300.0; w.dt = 10.0; w.zerfall_s_pro_schritt = 2e-12; w.kraefte = false; w.wand_fest = true;
            for i in 0..40 {
                let id = w.fuege_hinzu(kern(1, 0), r.gleich() * 300.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 1);
                if i < 8 { w.setze_atomstufe(id, 2); } // etwas Waerme: einige Atome starten in n = 2 (Balmer-Absorption)
            }
            for _ in 0..8 { w.fuege_hinzu(Art::aus_key("e-"), r.gleich() * 300.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 0); }
            w.setze_temperatur(0.008); // kT = 8 eV: Elektronenstoesse halten n = 2 besetzt
        }
        "franck_hertz" => {
            w.breite = 300.0; w.hoehe = 300.0; w.dt = 20.0; w.zerfall_s_pro_schritt = 1e-9; w.kraefte = false; w.wand_fest = true;
            for _ in 0..16 { w.fuege_hinzu(kern(80, 122), 20.0 + r.gleich() * 260.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 80); }
            for (i, e_ev) in [5.5, 7.0, 8.5, 10.0, 12.0].iter().enumerate() {
                w.schiesse(Art::aus_key("e-"), 1.0, 40.0 + 55.0 * i as f64, 0.0, e_ev * 1e-6, 0);
            }
        }
        "natrium" => {
            w.breite = 300.0; w.hoehe = 300.0; w.dt = 10.0; w.zerfall_s_pro_schritt = 1e-10; w.kraefte = false; w.wand_fest = true;
            for _ in 0..20 { w.fuege_hinzu(kern(11, 12), r.gleich() * 300.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 11); }
            for _ in 0..8 { w.fuege_hinzu(Art::aus_key("e-"), r.gleich() * 300.0, r.gleich() * 300.0, 0.0, 0.0, 0.0, 0); }
            w.setze_temperatur(0.004); // kT = 4 eV
        }
        "roehre_ne" => roehre(w, &mut r, &[(10, 10, 10, 36)], 60.0, 12),
        "roehre_he" => roehre(w, &mut r, &[(2, 2, 2, 36)], 80.0, 12),
        "roehre_ar" => roehre(w, &mut r, &[(18, 22, 18, 36)], 50.0, 12),
        "roehre_h" => roehre(w, &mut r, &[(1, 0, 1, 36)], 60.0, 12),
        "roehre_hg" => roehre(w, &mut r, &[(80, 122, 80, 32)], 30.0, 12),
        "roehre_na" => roehre(w, &mut r, &[(11, 12, 11, 32)], 20.0, 12),
        "roehre_mix" => roehre(w, &mut r, &[(10, 10, 10, 32), (18, 22, 18, 16)], 60.0, 12),
        // He : Ne = 60 : 6 (echter Laser 5:1 bis 10:1); Gastemperatur 400 K (typisch fuer die Entladung, Modell)
        "roehre_hene" => { roehre(w, &mut r, &[(2, 2, 2, 60), (10, 10, 10, 6)], 80.0, 12); waermebewegung(w, &mut r, 400.0); }
        "leuchtstoff" => roehre(w, &mut r, &[(80, 122, 80, 32)], 25.0, 12),
        "confinement" => { w.referenz_neu(); return Ok("quark"); }
        _ => return Err(format!("Szene '{}' unbekannt", id)),
    }
    w.referenz_neu();
    Ok("welt")
}

/// Gasentladungsroehre aufbauen. `gase` = (Z, N, Elektronen, Anzahl). Darstellungstricks: Coulomb-Kraefte zwischen den Teilchen aus
/// (Elektronen wuerden sich in der winzigen Kammer sonst wegsprengen), Spannung als Energiegewinn e*U ueber die Kammerbreite, Zeitraffer
/// (Zerfallsuhr 1e-9 s je Schritt), Wirkradius 30 fm, Elektroden schliessen den Stromkreis (siehe `Welt::elektroden`).
fn roehre(w: &mut Welt, r: &mut Zufall, gase: &[(i32, i32, i32, usize)], volt: f64, n_el: usize) {
    w.breite = 600.0; w.hoehe = 200.0; w.dt = 40.0; w.zerfall_s_pro_schritt = 1e-9;
    w.kraefte = false; w.wand_fest = true;
    for &(z, n, ne, anzahl) in gase {
        for _ in 0..anzahl { w.fuege_hinzu(kern(z, n), 30.0 + r.gleich() * 540.0, r.gleich() * 200.0, 0.0, 0.0, 0.0, ne); }
    }
    for _ in 0..n_el { w.fuege_hinzu(Art::aus_key("e-"), r.gleich() * 200.0, r.gleich() * 200.0, 0.0, 0.0, 0.0, 0); }
    w.spannung = volt;
    w.setze_roehre(true);
}

/// Atome bekommen den Impuls eines Gases der Temperatur `kelvin` (2D-Maxwell, je Richtung Normalverteilung mit Breite sqrt(m kT)).
/// Darstellungstrick: Bei dieser Geschwindigkeit (v/c ~ 1e-6) bewegen sie sich im Bild praktisch nicht, die Energie zaehlt aber im Stoss.
/// Boltzmann-Konstante 8,617333e-5 eV/K (CODATA 2018, exakt).
fn waermebewegung(w: &mut Welt, r: &mut Zufall, kelvin: f64) {
    let kt = 8.617_333_262e-5 * kelvin * 1e-6; // MeV
    for k in w.koerper.iter_mut() {
        if !k.art.ist_kern() { continue; }
        let s = (k.masse() * kt).sqrt();
        k.px = s * r.normal();
        k.py = s * r.normal();
    }
}

// ---------------- gefuehrte Schrittfolgen ----------------
struct Schritt {
    titel: &'static str,
    ein: Vec<(i32, i32)>,
    aus: Vec<(i32, i32)>,
    extra_ein: &'static str,
    extra_aus: &'static str,
    /// Leptonenmassen, die von der Atommassendifferenz abzuziehen sind (in m_e)
    korr_me: f64,
    erklaerung: &'static str,
}

fn fuehrung_schritte(id: &str) -> Option<(&'static str, &'static str, Vec<Schritt>)> {
    let st = |titel, ein: &[(i32, i32)], aus: &[(i32, i32)], extra_ein, extra_aus, korr, erk| Schritt { titel, ein: ein.to_vec(), aus: aus.to_vec(), extra_ein, extra_aus, korr_me: korr, erklaerung: erk };
    match id {
        "pp_kette" => Some(("pp-Kette (Sonne)", "Vier Protonen werden ueber drei Schritte zu einem Heliumkern; dabei werden rund 26,7 MeV frei. Die Sonne setzt so etwa 600 Millionen Tonnen Wasserstoff pro Sekunde um.", vec![
            st("Schritt 1: Proton + Proton", &[(1, 0), (1, 0)], &[(1, 1)], "", "e⁺ + νₑ", 2.0, "Zwei Protonen muessen die Coulomb-Abstossung ueberwinden (Tunneleffekt). Dann wandelt die schwache Wechselwirkung ein Proton in ein Neutron um: es entsteht ein Deuteron, ein Positron und ein Neutrino. Dieser Schritt ist extrem selten und bremst die ganze Kette."),
            st("Schritt 2: Positron-Annihilation", &[], &[], "e⁺ + e⁻", "γ + γ", -1.0, "Das Positron trifft auf ein Elektron des Plasmas. Beide zerstrahlen zu zwei Photonen, ihre Ruheenergie 2·0,511 MeV wird frei."),
            st("Schritt 3: Deuteron + Proton", &[(1, 1), (1, 0)], &[(2, 1)], "", "γ", 0.0, "Das Deuteron faengt ein weiteres Proton ein. Es entsteht ³He, der Ueberschuss wird als Gamma-Quant abgegeben. Dieser starke Prozess laeuft in Sekunden ab."),
            st("Schritt 4: ³He + ³He", &[(2, 1), (2, 1)], &[(2, 2), (1, 0), (1, 0)], "", "", 0.0, "Zwei ³He-Kerne verschmelzen zu ⁴He und setzen zwei Protonen wieder frei. Die beiden Protonen stehen fuer die naechste Runde bereit."),
            st("Gesamtbilanz", &[(1, 0), (1, 0), (1, 0), (1, 0)], &[(2, 2)], "", "2 νₑ", 0.0, "Netto werden vier Protonen zu einem ⁴He-Kern. Der Massenunterschied (etwa 0,7 %) wird nach E = Δm·c² frei; rund 2 % davon tragen die Neutrinos davon. Der Wert 26,73 MeV schliesst die Annihilation der beiden Positronen ein."),
        ])),
        "cno" => Some(("CNO-Zyklus", "In massereicheren Sternen verbrennt der Wasserstoff ueber einen Zyklus, in dem Kohlenstoff nur als Katalysator dient. Netto entsteht wieder ein ⁴He aus vier Protonen.", vec![
            st("Schritt 1: ¹²C + p", &[(6, 6), (1, 0)], &[(7, 6)], "", "γ", 0.0, "Ein Proton wird von ¹²C eingefangen; das Gamma-Quant traegt die Bindungsenergie fort."),
            st("Schritt 2: ¹³N zerfaellt", &[(7, 6)], &[(6, 7)], "", "e⁺ + νₑ", 2.0, "¹³N hat zu viele Protonen und zerfaellt per β⁺ mit etwa 10 Minuten Halbwertszeit in ¹³C."),
            st("Schritt 3: ¹³C + p", &[(6, 7), (1, 0)], &[(7, 7)], "", "γ", 0.0, "Ein weiteres Proton wird eingefangen, es entsteht stabiler ¹⁴N."),
            st("Schritt 4: ¹⁴N + p", &[(7, 7), (1, 0)], &[(8, 7)], "", "γ", 0.0, "Dieser Einfang ist der langsamste Schritt des Zyklus und bestimmt dessen Tempo, weil die Coulomb-Barriere hier hoeher ist."),
            st("Schritt 5: ¹⁵O zerfaellt", &[(8, 7)], &[(7, 8)], "", "e⁺ + νₑ", 2.0, "¹⁵O zerfaellt mit rund 2 Minuten Halbwertszeit per β⁺ zu ¹⁵N."),
            st("Schritt 6: ¹⁵N + p", &[(7, 8), (1, 0)], &[(6, 6), (2, 2)], "", "", 0.0, "Der Kreis schliesst sich: ¹⁵N + p ergibt ¹²C und ein Alphateilchen. Der Kohlenstoff steht wieder als Katalysator zur Verfuegung."),
        ])),
        "triple_alpha" => Some(("Triple-Alpha-Prozess", "In roten Riesen verschmelzen drei Heliumkerne zu Kohlenstoff. Es gibt keinen stabilen Kern mit Massenzahl 5 oder 8, deshalb muessen drei Teilchen praktisch gleichzeitig zusammentreffen.", vec![
            st("Schritt 1: ⁴He + ⁴He", &[(2, 2), (2, 2)], &[(4, 4)], "", "", 0.0, "Zwei Alphateilchen bilden ⁸Be. Dieser Kern liegt etwa 0,09 MeV ueber der Zerfallsschwelle und zerfaellt nach rund 10⁻¹⁶ s wieder (negatives Q)."),
            st("Schritt 2: ⁸Be + ⁴He", &[(4, 4), (2, 2)], &[(6, 6)], "", "γ", 0.0, "Trifft in dieser kurzen Zeit ein drittes Alphateilchen den ⁸Be-Kern, entsteht ein angeregter ¹²C-Kern (Hoyle-Zustand bei 7,65 MeV). Diese Resonanz macht den Prozess ueberhaupt erst effizient."),
            st("Schritt 3: Abregung zu ¹²C", &[], &[], "¹²C*", "¹²C + γ", 0.0, "Der angeregte Kohlenstoffkern gibt seine Energie als Gamma-Quanten ab und wird stabil. Gesamt werden 7,275 MeV frei."),
            st("Gesamtbilanz", &[(2, 2), (2, 2), (2, 2)], &[(6, 6)], "", "", 0.0, "3 ⁴He → ¹²C + 7,275 MeV."),
        ])),
        _ => None,
    }
}

pub fn fuehrung(id: &str) -> Option<String> {
    let (titel, einleitung, schritte) = fuehrung_schritte(id)?;
    let teile: Vec<String> = schritte.iter().enumerate().map(|(i, s)| {
        let ein_n: Vec<String> = s.ein.iter().map(|k| kurzname(k.0, k.1)).collect();
        let aus_n: Vec<String> = s.aus.iter().map(|k| kurzname(k.0, k.1)).collect();
        let mut l: Vec<String> = ein_n.clone();
        if !s.extra_ein.is_empty() { l.push(s.extra_ein.to_string()); }
        let mut r: Vec<String> = aus_n.clone();
        if !s.extra_aus.is_empty() { r.push(s.extra_aus.to_string()); }
        let q = if s.ein.is_empty() { 2.0 * M_E } else {
            let min: f64 = s.ein.iter().map(|k| atommasse(k.0, k.1).0).sum();
            let mout: f64 = s.aus.iter().map(|k| atommasse(k.0, k.1).0).sum();
            min - mout - s.korr_me * M_E
        };
        let q = if id == "triple_alpha" && i == 2 { 7.654 } else { q };
        format!("{{\"schritt\":{},\"titel\":{},\"teilchen_ein\":{},\"teilchen_aus\":{},\"reaktion\":{},\"q_mev\":{},\"herkunft\":{},\"erklaerung\":{}}}",
            i + 1, jstr(s.titel), jarr(&l.iter().map(|x| jstr(x)).collect::<Vec<_>>()), jarr(&r.iter().map(|x| jstr(x)).collect::<Vec<_>>()),
            jstr(&format!("{} → {} + {} MeV", l.join(" + "), r.join(" + "), dez(q, 2))), jnum(q),
            Herkunft::Gemessen.json(), jstr(s.erklaerung))
    }).collect();
    let _ = teilchen::katalog;
    Some(format!("{{\"id\":{},\"titel\":{},\"einleitung\":{},\"schritte\":{},\"hinweis\":{}}}", jstr(id), jstr(titel), jstr(einleitung), jarr(&teile),
        jstr("Q-Werte aus gemessenen Atommassen (IAEA); Positron-Annihilation und Neutrinoenergie sind je nach Schritt mit eingerechnet bzw. nicht (siehe Gesamtbilanz).")))
}
pub fn fuehrung_json(id: &str) -> String {
    fuehrung(id).unwrap_or_else(|| "{\"fehler\":\"keine gefuehrte Schrittfolge fuer diese Szene\"}".to_string())
}

/// Bindungsenergie pro Nukleon gegen Massenzahl: stabilster Kern (hoechstes B/A) je A, nur gemessene Massen
pub fn bindungskurve() -> Vec<(i32, i32, i32, f64)> {
    let mut best: std::collections::BTreeMap<i32, (i32, i32, f64)> = std::collections::BTreeMap::new();
    for r in alle() {
        let (z, n) = (r.z as i32, r.n as i32);
        let a = z + n;
        if a < 1 || !r.me.is_finite() { continue; }
        let ba = gesamtbindung(z, n) / a as f64;
        let e = best.entry(a).or_insert((z, n, f64::NEG_INFINITY));
        if ba > e.2 { *e = (z, n, ba); }
    }
    best.into_iter().map(|(a, (z, n, b))| (a, z, n, b)).collect()
}
pub fn bindungskurve_json() -> String {
    let k = bindungskurve();
    let maxi = k.iter().max_by(|a, b| a.3.partial_cmp(&b.3).unwrap()).cloned().unwrap_or((0, 0, 0, 0.0));
    let punkte: Vec<String> = k.iter().map(|(a, z, n, b)| format!("[{},{},{},{:.4},{}]", a, z, n, b, jstr(&format!("{}{}", hoch(*a as i64), symbol(*z))))).collect();
    format!("{{\"spalten\":[\"A\",\"Z\",\"N\",\"B_je_Nukleon_MeV\",\"Name\"],\"punkte\":[{}],\"maximum\":{{\"A\":{},\"Z\":{},\"N\":{},\"B_je_Nukleon_MeV\":{:.4},\"name\":{}}},\"herkunft\":{},\"erklaerung\":{}}}",
        punkte.join(","), maxi.0, maxi.1, maxi.2, maxi.3, jstr(&format!("{}{}", hoch(maxi.0 as i64), symbol(maxi.1))), Herkunft::Gemessen.json(),
        jstr("Leichte Kerne setzen bei Fusion Energie frei, schwere bei Spaltung: Das Maximum der Kurve liegt bei Nickel-62 und Eisen-56. Gezeigt ist je Massenzahl der am staerksten gebundene bekannte Kern; Kurve aus gemessenen Massen."))
}
