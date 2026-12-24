# Atomwerk: Schnittstelle

Zwei Ebenen: die C-ABI in `wasm/src/lib.rs` (Funktionen `aw_*`) und die JS-Bruecke `web/js/kern.js` (Klasse `Atomwerk`, Laden mit `ladeKern()`).
Einheiten: Energie und Masse in MeV, Laengen in fm, Bewegungszeit in fm/c (1 fm/c = 3,336e-24 s), Zerfallszeit in s, Ladung in Elementarladungen.
Jede Zahl mit Herkunft traegt ein Feld `herkunft`: `{"art":"Gemessen"}`, `{"art":"Gesetz"}` oder `{"art":"Modell","name":"..."}`.

## Koerperarten
`[z, n]` = Kern (Proton [1,0], Neutron [0,1], 14C [6,8]) oder Katalogschluessel als Text (`"e-"`, `"e+"`, `"gamma"`, `"nu_e~"`, `"pi+"`, `"K+"`, `"Lambda"`, `"mu-"`, `"W+"`, `"H"` ...; Antiteilchen mit `~` bzw. Ladungszeichen, siehe `katalog()`).

## Geteilter Speicher (zeichnen ohne Kopieren)
`exportiere()` -> `{anzahl, ints, floats}` (Views in den WASM-Speicher; nach jedem `schritt()` neu holen).
- `ints`, 8 je Koerper: `id, art (1 Kern, 0 Teilchen), z, n, teilchenId (-1 bei Kern), ladung (Drittel e), elektronen, flags (bit0 virtuell, bit1 kernangeregt, Bits 8-15 = atomare Anregungsstufe `atom_n`)`
- `floats`, 8 je Koerper: `x, y, vx, vy (in c), radius (fm), anregung (MeV), masse (MeV), energie (MeV)`

## Funktionen in kern.js (Signaturen)
```
ladeKern(url?) -> Promise<Atomwerk>
neu(startwert=1) | startwert(s) | schritt(n=1) | leeren() | zeitfaktoren(dtFm, zerfallSProSchritt)
exportiere() -> {anzahl, ints, floats}
hinzu(art, x, y, {px, py, anregung, elektronen}) -> id
schiesse(art, x, y, winkel, ekin_MeV, elektronen=0) -> id
entferne(id) | bewege(id, x, y) | temperatur(keV) | magnetfeld(b) | kammer(breite, hoehe)
verstaerkung(v) | wSichtbar(bool) | kraefte(bool) | schaltProzess(name, an)
ereignisse() | bilanz() | katalog() | nuklid(z, n) | karte() | vorschau(a, b, ecm)
huelle(z, n, elektronen=z) | orbital(z, n, l, m, anzahl=5000, startwert=1)
prozesse() | szenen() | ladeSzene(id) | fuehrung(id) | bindungskurve() | kettenreaktion()
quarkNeu(hadronKey='p') | quarkGluon() | quarkZiehe(index, dx=0.05) | quark()
```
Die C-ABI-Namen sind `aw_<name>` (siehe `wasm/src/lib.rs`); Text geht ueber `aw_eingabe(len)` hinein und kommt ueber `aw_ausgabe_ptr()` mit der zurueckgegebenen Laenge heraus.

## Befehle
- **Zeit**: `zeitfaktoren(dtFm, zerfallSProSchritt)`. Die Zerfallsuhr laeuft je Schritt um `zerfallSProSchritt + dtFm*3,336e-24 s`. Bereich der Beschleunigung 0 bis 1e18 s je Schritt (UI: 1e-22 s bis 1e17 s je Sekunde Bildzeit).
- `temperatur(keV)`: Maxwell-Boltzmann-Impulse (2D), Wand reflektiert. 0 = aus (offene Kammer: Koerper ausserhalb des Doppelten der Kammer verlassen sie und zaehlen in der Bilanz als entwichen).
- `magnetfeld(b)` in MeV/(e fm) (1 T = 3e-13).
- `verstaerkung(v)`: Darstellungstrick, multipliziert Reaktionswahrscheinlichkeiten (1 = echt).
- `wSichtbar(true)`: Betazerfaelle laufen ueber ein virtuelles W-Boson als eigenen Koerper (flags bit0), das im naechsten Schritt zerfaellt.

## Abfragen (JSON)
- `ereignisse()`: Liste seit dem letzten Abruf. Je Eintrag: `nr, zeit_bewegung_fm, zeit_zerfall_s, art, prozess, eingaenge[{id,name}], ausgaenge[{id,name}], q (MeV), x, y, austausch, herkunft, gleichung` (z. B. `"²H + ³H → ⁵He* + 16,85 MeV"`).
- `katalog()`: alle Teilchen mit `symbol, name, masse, ladung, spin, baryonenzahl, lepton[3], farbe, generation, lebensdauer, klasse, quarks, zerfaelle[{anteil,produkte,kraft}], herkunft`.
- `nuklid(z,n)`: Steckbrief (Masse, Radius, Bindungsenergie, Sn/Sp/Salpha, Halbwertszeit, Zerfaelle mit Q, jeweils mit Herkunft).
- `karte()`: ganze Nuklidkarte: `[z, n, log10(T1/2/s) (99 stabil, -99 unbekannt), Hauptzerfall, stabil]`.
- `vorschau(a, b, ecm)`: Kanaele fuer ein Paar bei Energie `ecm`: `gleichung, produkte, q, barriere, tunnelwahrscheinlichkeit, wirkungsquerschnitt_fm2, anteil, herkunft, hinweis`.
- `huelle(z,n,ne)`: Konfiguration, Ionisierungsenergien, Linien (Wellenlaenge im Vakuum und in Luft). `orbital(...)`: Punktwolke in pm.
- `quark*`: Innenleben eines Hadrons (eigener Zustand): Quarks mit Farbe, Saitenenergie, Fragmente, Protokoll.
- `bilanz()`: Ladung, Baryonenzahl, Leptonenzahlen (Ist/Soll), Energie (Ist/Soll/Abweichung), Impuls, entwichene Teilchen. Das Soll wird bei `hinzu`, `entferne`, `bewege` und `temperatur` nachgefuehrt.
- `szenen()` / `ladeSzene(id)`: fertige Versuche. `fuehrung(id)` (`pp_kette`, `cno`, `triple_alpha`): Schrittfolge mit Teilchen, Reaktion, Q und Erklaerung. `bindungskurve()`: stabilster Kern je Massenzahl.
- `kettenreaktion()`: Vermehrungsfaktor k = Spaltneutronen der naechsten Generation / Neutronen dieser Generation (je Generation, zuletzt vollstaendig, gesamt, Bewertung unter-/ueber-/kritisch).

## Hinweise
- Die Instanz ist global; nach WASM-Speicherwachstum ungueltige Views nicht weiterverwenden.
- Alle Antworten sind UTF-8-JSON.

## Licht (Nachtrag 2026-12-10)
- `aw_detektor() -> u32` (Laenge, JSON im Ausgabepuffer wie `aw_ereignisse`): Liste der Photonen, die die Kammer seit dem letzten Abruf verlassen haben, Puffer wird geleert (max. 4096). Eintrag: `{"e": MeV, "e_ev", "lambda_nm", "x", "y" (Austrittsort am Kammerrand, fm), "richtung" (rad), "zeit_zerfall_s"}`.
- `aw_atomstufe(id, stufe) -> i32`: Atom in atomare Anregungsstufe setzen (0 = Grundzustand; H-artig n = 2..6; Na 1 = 3p; Hg 1..8 (siehe unten); Ne 1..14, He 1..12, Ar 1..13, siehe Abschnitt Gasentladung). 1 bei Erfolg.
- Ereignis-Prozesse: `absorption`, `emission` (q = Photonenenergie in MeV), `stossanregung`.
- Photon der Energie E (eV) schiessen: `aw_schiesse(1, id("gamma"), 0, x, y, winkel, E*1e-6, 0)`; Elektron: `aw_schiesse(1, id("e-"), 0, x, y, winkel, E_kin*1e-6, 0)` (E_kin in eV).

## Gasentladung (Nachtrag 2026-12-10)
- `aw_feld(spannung_volt: f64)`: Roehrenspannung zwischen Kathode (linke Wand, x = 0) und Anode (rechte Wand, x = Kammerbreite); positiv = Anode positiv. Ein Wert ungleich 0 schaltet die Elektroden ein. Wirkt auf alle geladenen Koerper als homogenes Feld; ein Elektron gewinnt ueber die ganze Breite e*U (Darstellungstrick: die Kammer ist nur Hunderte fm breit).
- `aw_roehre(an: i32)`: Elektroden der Roehre ein/aus (Szenen `roehre_*` haben sie an). Beim Einschalten gilt die jetzige Zahl freier Elektronen als Stromkreis-Soll.
- `aw_zustand()` hat zusaetzlich: `"spannung"` (V), `"roehre"` (bool), `"strom"` (Zahl der Elektronen, die die Anode erreicht haben, seit Szenenbeginn), `"strom_a"` (Elektronen mal Elementarladung durch die Zerfallszeit, Ampere im Zeitraffer), `"neutralisiert"` (Ionen, die an der Kathode neutral wurden). `aw_szene_laden` liefert `"spannung"` mit.
- `aw_roehre_elektronen(n: u32) -> u32`: setzt die Soll-Zahl freier Elektronen im Stromkreis (schaltet die Elektroden ein, falls aus). Fehlende Elektronen werden sofort und danach laufend an der Kathode (x = 1 fm, 0,5 eV) ergaenzt, ueberzaehlige an der Anode abgefuehrt. Rueckgabe: Zahl der sofort neu eingespeisten Elektronen. Mehr Elektronen = mehr Strom und mehr Licht (Regler der Oberflaeche). Obergrenze 2000. Ladung, Leptonenzahl und Energie bleiben exakt (Buchung ueber das Elektrodenreservoir).
- `aw_zustand()` hat zusaetzlich `"elektronen_soll"` (Soll-Zahl freier Elektronen; Szenen setzen es beim Laden auf die Startzahl der Elektronen, 0 ohne Roehre).
- Neuer Ereignis-Prozess `penning` (Art "Penning-Ionisation"): `ein` = metastabiles Atom + Atom im Grundzustand, `aus` = [Atom im Grundzustand, Ion, Elektron], `q` = frei werdende Energie in MeV (Anregungsenergie minus Ionisierungsenergie, z. B. Ne 1s5 + Ar: 8,6e-7 MeV), Austausch "Elektronenaustausch", Herkunft Modell, Gleichung z. B. "⁴⁰Ar + ²⁰Ne (Atom, angeregt 16,62 eV) → ²⁰Ne + ⁴⁰Ar + e⁻ + 0,00 MeV" (das Ion hat 17 Elektronen, `elektronen` im Ints-Puffer). In `aw_prozesse()` steht er unter dem Namen `penning` und laesst sich mit `aw_prozess` an- und abschalten.
- Neue Ereignis-Prozesse: `stossionisation` (e- + Atom -> Ion + 2 e-, q = minus Schwellenenergie in MeV), `stossabregung` (e- + metastabiles Atom -> Grundzustand + e-, q = frei werdende Energie).
- Szenen-IDs: `roehre_ne` (60 V), `roehre_he` (80 V), `roehre_ar` (50 V), `roehre_h` (60 V), `roehre_hg` (30 V), `roehre_na` (20 V), `roehre_mix` (32 Ne + 16 Ar, 60 V, mit Penning-Ionisation), `leuchtstoff` (Hg, 25 V). Kammer 600 x 200 fm, 28-36 Atome, 12 Elektronen, `dt` 40, Zerfallsuhr 1e-9 s je Schritt.
- Bedeutung von `atom_n` (flags Bits 8-15, 1-basiert, 0 = Grundzustand) bei Mehrelektronenatomen, jeweils das neutrale Atom:
  - Neon (Z = 10, 14 Stufen): 1 = 1s5, 2 = 1s4, 3 = 1s3, 4 = 1s2 (alles 2p5 3s; 1s5, 1s3 metastabil; 1s4, 1s2 zerfallen mit 74,4 / 73,6 nm in den Grundzustand), 5 = 2p10, 6 = 2p9, 7 = 2p8, 8 = 2p7, 9 = 2p6, 10 = 2p5, 11 = 2p4, 12 = 2p3, 13 = 2p2, 14 = 2p1 (2p5 3p).
  - Helium (Z = 2 mit 2 Elektronen, 12 Stufen): 1 = 2 3S, 2 = 2 1S (beide metastabil), 3 = 2 3P, 4 = 2 1P, 5 = 3 3S, 6 = 3 1S, 7 = 3 3P, 8 = 3 3D, 9 = 3 1D, 10 = 3 1P, 11 = 4 3S, 12 = 4 3D. (He+ mit 1 Elektron ist wasserstoffartig, n = 2..6.)
  - Argon (Z = 18, 13 Stufen): 1 = 1s5, 2 = 1s4, 3 = 1s3, 4 = 1s2 (4s; 1s5, 1s3 metastabil; 1s4, 1s2 zerfallen mit 106,7 / 104,8 nm), 5..11 = sieben 4p-Niveaus, 12 und 13 = zwei 5p-Niveaus (Namen in `niveaus.rs`).
  - Natrium 1 = 3p; Quecksilber (Z = 80, 8 Stufen): 1 = 6 3P1 (253,65 nm), 2 = 6 1P1 (184,95 nm) wie bisher, 3 = 6 3P0 (metastabil), 4 = 6 3P2 (metastabil), 5 = 7 3S1 (404,66 / 435,83 / 546,07 nm), 6 = 7 1S0 (407,78 nm), 7 = 6 1D2 (579,07 nm), 8 = 6 3D2 (576,96 nm). Die Reihenfolge ist nicht nach Energie sortiert; Anregung geht nur nach oben in der Energie.
- Ereignis-Namen angeregter Atome: "²⁰Ne (Atom, angeregt 18,97 eV)", "⁴⁰Ar (Atom, angeregt 11,55 eV)"; Ionen: "²⁰Ne" mit 9 Elektronen (`elektronen` im Ints-Puffer).

## Optik-Tisch (Nachtrag 2026-12-10)
Eigenstaendig, braucht keine Teilchen-Welt (`aw()` wird nicht angefasst). Einheiten: mm, y nach unten, Winkel rad, Richtung (cos w, sin w), Normale (−sin w, cos w).

- `aw_optik(len_bytes: u32) -> u32`: liest `len_bytes` Bytes aus dem Eingabepuffer (`aw_eingabe(len)`: JS schreibt ein Float64Array, little endian), rechnet, schreibt JSON in den Ausgabepuffer (`aw_ausgabe_ptr`), Rueckgabe = Laenge. Bei kaputter Eingabe `{"fehler":"..."}` (zu kurz, Tischgroesse oder Elementzahl ungueltig, weniger Daten als Elemente). Einzelne ungueltige Elemente (NaN, Laenge <= 0, unbekannter Typ oder unbekanntes Glas) werden ignoriert und in `verworfen` gezaehlt.
- `aw_optik_n(glas: u32, nm: f64) -> f64`: Brechzahl (Glas 0 BK7, 1 F2, 2 SF11, 3 Wasser, 4 Diamant, 5 Quarzglas); 0 = unbekanntes Glas.
- Eingabe: `[tisch_b, tisch_h, anzahl, dann anzahl Datensaetze zu je 10 f64]`, Datensatz `[typ, id, x, y, w, a, b, c, d, e]` (e ungenutzt). Hoechstens 10000 Elemente.

| typ | Element | Belegung |
|---|---|---|
| 1 | Laser | a = nm, b = Polarisationswinkel φ (NaN = unpolarisiert; 0 = in der Tischebene), c = Buendelbreite, d = Zahl der Strahlen |
| 2 | Lampe | a = Spektrum (0 weiss 5800 K, 1 H, 2 Na, 3 Hg, 4 Ne, 5 He, 6 Gluehlampe 2800 K), b = Buendelbreite, c = Zahl der Strahlen, d = Divergenz-Halbwinkel (rad) |
| 3 | Spiegel | a = Laenge |
| 4 | Hohlspiegel | a = Laenge, b = f (>0 sammelnd) |
| 5 | Linse | a = Laenge, b = f bei 587,6 nm, c = Glas |
| 6 | Prisma | a = Seitenlaenge, c = Glas; Schwerpunkt (x,y), eine Spitze zeigt in Richtung w |
| 7 | Block | a = Seite laengs w, b = Seite quer, c = Glas |
| 8 | Farbfilter | a = Laenge, b = Mitte nm, c = Halbwertsbreite nm |
| 9 | Polfilter | a = Laenge, b = Durchlassachse rad |
| 10 | Spalt/Gitter | a = Laenge, b = Zahl N (1 Spalt, 2 Doppelspalt, >2 Gitter), c = Spaltbreite µm, d = Spaltabstand µm |
| 11 | Schirm | a = Laenge |
| 12 | Ziel | a = Radius (Kreis) |
| 13 | Blocker | a = Laenge |
| 14 | Strahlteiler | a = Laenge, b = Reflexionsgrad R 0..1 (Standard 0,5, NaN = 0,5) |
| 15 | Tropfen (Kreis) | a = Radius mm, c = Glas (Standard 3 = Wasser, NaN = 3) |
| 16 | Streumedium (Rechteck) | a = Laenge laengs w, b = Dicke, c = Streukoeffizient k in 1/m bei 550 nm, d = Art (0 Rayleigh, 1 neutral) |
| 17 | Leuchtstoff | a = Laenge, b = Anregungskante nm (λ < b wird absorbiert), c = Emissionswellenlaenge nm (Standard 520), d = Quantenausbeute 0..1 (Standard 0,8) |
| 18 | Fotozelle | a = Laenge, b = Kathode (0 Cs, 1 K, 2 Na, 3 Zn, 4 Cu, 5 Pt) |
| 19 | Kalkspat (Rechteck) | a = Laenge laengs w, b = Dicke, c = Winkel der optischen Achse (rad) gegen w; Ein-/Austritt ueber die beiden langen Seiten |
| 20 | Gegenstand | a = Hoehe mm (negativ erlaubt), b = Spektrum wie Lampe (Standard 0), c = Strahlen je Punkt (Standard 7, max. 101), d = Oeffnungshalbwinkel rad (Standard 0,12) |

Zusaetze zu bestehenden Typen: **Spiegel (3)**: b = Feinverschiebung in nm laengs der Normalen (Standard 0, ±2000), nur Phase/Weglaenge, keine Geometrie. Phasen/Interferenz: siehe unten.

**Orientierungen:** Richtung (cos w, sin w), Normale (−sin w, cos w) (bei w = 0 zeigt sie nach unten). Gegenstand: Spitze bei (x,y) + a·Normale, Fuss bei (x,y), Strahlen gehen in Richtung w (Pfeil nach oben bei w = 0: a negativ). Strahlteiler: Linie der Laenge a in Richtung w. Kalkspat/Streumedium: Rechteck mit Mittelpunkt (x,y), Seite a laengs w, Seite b quer. Beim Kalkspat tritt das Licht durch die langen Seiten (Laenge a) ein und aus; die Stirnflaechen (Dicke b) sind geschwaerzt, fuer senkrechten Einfall also w so waehlen, dass die Seite a quer zum Strahl liegt.

**Tropfen beleuchten:** Eine Lampe (Typ 2) mit Buendelbreite = Tropfendurchmesser (2a), Divergenz 0 und Strahlzahl 11 (weisses Licht, 31 Wellenlaengen je Strahl) genuegt; jeder Lampenstrahl, der einen Tropfen von aussen trifft, wird im Kern auf bis zu 41 Teilstrahlen verfeinert (bei weissem Licht auf 11 wegen des Segmentlimits 40000; mit Linienlampe oder weniger Strahlen mehr). Das Licht kommt von links (Richtung w = 0); die Boegen erscheinen unter 42° (rot aussen, Haupt) und 51° (violett aussen, Neben) gegen die Rueckrichtung (nach links). Laser werden nicht verfeinert: dafuer Strahlzahl bis 2000 und Breite ≈ 2a waehlen.

**Ausgabe-Erweiterungen:** Segmente `[x1,y1,x2,y2,nm,I,n]` (n = Brechzahl des Mediums, Luft 1); `"ziele":[{...,"kohaerent":true/false}]` (true, wenn eine kohaerente Summe aus mindestens zwei Beitraegen gebildet wurde); neu `"zellen":[{"id","strom","photonen","ekin_max_ev","grenz_nm","austritt_ev"}]` (Strom 1 = Laser 400 nm, I = 1, Cs; `photonen` relativ, gleiche Normierung; `ekin_max_ev` 0 ohne Strom).

**Interferenz:** Laser (Typ 1) mit gleicher Quelle, gleichem Strahlindex und gleicher Wellenlaenge interferieren an Zielen (12) und je Schirmabschnitt (11) (komplexe Amplituden, Phase aus Weglaenge n·s und Reflexionssprung π am Spiegel). Michelson: Laser, Strahlteiler (w = π/4), zwei Spiegel, Ziel; Spiegel-b um λ/4 verschieben schaltet hell/dunkel. Alles andere addiert Intensitaeten.

Ausgabe:
```
{"segmente":[[x1,y1,x2,y2,nm,I,n],...],            // I relativ zur Quelle (Quelle = 1, je Strahl 1/Strahlzahl, Lampen zusaetzlich mal Spektralgewicht)
 "schirme":[{"id":7,"rgb":[[r,g,b],...400],"summe":0.83}],   // rgb linear 0..1, skaliert auf das Maximum aller Schirme; Index 0 = Ende bei Mitte - l/2 entlang w
 "ziele":[{"id":9,"getroffen":true,"summe":0.4,"nm":632.8}],
 "lampen":[{"id":2,"linien":[[nm,I],...]}],        // Spektrum der Lampe, Summe = 1
 "gekappt":false,                                   // true: mehr als 40000 Segmente, Rest abgeschnitten
 "rand":0.12,                                       // zusaetzlich: Intensitaet, die am Tischrand endet
 "verworfen":0,                                     // zusaetzlich: Zahl ignorierter Elemente
 "ms":1.2}                                          // Rechenzeit (im Browser 0, dort mit performance.now() messen)
```
Schirm-Abschnitt k liegt bei Mitte + (k + 0,5 − 200)·l/400 entlang der Richtung (cos w, sin w).

## Wellenmodus des Optik-Tisches (Nachtrag 2026-12-23)
2D-FDTD-Gitter (`kern/src/wellen.rs`, Physik siehe PHYSIK.md "Wellenmodus"). Eigenstaendig wie `aw_optik`; Laengen in Zellen, wenn nicht anders gesagt. Bei mehreren Farben rechnet je Farbe ein eigenes Gitter (Farbkanal 0..2, Kanal 0 = staerkste Farbe). Alle Felder sind Float32-Views in den WASM-Speicher, Index k = j·nx + i (Zeile j = y nach unten), nach jedem Aufbau oder Wachsen des Speichers neu holen.

| C-ABI | Bedeutung |
|---|---|
| `aw_wellen_neu(tisch_b, tisch_h, zelle_mm, mm_pro_nm) -> u32` | neues Gitter fuer einen Tisch (mm), Zellgroesse `zelle_mm`, Vergroesserung `mm_pro_nm` (0,075 = 75 000-fach); PML 14 Zellen. Rueckgabe Zellen je Kanal |
| `aw_wellen_aufbau(len_bytes) -> i32` | Bauteile malen, Eingabe wie `aw_optik` (Float64 `[tisch_b, tisch_h, anzahl, anzahl·10 Werte]` ueber `aw_eingabe`). Waehlt die Farbkanaele neu; Kanaele mit unveraenderter Farbe behalten ihre Felder. Rueckgabe verworfene Elemente, −1 = Eingabe ungueltig |
| `aw_wellen_schritt(n)` | n Zeitschritte in allen Kanaelen |
| `aw_wellen_nx()`, `aw_wellen_ny()`, `aw_wellen_rand()` | Gittergroesse mit PML; Tisch-Ursprung liegt bei Zelle (rand, rand) |
| `aw_wellen_ez_ptr()`, `aw_wellen_int_ptr()` | Ez und zeitlich gemitteltes Ez² von Kanal 0 (Float32, nx·ny) |
| `aw_wellen_art_ptr()` | Materialart je Zelle (Uint8: 0 leer, 1 Glas, 2 Metall, 3 Schlucker, 4 Schirm, 5 Teiler) |
| `aw_wellen_eps_ptr()` | ε = n² je Zelle (Float32), Kanal 0 (mit Dispersionsausgleich, siehe PHYSIK.md) |
| `aw_wellen_schirme() -> u32`, `aw_wellen_schirm_ptr()`, `aw_wellen_bins()` | Schirmprofile von Kanal 0 neu fuellen; Rueckgabe Anzahl Schirme, dann je Schirm `[id, BINS Werte <Ez²>]` (BINS = 160) |
| `aw_wellen_kanaele() -> u32` | Anzahl Farbkanaele (1..3) |
| `aw_wellen_nm_k(k) -> f64` | Wellenlaenge (nm) des Kanals k |
| `aw_wellen_ez_ptr_k(k)`, `aw_wellen_int_ptr_k(k)` | Ez und <Ez²> des Kanals k |
| `aw_wellen_schirme_k(k) -> u32`, `aw_wellen_schirm_ptr_k(k)` | Schirmprofile des Kanals k, Aufbau wie `aw_wellen_schirme` |
| `aw_wellen_puls()`, `aw_wellen_dauer()` | kurzer Lichtpuls aus allen Quellen (danach dunkel) bzw. zurueck auf Dauerlicht |
| `aw_wellen_leeren()` | alle Felder auf 0 |
| `aw_wellen_zeit() -> f64` | Zahl der Zeitschritte (Kanal 0) |
| `aw_wellen_energie() -> f64` | Feldenergie aller Kanaele zusammen (relative Einheiten) |
| `aw_wellen_nm()`, `aw_wellen_lambda()`, `aw_wellen_faktor()` | Wellenlaenge von Kanal 0 (nm), Wellenlaenge der ersten Quelle in Zellen (0 = keine Quelle), Vergroesserungsfaktor des Darstellungstricks |

Ein Kanal-Index k ausserhalb 0..kanaele−1 wird auf den letzten Kanal gekappt. Die Funktionen ohne `_k` meinen Kanal 0 und rechnen genau wie vor den Farbkanaelen (ein einzelner Laser ergibt dieselben Felder).

kern.js:
```
wellenDa() -> bool                                   // Kern hat den Wellenmodus
wellenNeu(breite, hoehe, zelleMm, mmProNm=0.075) -> {nx, ny, rand}
wellenAufbau(breite, hoehe, elemente) -> verworfen   // elemente wie fuer optik()
wellenSchritt(n=1)
wellenFelder() -> {nx, ny, rand, ez, iq, art, eps}  // Kanal 0
wellenSchirme() -> [{id, werte}]                     // Kanal 0
wellenKanaele() -> [{nm, ez, iq}]                    // alle Farbkanaele; alter Kern ohne _k-Exporte: ein Kanal
wellenSchirmeK(k) -> [{id, werte}]
wellenPuls() | wellenDauer() | wellenLeeren()
wellenInfo() -> {zeit, energie, nm, lambda, faktor}
```
Farbe mischen (Oberflaeche): je Kanal <Ez²> mal der Anzeigefarbe der Kanal-Wellenlaenge addieren. Die Kanalamplituden sind im Kern schon so ausgeglichen, dass gleiche Farbanteile gleich hell sind (Quellgewinn, PHYSIK.md).

## Thermokammer: Bilanzfelder (Nachtrag 2026-12-23)
Unveraenderte Schnittstelle; neu in der Bedeutung: In der Thermokammer (`temperatur(keV) > 0`) verlassen Photonen und Neutrinos die Kammer schon an der Wand (schwarze Wand), und ueber 300 Materie-Koerpern laesst die Wand leichte Teilchen hinaus (Ueberdruckventil, `kern::welt::BAD_KOERPER_MAX`). Beides steht in `bilanz().entwichen` und in den entwichenen Anteilen von Ladung, Baryonen-, Leptonenzahl und Energie; `erhalten` bleibt `true`.

## Dipol, Einzelphotonen, Welcher-Weg (Wellenmodus, Nachtrag 2026-12-23)
Physik siehe PHYSIK.md "Hertzscher Dipol und Einzelphotonen". Eingabe ueber `aw_wellen_aufbau`: Typ 22 = Hertzscher Dipol (nur Wellenmodus; a = nm, auf 200..2500 gekappt; Achse = Richtung w). Typ 10 mit e = 1 und b >= 2 = Spalt mit Welcher-Weg-Detektor (nur bei einer Farbe; je Spalt ein eigener Kanal, hoechstens 3).
Die TE-Felder gehoeren zu Kanal 0 und existieren nur, solange ein Dipol liegt. Dann enthaelt das gemittelte Intensitaetsfeld (`aw_wellen_int_ptr`) <Ez² + Ex² + Ey²>.

| C-ABI | Bedeutung |
|---|---|
| `aw_wellen_te() -> u32` | 1 = TE-Felder vorhanden (sonst sind die fuenf Zeiger darunter ungueltig) |
| `aw_wellen_hz_ptr()`, `aw_wellen_ex_ptr()`, `aw_wellen_ey_ptr()` | Hz bei (i+½, j+½), Ex bei (i+½, j), Ey bei (i, j+½) (Float32, nx·ny) |
| `aw_wellen_ib_ptr()` | zeitlich gemitteltes Hz² (B-Feld-Intensitaet; im Fernfeld gleich E², weil E = c·B) |
| `aw_wellen_psi_ptr()` | Stromfunktion psi = ∫Hz dt; E-Feldlinien sind Hoehenlinien von psi |
| `aw_wellen_dipol_p() -> f64` | Dipolmoment des ersten Dipols jetzt (normiert −1..1; 0 = kein Dipol) |
| `aw_wellen_dipol_i()`, `aw_wellen_dipol_j() -> f64` | Ort des ersten Dipols in Zellen (−1 = kein Dipol) |
| `aw_wellen_kennlinie(n, r) -> u32` | Abstrahlcharakteristik: n Werte (hoechstens 4096) <Hz²> auf dem Kreis mit Radius r (Zellen), Winkel 2πk/n ab der Dipolachse; NaN ausserhalb des Gitters. Rueckgabe Anzahl (0 ohne Dipol oder TE) |
| `aw_wellen_kennlinie_ptr()` | die Werte (Float32) |
| `aw_wellen_photonen(id: f64, n: u32) -> u32` | n Photonen (hoechstens 100000) am Schirm `id` nach der Born-Regel ziehen. Rueckgabe Zahl der Treffer (0, solange am Schirm kein Licht ist) |
| `aw_wellen_photonen_ptr()` | je Treffer 2 Float32: Ort 0..1 laengs des Schirms, Kanal |
| `aw_wellen_weg() -> u32` | 1 = Welcher-Weg-Modell aktiv (die Kanaele sind dann die einzelnen Spalte) |

kern.js:
```
wellenTE() -> null | {hz, ex, ey, ib, psi, p, i, j}   // Views nur ohne Speicherwachstum gueltig
wellenKennlinie(n, r) -> number[]
wellenPhotonen(id, n) -> Float32Array [ort, kanal, ...]   // Kopie
wellenWeg() -> bool
```

## Wellenwanne und Seilwelle (Nachtrag 2026-12-23)
2D-Wasserwellen und Seil (`kern/src/wasserwellen.rs`, Physik siehe PHYSIK.md "Wellenwanne"). Eigener Zustand, unabhaengig von Teilchen-Welt und Optik-Tisch. Laengen in m, Zeiten in s, Ursprung = linke obere Ecke der sichtbaren Wanne, y nach unten. Gitterfelder haben den Index k = j·nx + i (mit Schluckrand). Ohne `aw_wanne_neu` bzw. `aw_seil_neu` legt der erste Aufruf eine Wanne 0,48 × 0,30 m (dx 1,2 mm, Rand 30) bzw. ein Seil (2 m, 8 N, 0,5 kg/m, 240 Abschnitte) an.

| C-ABI (Wanne) | Bedeutung |
|---|---|
| `aw_wanne_neu(breite, hoehe, dx, rand) -> u32` | neue Wanne, Zelle dx, Schluckrand `rand` Zellen; Rueckgabe nx |
| `aw_wanne_nx()`, `aw_wanne_ny()`, `aw_wanne_rand()`, `aw_wanne_dx()` | Gittergroesse mit Rand, Randbreite, Zellgroesse |
| `aw_wanne_parameter(f, tiefe)` | Erregerfrequenz (Hz, mind. 0,5) und Wassertiefe (m); c aus der Dispersionsrelation, dt aus der Courant-Zahl 0,8 |
| `aw_wanne_schalter(bits)` | Bit 0 schluckende Raender (sonst spiegelnd), Bit 1 Zaehigkeit, Bit 2 Bugwelle (Quelle drueckt statt zu schwingen) |
| `aw_wanne_c()`, `aw_wanne_lambda()`, `aw_wanne_dt()`, `aw_wanne_courant()`, `aw_wanne_zeit()`, `aw_wanne_gamma()`, `aw_wanne_energie()` | c (m/s), λ (m), Zeitschritt, c·dt/dx, Wannenzeit, Zaehigkeitsdaempfung (1/s, 0 wenn aus), diskrete Energie (relativ) |
| `aw_wanne_quelle(x, y, vx, vy, phase) -> u32` | Punktquelle mit Geschwindigkeit (m/s) und Phase (rad); Rueckgabe Nummer |
| `aw_wanne_balken(x, y, l) -> u32` | Wellenbalken (senkrechte Linie) bei x, Mitte y, Laenge l: ebene Wellen |
| `aw_wanne_quellen()`, `aw_wanne_quelle_wert(i, was)` | Zahl der Quellen; Quelle i: was 0 = x, 1 = y (jetzt), 2 = 1 solange sie schwingt (wird 0, wenn sie die Wanne verlassen hat) |
| `aw_wanne_tropfen(x, y, hoehe, sigma)` | Gauss-Huegel aus der Ruhe |
| `aw_wanne_wand(x0, y0, x1, y1, wert)` | Hindernis-Rechteck setzen (1) oder entfernen (0) |
| `aw_wanne_leeren()`, `aw_wanne_quellen_leeren()`, `aw_wanne_waende_leeren()` | Felder und Zeit auf 0 (Quellen starten neu) / Quellen weg / Hindernisse weg |
| `aw_wanne_laufe(sek, max) -> u32` | Wannenzeit weiterrechnen, hoechstens max Schritte (Rest verfaellt); Rueckgabe Schritte |
| `aw_wanne_u_ptr()`, `aw_wanne_amax_ptr()`, `aw_wanne_wand_ptr()` | Hoehe (Float64), Amplitudenbild (Float32), Waende (Uint8: 0 Wasser, 1 Hindernis, 2 Randwand); je nx·ny, nach jedem Schritt neu holen |
| `aw_wanne_amax_tau(tau)` | Abklingzeit (s) des Amplitudenbilds, 0 = festhalten |
| `aw_wanne_lambda_messen(x, y, ux, uy, l) -> f64` | gemessene Wellenlaenge (m) laengs eines Strahls (Median der Kammabstaende); 0 = zu wenige Kaemme |
| `aw_wanne_kaemme(x, y, ux, uy, l) -> u32`, `aw_wanne_mess_ptr()` | Lage der Wellenberge (m ab Startpunkt, Float64); Rueckgabe Anzahl |
| `aw_wanne_mach(i) -> f64` | gemessener halber Mach-Winkel (Grad) hinter Quelle i; −1 = keine Messung |
| `aw_wanne_flach_kreis(x, y, r, h)`, `aw_wanne_flach_halbebene(x0, y0, nx, ny, h)`, `aw_wanne_flach_leeren()` | Untiefe malen (Tiefe h in m; h ≤ 0 setzt auf Grundtiefe zurück); Halbebene = Seite in Richtung (nx, ny) |
| `aw_wanne_tiefe_ptr() -> *f32`, `aw_wanne_c_bei(x, y) -> f64` | Tiefenkarte je Zelle (0 = Grundtiefe), örtliche Phasengeschwindigkeit |
| `aw_wanne_lockin(an)` | Lock-in-Messung der komplexen Amplitude je Zelle bei der Erregerfrequenz |
| `aw_wanne_richtung(x, y, r, was) -> f64` | aus dem Lock-in-Phasengradienten um (x, y): was = 0 Laufrichtung (Grad gegen +x), 1 Wellenlänge (m); 0 = keine Messung |
| `aw_wanne_fernfeld(x, n) -> u32`, `aw_wanne_fern_ptr() -> *f64` | Fernfeld aus dem Winkelspektrum längs der Linie bei x (Tukey-Fenster), n Winkel −90°…90°, Maximum 1 |
| `aw_wanne_fern_maxima(schwelle) -> u32`, `aw_wanne_fern_breite(w) -> f64` | Maxima (Grad, in `aw_wanne_mess_ptr`) bzw. Halbwertsbreite (Grad) nahe Winkel w |

kern.js: `wanneFlachKreis/-Halbebene/-Leeren`, `wanneTiefe()`, `wanneCBei`, `wanneLockin(an)`, `wanneRichtung(x, y, r) → {winkel, lambda}`, `wanneFernfeld(x, n) → Float64Array`, `wanneFernMaxima(schwelle) → [Grad]`, `wanneFernBreite(w)`.
| `aw_wasser_c(f, h)`, `aw_wasser_cgr(f, h)`, `aw_wasser_lambda(f, h)` | echte Wasserwelle ohne Gitter: Phasen- und Gruppengeschwindigkeit, Wellenlaenge |

| C-ABI (Seil) | Bedeutung |
|---|---|
| `aw_seil_neu(l, kraft, mu, n)` | Laenge (m), Spannkraft (N), Massenbelag (kg/m), Abschnitte |
| `aw_seil_parameter(f, amp, lose, gamma, kraft)` | Frequenz (Hz), Amplitude (m), loses Ende (1/0), Daempfung (1/s), Spannkraft (N) |
| `aw_seil_erreger(an)`, `aw_seil_puls()`, `aw_seil_leeren()` | Dauererreger ein/aus, einzelner Puls (schaltet den Erreger aus), Seil in Ruhe |
| `aw_seil_laufe(sek, max) -> u32` | weiterrechnen, hoechstens max Schritte |
| `aw_seil_n()`, `aw_seil_u_ptr()`, `aw_seil_amax_ptr()` | Abschnitte; Auslenkung und max. Auslenkung (Float64, n+1 Werte) |
| `aw_seil_c()`, `aw_seil_zeit()`, `aw_seil_energie()` | c (m/s), Zeit (s), Energie (J) |
| `aw_seil_eigen(n)` | n-te Eigenfrequenz (Hz) fuer das eingestellte Ende |
| `aw_seil_verstaerkung()`, `aw_seil_theorie(f)` | gemessene Verstaerkung (max. Auslenkung / Amplitude) und gerechnete bei Frequenz f |

kern.js (Laengen in m):
```
wanneDa() -> bool
wanneNeu(breite, hoehe, dx=0.0012, rand=30) -> {nx, ny, rand, dx}
wanneParameter(f, tiefe) | wanneSchalter({schluckend, zaeh, bugwelle})
wanneInfo() -> {c, lambda, dt, courant, zeit, gamma}
wanneEnergie() | wasser(f, h) -> {c, cgr, lambda}
wanneLeeren() | wanneQuellenLeeren() | wanneWaendeLeeren()
wanneQuelle(x, y, vx=0, vy=0, phase=0) -> nr | wanneBalken(x, y, l) -> nr
wanneQuellen() -> [{x, y, an}]
wanneTropfen(x, y, hoehe=1e-3, sigma=0.004) | wanneWand(x0, y0, x1, y1, an=true)
wanneLaufe(sek, max=60) -> schritte
wanneFelder() -> {nx, ny, rand, u, amax, wand}
wanneAmaxTau(tau) | wanneLambdaMessen(x, y, ux, uy, l) | wanneKaemme(x, y, ux, uy, l) -> Float64Array | wanneMach(i=0)
seilNeu(l=2, kraft=8, mu=0.5, n=240) | seilParameter({f, amp, lose, gamma, kraft})
seilErreger(an) | seilPuls() | seilLeeren() | seilLaufe(sek, max=400)
seilFelder() -> {u, amax} | seilInfo() -> {c, zeit, energie, verstaerkung} | seilEigen(n) | seilTheorie(f)
```

## Radar (Nachtrag 2026-12-23, Trupp A)
Monostatischer Radarquerschnitt (RCS) von Facettenkoerpern (`kern/src/radar.rs`, Tests `kern/tests/radar.rs`). Eigener Zustand. Koerper um den Ursprung (Mitte des Huellquaders), x nach vorn, z nach oben; Azimut 0 = Radar auf der +x-Achse, Elevation > 0 = Radar von oben. Winkel in Grad, Laengen in m, RCS in m² bzw. dBsm. Ohne Aufruf: Platte 0,5 m, 10 GHz, HH, Metall.
Physik: Flaechen = Physikalische Optik mit exaktem Facettenintegral (Gordon), Kanten = PTD nach Ufimzew (Randwellen, ausserhalb des Keller-Kegels **Modell**), Mehrfachreflexion = SBR-Strahlverfolgung (nur nicht konvexe Koerper: Dieder, Tripelspiegel). Material: Absorber als fester Reflexionsfaktor, Dielektrikum als Fresnel-Halbraum (**Modell**). Gekruemmte Koerper werden frequenzabhaengig fein facettiert (Phasenfehler <= 0,2 rad, hoechstens 24 000 Facetten, sonst `netzBegrenzt`).

| C-ABI | Bedeutung |
|---|---|
| `aw_radar_koerper(vorlage, groesse) -> u32` | 0 Platte (Kante), 1 Kugel (Durchmesser), 2 Zylinder (Laenge, Achse y, Durchmesser = groesse/4), 3 Dieder (zwei Quadrate, Faltachse z, oeffnet nach +x), 4 Tripelspiegel (dreieckig, Kante, Achse +x), 5 Facetten-Tarnkoerper (Raute, Laenge; Spannweite 0,6·L, Hoehe 0,13·L), 6 Rundkoerper = Ellipsoid gleicher Abmessungen wie 5, 7 Kegel (Laenge, Spitze +x, Grundradius 0,2·L); Rueckgabe Rechenfacetten |
| `aw_radar_facetten()`, `aw_radar_facetten_ptr()` | Darstellungsnetz, f32 je Dreieck 9 Zahlen |
| `aw_radar_kanten()`, `aw_radar_kanten_ptr()` | scharfe Kanten, f32 je Kante 6 Zahlen |
| `aw_radar_material(typ, wert)` | 0 Metall, 1 Absorber (wert = Reflexionsfaktor dB, -60..0), 2 Dielektrikum (wert = ε_r) |
| `aw_radar_frequenz(ghz)`, `aw_radar_pol(p)` | 0,1..100 GHz; 0 HH, 1 VV |
| `aw_radar_rcs(az, el) -> f64` | RCS in m² |
| `aw_radar_polar(el, n) -> u32`, `aw_radar_polar_ptr()` | n Werte dBsm fuer Azimut 0..360 (f64) |
| `aw_radar_anteile(az, el)`, `aw_radar_anteil(i)` | rechnen, dann i = 0 Flaechen, 1 Kanten, 2 Mehrfach, 3 gesamt (m², einzeln; gesamt kohaerent) |
| `aw_radar_empfang(pt_w, gewinn_db, ghz, r_m, sigma) -> dBm` | Radargleichung Pr = Pt G² λ² σ / ((4π)³ R⁴) |
| `aw_radar_mie(ka)` | exakte Mie-Reihe Metallkugel, σ/(π a²) |
| `aw_radar_info(i)` | 0 λ, 1 Rechenfacetten, 2 Kanten, 3 konvex, 4 SBR-Strahlen je Seite (0 = keine Mehrfachreflexion), 5 Netz begrenzt, 6 Huellradius, 7 Vorlage, 8 Groesse, 9 GHz |
| `aw_radar_strahlen(n)` | SBR-Gitter n × n (Vorgabe 100) |

kern.js: `radarDa()`, `radarKoerper(vorlage, groesse_m)`, `radarFacetten()`, `radarKanten()`, `radarMaterial(typ, wert)`, `radarFrequenz(ghz)`, `radarPol(p)`, `radarRcs(az, el)`, `radarPolar(el, n=360) -> Float64Array`, `radarAnteile(az, el) -> {flaechen, kanten, mehrfach, gesamt}`, `radarEmpfang(pt_w, gewinn_db, ghz, r_m, sigma_m2)`, `radarMie(ka)`, `radarInfo()`, `radarStrahlen(n)`.
Rechenzeit (WASM, node): `radarPolar(0, 360)` Tarnkoerper 3 ms, Dieder 140 ms, Tripelspiegel 100 ms, Kugel 1 m 120 ms, Rundkoerper 4 m 630 ms (10 GHz).

## Nukleosynthese und Radiokarbon (Nachtrag 2026-12-23, Trupp C)

Kern: `kern/src/nukleosynthese.rs` (Netz Z 26..94, implizit, exakte Bilanz), `kern/src/radiokarbon.rs`. Szenen `r_prozess`, `radiokarbon` (szenen.rs).

| C-ABI | Bedeutung |
|---|---|
| `aw_nova_neu(z, n)` | Netz bauen, Saatkern (Vorgabe Fe-56), 4719 Kerne, ~3 ms |
| `aw_nova_setze(lg_nn, t9, tau_strom, an)` | log10 Neutronendichte cm⁻³, Temperatur GK, Verweilzeit im Sturm s (0 = kein Ausstrom), Neutronen an/aus |
| `aw_nova_schritt(dt, anzahl)` | implizite Schritte (s) |
| `aw_nova_zerfall_schritt(faktor, dt_min) -> t` | Abkling-Schritt mit dt = faktor·t |
| `aw_nova_info(i)` | 0 t, 1 lg_nn, 2 T9, 3 Anteil im Bad, 4 mittleres A, 5 Neutronen je Saat, 6 Einfaenge, 7 β⁻, 8 Spaltungen, 9 α, 10 MeV frei, 11–13 Bilanz Baryonen/Ladung/Energie, 14 Au-197 jetzt, 15 Au-197 nach Zerfall, 16 A_max, 17 Kerne, 18 an, 19 Pt, 20 Te, 21 Se nach Zerfall |
| `aw_nova_karte(min)`, `aw_nova_pfad()`, `aw_nova_tal()`, `aw_nova_grenzen()` | f32-Puffer `aw_nova_f32_ptr`: (Z, N, lg y) / Pfad (Z, N) / Tal (Z, N) / (Z, N_lo, N_hi) |
| `aw_nova_a()`, `aw_nova_z()`, `aw_nova_sonne(a)` | f64-Puffer `aw_nova_f64_ptr`: Haeufigkeit je A (nach Zerfall) bzw. Z; solares r-Muster |
| `aw_nova_kern(z, n, i)` | 0 S_n MeV, 1 T½ s, 2 T½ gemessen?, 3 Masse gemessen?, 4 ⟨σv⟩ |
| `aw_c14_info(i)` | 0 T½ 5700, 1 ±30, 2 Q Entstehung 0,626, 3 Q Zerfall 0,156, 4 A₀ Bq/g, 5 Atome je g, 6 Ausbeute, 7 Nulleffekt Hz, 8 ¹⁴C/¹²C, 9 Libby 5568 |
| `aw_c14_messen(alter, masse_g, dauer_s, seed_hi, seed_lo)`, `aw_c14_mess(i)`, `aw_c14_klicks()` | Zaehlrohr mit Poisson-Statistik; 0 Impulse, 1 Dauer, 2 netto Hz, 3 ±, 4 A Bq/g, 5 ±, 6 Alter a, 7 ±, 8 Untergrenze |
| `aw_c14_alter(a, a0)`, `aw_c14_zerfall(n0, hi, lo)`, `aw_c14_probe(i, k)` | t = T½/ln2·ln(A₀/A); Monte-Carlo-Lebensdauern; Probentabelle |

kern.js: `novaDa`, `novaNeu`, `novaSetze`, `novaSchritt`, `novaZerfallSchritt`, `novaInfo()` (Objekt), `novaKarte`, `novaPfad`, `novaTal`, `novaGrenzen`, `novaA`, `novaZ`, `novaSonne`, `novaKern(z, n)`, `c14Info`, `c14Messen`, `c14Alter`, `c14Zerfall`, `c14Proben`. Oberflaeche `web/js/nova.js`, `web/css/nova.css`; Pruefzugang `window.atomwerkPruefung.nova` / `.c14`.
Rechenzeit (WASM): r-Prozess bis Gold komplett ~4 s im Browser (Sturm 1,2 s fuer 1200 Schritte, Abklingen bis 100 Mio. Jahre).

## Beschleuniger / Collider (kern/src/beschleuniger.rs, Trupp B)

| Export | Bedeutung |
|---|---|
| `aw_col_einstellen(maschine, energie, fest) -> √s` | maschine 0 e⁺e⁻, 1 pp, 2 pp̄; energie = √s (GeV) bzw. Strahlenergie bei festem Ziel (fest = 1) |
| `aw_col_startwert(hi, lo)`, `aw_col_anreichern(an)`, `aw_col_leeren()` | Zufallsstart; seltene Prozesse gleich oft (Darstellungstrick); Zaehler/Histogramme leeren |
| `aw_col_stoss(n) -> k` | n Stoesse; letztes Ereignis exportiert: `aw_col_teile()` Teilchen × 16 f64 (`aw_col_teile_ptr`: code, Ladung e, m, E, px, py, pz, Mutter, Klasse, Ende, Weg m (−1 = ∞), Punkt0, Punktzahl, final, Turm, Bahnlaenge m), `aw_col_punkte()` f32 xyz (m) |
| `aw_col_kalo_ptr(art)`, `aw_col_kalo_n()` | 72 φ-Tuerme ECAL (0) / HCAL (1), GeV |
| `aw_col_hist_ptr(art)`, `aw_col_hist_n()` | u32, 300 log. Klassen von 0,1 bis 3162 GeV: 0 μ⁺μ⁻, 1 e⁺e⁻, 2 γγ, 3 4ℓ (Auswahl wie Trigger: Modell) |
| `aw_col_kurve(art, n, lo, hi)` | Kurve über √s, x/y bei `aw_col_kurve_x_ptr`/`_y_ptr`: 0 R, 1 σ_had, 2 σ_μμ, 3 σ gesamt, 4 W, 5 Z, 6 tt̄, 7 H, 8 WW, 9 ZH (nb) |
| `aw_col_json(art)` | 0 Ereignis, 1 Statistik (Zaehler, R-Messpunkte), 2 Kanaele bei √s, 3 Teilchennamen |
| `aw_col_info(i)` | 0 √s, 1 Energie, 2 E fester Strahl fuer gleiches √s, 3 σ gesamt nb, 4 Lumi nb⁻¹, 5 Ereignisse, 6 Entdeckungs-Bits, 7 B, 8 Maschine, 9 fest, 10 W Ereignis, 11 m Strahl |
| `aw_col_sqrts_fest(e, maschine)` | √s = √(2Em + 2m²) |

kern.js: `colDa`, `colEinstellen`, `colStartwert`, `colAnreichern`, `colStoss`, `colLeeren`, `colEreignisDaten`, `colEreignis`, `colStatistik`, `colKanaele`, `colNamen`, `colHist`, `colKurve`, `colInfo`, `colSqrtsFest`. Oberflaeche `web/js/beschleuniger.js`, `web/css/beschleuniger.css` (Knopf `#nav-collider`); Pruefzugang `window.atomwerkCollider` (`stoss`, `sammeln`, `suche`, `bild`).
Rechenzeit (WASM): e⁺e⁻ ~0,3–0,6 ms je Stoss, pp bei 13,6 TeV ~8 ms.
