# Stand (wird nach jedem Schritt fortgeschrieben)

Fertig (erste Fassung, baut): typen, teilchen, nuklide (+Tabelle), elemente, erhaltung, kinematik, atom, spaltung, compound,
zerfall, koerper, regelwerk, prozesse/*, welt, reaktion, quark, szenen (inkl. gefuehrte Schrittfolgen, Bindungskurve), api,
wasm/ (C-ABI), starter/, web/js/kern.js, web/test.html.

Offen: Haenger in Szenen finden (pp_kette, cno), Vermehrungsfaktor k, Tests (7 Gruppen), DOKU (ARCHITEKTUR, PHYSIK, SCHNITTSTELLE), bauen.cmd, Starter-Pruefung.

## Zwischenstand 2
- Haenger behoben: Substep-Kappe (rest/100), Paar-Suche nur nahe Paare, Kontakt-Sperre fuer gleichzeitig erzeugte Koerper (Compton-Spam), Szenen entschlackt; Test-Profil opt-level 3.
- Waende buchen Arbeit der Positionskorrektur ins Soll (Waermebad).
- Neu: kettenreaktion_json (Vermehrungsfaktor k), Bindungskurve, gefuehrte Schrittfolgen (szenen.rs), api/wasm/kern.js angepasst.
- Offen: Tests (kern/tests/pruefung.rs), DOKU (ARCHITEKTUR, PHYSIK, SCHNITTSTELLE), bauen.cmd, Starter-Pruefung per curl.

## Nachtrag 2026-12-09: Oberflaeche

- `web/index.html`, `web/css/atomwerk.css`, `web/js/app.js` (Kammer, Baukasten, Regler, Erzaehlleiste, Fuehrung), `web/js/zeichnen.js` (Teilchen und Kerne), `web/js/tafeln.js` (Versuche, Nuklidkarte, Bindungsenergie, Standardmodell, Quark-Ansicht, Atomhuelle).
- Im Browser geprueft (1440x900 und 375x812): Szenen laden, Setzen und Schiessen, D+T -> He-4 + n + 17,59 MeV, alle Tafeln, Spielwiese "Kritische Masse" (Spaltung, k-Anzeige) und "Stern fuettern".
- Erzaehlung fasst Zwischenkern-Reaktionen (Verschmelzen + sofortiges Abregen) zu einer Zeile zusammen.
- Freie Kammer: 400 fm, Tempo 40 Schritte pro Bild, damit Schuesse in Sekunden ankommen.
- `window.atomwerkPruefung.bilder(n)` rechnet n Bilder von Hand (nur zum Testen).
- Offen: Feinschliff Handy-Ansicht (Leiste eng), Hadron-Symbole in der Standardmodell-Tafel, weitere Spielwiese-Modi.

## Nachtrag 2026-12-10

- Absturz behoben: Rechnete ein Bild laenger als rund 0,1 s, bekam ein Lichtblitz einen negativen Radius und die Bildschleife blieb stehen. Jetzt: Radius begrenzt, Bildschleife mit Fehlerfang, hoechstens rund 20 ms Rechnen pro Bild.
- Kern-Absturz behoben: Huellenbindung fuer Z > 118 (ueberschwere Zwischenkerne) griff ueber die Tabelle hinaus. Neuer Zufalls-Belastungstest `kern/tests/stress.rs`. Absturzmeldungen des Kerns sind ueber `kern.panik()` lesbar.
- Erklaerfenster (`web/js/erklaerung.js`): zu jedem Baustein Bild, "Woher kommt es?", "Was macht es?", "So benutzt du es", echtes Beispiel und passender Versuch.
- Neutronenreflektor (`reflektor`): nur freie Neutronen prallen an der Wand ab.
- Explosion (`web/js/knall.js`): Wird eine Kettenreaktion ueberkritisch (mind. 10 Spaltungen und eine spaete Neutronengeneration mindestens so gross wie die davor), laeuft eine Explosion ueber das ganze Fenster, danach Zahlen und Einordnung. Reine Darstellung auf Lehrbuch-Niveau.
- Meilensteine in "Stern füttern" (`meilenstein()` in `web/js/knall.js`, Texte `MEILEN` in `app.js`): Entsteht im Stern zum ersten Mal ²H, He, C, O, Ne, Si oder ein Element der Eisengruppe durch eine Reaktion (Zerfälle schwererer Kerne zählen nicht), leuchtet das Fenster auf und eine Karte erklärt den Schritt mit einem echten Beispiel. Mehrere Meilensteine werden nacheinander gezeigt.

## Nachtrag 2026-12-10 (2): Licht im Kern

- Kern: atomare Anregung `atom_n`, Prozesse `absorption`, `emission`, `stossanregung`, Detektor-Puffer (`aw_detektor`), `aw_atomstufe`, Szenen `h_spektrum`, `absorption_h`, `franck_hertz`, `natrium`, flags-Bits 8-15 = Anregungsstufe. Siehe PHYSIK.md „Licht und Atomniveaus“.
- Neue Tests in `kern/tests/pruefung.rs` (`licht_a` bis `licht_e`), Belastungstest streut Na/Hg/H-Atome, Photonen und Elektronen im eV-Bereich ein.

## Nachtrag 2026-12-10: Oberflaeche fuer Licht

- `web/js/licht.js`: Farbe aus Photonenenergie (sichtbar nach Bruton, UV lavendel, IR dunkelrot als Ersatzfarben), bekannte Linien (NIST, Vakuum), Klasse `Spektrometer`.
- Knopf "Licht" rechts: Spektrometer mit zwei Ansichten. "vom Gas" zaehlt Emissions-Ereignisse (Photonenenergie = `q`). "durchgelassen" zeigt den Anteil des Lampenlichts, der geradeaus die Kammer verlaesst (Detektor, Richtung < 0,05 rad), bezogen auf den Median: Einbrueche = Absorptionslinien.
- Lampe: eine Farbe (Regler 90 nm bis 2 µm, rastet auf echten Linien ein) oder "alle Farben" als Scan in 0,04-eV-Schritten von 0,62 bis 13,8 eV mit je 6 Photonen (wie ein Monochromator; feiner als das Linienfenster von ±0,03 eV, damit keine Linie verfehlt wird).
- Photonen sind in ihrer Farbe gezeichnet, angeregte Atome haben eine weitere aeussere Schale und leuchten. In Lichtversuchen ist der Kern im Atom klein gezeichnet.
- Huellenvorgaenge (Absorption, Emission, Stossanregung, Photoeffekt, Rekombination) stehen im Protokoll in eV und zaehlen nicht im MeV-Zaehler. Thomson-Streuung von Licht an freien Elektronen (Compton mit q≈0) wird nicht einzeln erzaehlt.
- Versuche-Tafel: Gruppe "Licht und Atome" (h_spektrum, absorption_h, natrium, franck_hertz). Franck-Hertz hat ein eigenes Feld mit Beschleunigungsspannung 0 bis 15 V.
- Gemessen im Browser: H-Spektrum 46 Photonen in rund 550 Bildern (vor allem Lyman-UV, dazu H-alpha); Absorption: Lyman-alpha/beta/gamma Durchlass 0,00 bei Grundwert 0,58; Franck-Hertz 65 UV-Photonen bei 254 nm; Natrium 33 Photonen bei 589 nm.

## Nachtrag 2026-12-10: Light Lab (Licht-Spielplatz)

- Neuer Knopf "Light Lab" in der Navigation (`web/js/labor.js`), die Kammer pausiert solange. Optischer Tisch 1200 × 700 mm mit Lochraster; Physik komplett im Rust-Kern (`kern/src/optik.rs`, `aw_optik`, Tests `kern/tests/optik.rs`).
- 12 Bauteile: Laser (Wellenlänge, Polarisation, Bündel), Lampe (Sonne, Glühlampe, H, Na, Hg, Ne, He), Spiegel, Hohlspiegel, Linse, Prisma, Glasblock (6 Gläser mit Sellmeier), Farbfilter, Polfilter, Spalt/Doppelspalt/Gitter, Schirm, Wand. Bedienung: ziehen, Mausrad/Q/E drehen (Shift fein), Drehgriff, Entf.
- 8 Aufbauten (Regenbogen, Spektroskop, Doppelspalt, Glasfaser, Fernrohr, Brewster, Farben mischen, Polfilter) und 3 Rätsel mit begrenztem Vorrat (Um die Ecke, Über Kreuz, Nur Grün). Alle Rätsel wurden im Browser mit einer Lösung geprüft.
- Darstellung: Licht additiv in seiner Farbe, Helligkeit mit Potenz 0,6 gestaucht, damit zerlegte Farben sichtbar bleiben (Darstellungstrick); wandernde Lichtpunkte (bei reduced-motion aus).

## Nachtrag 2026-12-10 (Abend): Light Lab "alles, was Licht kann"

- Neue Bauteile (Kern `optik.rs` + `optik/kristall.rs`, `optik/foto.rs`): Strahlteiler, Wassertropfen, Luft/Nebel (Rayleigh- bzw. neutrale Streuung), Leuchtstoff (Fluoreszenz), Fotozelle (Photoeffekt, 6 Kathoden, CRC-Austrittsarbeiten; Na auf 2,36 eV korrigiert), Kalkspat (Doppelbrechung mit Walk-off), Gegenstand (leuchtender Pfeil fuer Abbildungen). Spiegel mit Feinverschiebung in nm. Interferenz fuer Laserlicht gleicher Herkunft an Zielen und Schirmen (Michelson, Mach-Zehnder).
- Neon- und Helium-Lampen mit NIST-Intensitaeten ("Strong Lines", Handbook of Basic Atomic Spectroscopic Data).
- Oberflaeche: Wellenansicht (Knopf "Wellen" oder Taste W; Wellenlaenge stark vergroessert, im Glas kuerzer), Lichtpulse laufen im Glas mit c/n, Messanzeigen fuer Fotozelle und Ziele, Helligkeit jetzt linear verstaerkt (Farbmischungen stimmen).
- 15 Aufbauten (neu: Regenbogen echt, Abendrot, Fluoreszenz, Photoeffekt, Kalkspat, Linsenbild, Michelson) und 6 Raetsel (neu: Ein Viertel, Farbwechsel, Dunkel), alle im Browser mit einer Loesung geprueft.

## Nachtrag 2026-12-10 (spät): Light Lab spektakulärer

- Licht-Rendering: Leuchtschicht in halber Auflösung, zweimal weichgezeichnet additiv (Bloom); weißer Kern bei sehr hellem Licht; Glas glimmt, wo Licht darin läuft; Auftreffpunkte leuchten auf; Lichtnebel (520 Staubteilchen, die nur im Strahl aufleuchten); Strahlkopf beim Zünden; Vignette.
- Einstieg: großes "LIGHT", Buchstaben steigen auf, ein weißer Strahl fährt durch und zerfällt in Farben; danach fallen die Bauteile federnd auf den Tisch und das Licht zündet. Bei reduced-motion entfällt das.
- Lichtshow (Knopf oben links): vier automatische Szenen à 14 s im Vollbild mit großer Überschrift (Prisma im Sonnenlicht, Spiegelkabinett, Wellen in Farbe, Ein Strahl wird zwei). Klick oder Esc beendet sie und stellt den vorherigen Aufbau wieder her.
- Bedienung: Bauteile direkt aus der Leiste auf den Tisch ziehen; Rückgängig (Knopf ↶ oder Strg+Z, 80 Schritte); Winkelanzeige mit Bogen beim Drehen; Regenbogen-Aufbau jetzt mit Schwerflintglas (SF11) für einen breiteren Fächer.

## Nachtrag 2026-12-10 (Nacht): EM Spectrum

- Neuer Navigationspunkt "EM Spectrum" (`web/js/spektrum.js`): Regler über 17 Zehnerpotenzen (1 km bis 10 fm) mit den sieben Bändern, Merkpunkten (MRT, UKW, 21-cm-Linie, Mikrowellenherd, Urknall-Echo, CO₂, Körperwärme, H-α, Na, Lyman-α, Cu-Kα, 511 keV, Co-60, 20 MeV) und dem Atmosphärenfenster.
- Große Bandüberschrift in der Bandfarbe, Wellenlänge/Frequenz/Energie (echte Werte), animierte Welle mit Größenvergleich, Karte "Was macht es mit Materie?" mit Schema-Animation (Antenne, drehende Wassermoleküle, schwingendes CO₂, Elektronensprung, Photoeffekt, innere Schale, Paarbildung) und Texten zu Herkunft, Nutzen, ionisierend ja/nein.
- Knöpfe zu echten Versuchen: Photon der gewählten Energie auf ein H-Atom bzw. auf drei C-12-Kerne (ab 100 keV) in der Kammer; 250–1000 nm zusätzlich als Laser auf die Fotozelle im Light Lab.
- Im Browser geprüft: rotes Licht geht durch H, 10,2 eV wird absorbiert und wieder ausgesandt, 20 eV ionisiert, 50 keV geht durch, 20 MeV auf C-12 gibt Paarbildung und Zerlegung in drei Alphateilchen.

## Nachtrag 2026-12-10 (Nacht): Leuchtröhre

- Kern (Helfer): Ne, He, Ar mit NIST-Niveaus und Kaskaden, Stoßionisation (Lotz-Form) und Stoßabregung, homogenes Feld `aw_feld(volt)` mit Elektroden (Anode zählt Strom, Kathode neutralisiert Ionen), Szenen roehre_ne/he/ar/h/na/hg/mix und leuchtstoff. 27 Prüftests + 22 Optik-Tests + Belastungstest grün.
- Oberfläche: Spielwiese "Leuchtröhre" (Experiments): Gas wählen, Spannung 0–150 V, Strom-Anzeige, Glasrohr mit Elektroden; das Rohr leuchtet in der Mischfarbe der tatsächlich ausgesandten sichtbaren Photonen (über rund 8 s gemittelt), Spektrometer öffnet sich mit. Leuchtstoffröhre: das 254-nm-UV des Quecksilbers wird als Dreibanden-Leuchtstoff (611/544/450 nm) dargestellt (Darstellungstrick, der Kern rechnet nur das UV).
- Bekannte Lücken: Hg hat im Kern nur UV-Niveaus (die blauen/grünen Hg-Linien fehlen, die reine Hg-Röhre leuchtet deshalb unsichtbar); Penning-Ionisation (Ne*+Ar) fehlt; sichtbare Ausbeute bei Neon klein (rund 2 Photonen pro Sekunde), das Leuchten des Rohrs ist deshalb zeitlich gemittelt.
- Nachtrag: Hg mit sichtbaren Linien (404,7/407,8/435,8/546,1/577,0/579,1 nm, NIST), Penning-Ionisation (Ne*/He* + Ar), Elektronenzahl der Röhre per Regler (`aw_roehre_elektronen`, 6–60), Neon liefert rund doppelt so viel sichtbares Licht (Stufenanregung, Modell). 32 Prüftests + 22 Optik-Tests + Belastungstest grün.

## 2026-12-11 Prüflauf, Ausbau, Wellenmodus, heiße Kammer
- Prüflauf (58 Agenten): 25 bestätigte Funde in web/ eingebaut (Leeren setzt Welt neu, Lampe aus beim Szenenwechsel, UV erst ab 10 eV ionisierend, Wasserdampf-IR, Undo-Lücken, f≠0, Neutron-HWZ 10,2 min, s-Prozess, Kontraste, ARIA).
- He→Ne-Stoßübertrag (Prozess stossuebertrag, Szene roehre_hene, Ne-Niveaus 2s2/3s2 aus NIST).
- EM Spectrum: Wärmestrahlung (Planck, Wien, Stefan-Boltzmann, Glühfarbe).
- Light Lab: 3 Vorlagen, 2 Rätsel, Show 05; Erklärthemen Licht (erklaereThema) eingebunden.
- Wellenmodus: 2D-FDTD (kern/src/wellen.rs, PML), Umschalter Strahlen|Wellen, 5 Wellen-Vorlagen, Darstellungstrick ×75 000; Tests kern/tests/wellen.rs (8).
- Fusion: kein Compoundkern über Z = 118; A ≤ 20 nur mit gemessener Masse (kein ²He mit −37 MeV).
- Heiße Kammer: virtuelle W zerfallen sofort, Energiezähler aus Ruhemassen-Bilanz statt Q-Summe, Wärmebad getrennt, feinere Schritte bei engen Coulomb-Begegnungen.
- Stand: bauen.cmd grün (optik 22, pruefung 41, stress 1, wellen 8), Atomwerk.exe neu.
- Offen: Photodesintegration im thermischen Gleichgewicht; Wien-Beschriftung überlappt Hinweis; Wellenmodus nur eine Farbe.

## 2026-12-23 Photonenbad, weißes Licht als Welle, Wien-Beschriftung

- **Thermisches Photonenbad** (welt.rs, photo.rs): Planck-Photonen n_γ = 2ζ(3)/π²·(kT/ħc)³, Wand als schwarzer Körper, Photodesintegration als Ratengleichung ab der Abtrennschwelle. Darstellungstricks: BAD_ZEITRAFFER 1e5, max. 120 sichtbare Badphotonen, ab 300 Materie-Körpern keine neuen Zerlegungen. Prüfer-Fixes: Riesendipolresonanz-Höhe jetzt flächentreu (TRK×1,2; vorher ~9× zu groß), Deuteron echte Bethe-Peierls-Form, Körpergrenze zählt Badphotonen nicht mit. Tests nse_a–c.
- **Wellenmodus mehrfarbig** (wellen.rs, wasm, kern.js, labor.js): bis 3 Farbkanäle, Dispersionsausgleich, Quellgewinn-Ausgleich je Wellenlänge (vorher Blaustich ×1,96). Vorlagen W06 Doppelspalt weiß, W07 Prisma als Welle. Tests i–l (Streifenverhältnis 0,2 % Abweichung). Bild DOKU/wellen-weiss.jpg.
- **Wien-Beschriftung** (spektrum.js): gestufte Kürzung, 0 Überlappungen bei 375/768/1024/1440 px.
- Offen: heiss_e (Uran 2 MeV) wächst auf ~1000 Körper (Abdampfketten, Paarplasma); SCHNITTSTELLE.md für aw_wellen_*_k nachtragen; wellen-prisma.jpg stammt von vor dem Farbausgleich.
- bauen.cmd: optik 22, pruefung 44, stress 1, wellen 12 grün; Atomwerk.exe 23.12. 09:05.

## 2026-12-23 (Trupp C) Heiße Kammer begrenzt, Doku nachgetragen
- **heiss_e (6 U-235, kT = 2 MeV):** gemessen, woher die Körper kamen: nach 1500 Schritten 1053 Körper (374 γ, 337 p, 150 n, 124 e±, 27 α, 20 ν). Ursachen: Gammas der Abregung und Neutrinos flogen bis zum doppelten Kammerabstand weiter, Spalt- und Compoundkerne dampften nach Photoabsorption und Einfang immer weiter Nukleonen ab, dazu Paarbildung am Kernfeld (~Z²). Das Paarplasma war also nicht der Hauptgrund.
- **Neu (welt.rs `waende`):** Die Wand der Thermokammer ist schwarz: Photonen und Neutrinos verlassen die Kammer schon an der Wand. Über `BAD_KOERPER_MAX` = 300 Materie-Körpern lässt sie leichte Teilchen (A ≤ 4, Leptonen, Mesonen) hinaus (Überdruckventil, Darstellungstrick). Beides wird als entwichen gebucht, die Erhaltungssätze bleiben exakt (heiss_e |ist−soll| max 0,004 MeV).
- Ergebnis: heiss_e 303–323 Körper statt 1053; Einzellauf (Diagnose) 1197 s → 264 s, alle heiss_/nse_/t_keine_ueberschweren zusammen 256 s. Hinweis am Temperaturregler (app.js) nennt das Ventil.
- Doku: SCHNITTSTELLE.md (aw_wellen_* inkl. Farbkanäle/*_k, kern.js wellen*), PHYSIK.md (Photonenbad: Formeln, Zeitraffer, Grenzen; Wellenmodus: Farbkanäle, Dispersionsausgleich, Quellgewinn). DOKU/wellen-prisma.jpg mit dem aktuellen Kern neu.
- pruefung 44/44 grün (225 s).

## 2026-12-23 Wellenwanne, Hertzscher Dipol, Einzelphotonen, heiße Kammer entschärft

- **Ripple Tank** (kern/src/wasserwellen.rs, web/js/wanne.js, css/wanne.css): 7 Versuche (Wanne, Interferenz, Doppler, Mach-Kegel, Huygens-Spalt, Doppelspalt, stehende Seilwelle). c aus echter Dispersionsrelation, Gitter nicht dispersiv (Modell). Tests kern/tests/wanne.rs (7). Bild DOKU/wanne-doppler.jpg.
- **Wellenmodus:** W08 Hertzscher Dipol (TE-Polarisation, E/B-Umschalter, Polardiagramm gegen sin²θ), W09 Doppelspalt mit einzelnen Photonen (Born-Regel, Welcher-Weg-Detektor). Bisherige Vorlagen bitgleich. Tests m–p. Bilder wellen-dipol.jpg, wellen-photonen.jpg, wellen-prisma.jpg (neu).
- **Heiße Kammer:** Wand schwarz für γ/ν, Überdruckventil ab 300 Materie-Körpern (Darstellungstrick); heiss_e 1053 → ~320 Körper, 4,5× schneller.
- Doku: SCHNITTSTELLE, PHYSIK, FAHRPLAN nachgetragen.
- Offen: γγ → e⁺e⁻ fehlt (Positronen nicht im Gleichgewicht); Mach-Kegel bei Ma 1,5 mit Erreger 2,6° zu schmal (Gitter); Brechung in der Wanne, Mehrfachspalt; Uran bei 2 MeV im Browser zäh.
- bauen.cmd: optik 22, pruefung 44, stress 1, wanne 7, wellen 16 grün; Atomwerk.exe neu.

## 2026-12-23 (Trupp A + Gegenprüfer) Radar-Kern: Rückstreuquerschnitt
- **kern/src/radar.rs:** monostatisches RCS aus Dreiecksfacetten. Flächen: Physikalische Optik mit exaktem Facettenintegral (Gordon), Rückseiten- und (nicht konvex) Strahltest. Kanten: PTD nach Ufimzew (Randwellen f−f⁰, HH/VV getrennt; schräger Einfall Modell nach Ryan/Peters). Mehrfachreflexion: SBR mit Polarisationsdrehung. Material: Metall, Absorber (fester Reflexionsfaktor, Modell), Dielektrikum (Fresnel-Halbraum, Modell). Kugel zusätzlich exakt (Mie). Vorlagen 0–7 (7 = Kegel). Exporte `aw_radar_*`, kern.js `radar*` (SCHNITTSTELLE.md).
- Tests kern/tests/radar.rs 12/12 grün: Platte 0,00 dB, erste Nullstelle 1,720° (soll asin(λ/2a) = 1,718°; λ/a wäre bei Rückstreuung die zweite), Kugel ≤ 0,4 dB, Mie = Rayleigh 9(ka)⁴, Resonanz ka 1,03 / 3,655, Dieder +0,13/+0,21 dB, Tripel −0,48 dB, Absorber exakt −20 dB, Tarnkörper 37,0 (HH) / 25,5 (VV) dB unter Rundkörper, Radargleichung −82,98 dBm.
- Gegenprüfung: Mie-Reihe mit scipy unabhängig nachgerechnet (gleich auf 4 Stellen), Kegel-Nasenecho −10,62 dBsm stimmt mit der PTD-Ringformel 4πa²·((f−g)/2)² überein, Kegel-Boden 23,4 dBsm = 4π(πr²)²/λ², Zylinder-Deckel 15,1 dBsm (soll 15,3).
- WASM-Zeiten radarPolar(0, 360) bei 10 GHz: Tarnkörper ~1 ms, Kugel 1 m ~120 ms, Dieder ~140 ms, Rundkörper ~520 ms (nicht in jedem Bild neu rechnen).
- Offen: PO bei kleinem ka falsch (Kugel 1 m bei 0,1 GHz: PO −1,8 dBsm, Mie +4,6 dBsm) → Mie als Vergleich zeigen; keine Ecken-, Kriech- und Wanderwellen.

## 2026-12-23 (Trupp C) Paarplasma γγ ↔ e⁺e⁻, Brechung und Gitter in der Wellenwanne
- **Breit-Wheeler** (photo.rs, Prozess `breit_wheeler`, regelwerk.rs): exakter Querschnitt, Maximum 17,006 fm² bei s = 1,968·4m². e⁺e⁻-Vernichtung jetzt exakt nach Dirac (vorher bei kleiner Energie Faktor 2 zu groß).
- **Paarplasma im Wärmebad** (welt.rs `paar_bad_schritt`, `PaarRate`): thermische Bildungsrate aus dem Planck-Bad mit Pauli-Blockade, Vernichtung ins Bad aus dem detaillierten Gleichgewicht; Zeitraffer wie BAD_ZEITRAFFER; neues Paar 60 fm getrennt (Darstellungstrick, Coulomb-Arbeit vom Wärmebad gebucht). Ergebnis kT = 2 MeV: nse_e 7,12 Positronen gegen Fermi-Dirac 7,27; heiss_e 55,2 gegen 53,6 (vorher 5 gegen ~12), 316 Körper (max 340), 222 s.
- **Wellenwanne:** Untiefe (Tiefenkarte, c(h) aus der Dispersion, η_tt = ∇·(c²∇η)), Lock-in-Messung, Fernfeld per Winkelspektrum. Neue Vorlagen 07 „Brechung an der Untiefe“ (α₁, h₂ regelbar; Snellius gerechnet gegen gemessen) und 08 „Viele Spalte“ (N = 2…8, g regelbar, Schirm im Unendlichen); Werkzeug „Untiefe“ im freien Versuch; Seilwelle jetzt 09. Bild DOKU/wanne-brechung.jpg, wanne-gitter.jpg.
- Tests: pruefung 46/46 (neu nse_d, nse_e; heiss_e prüft Positronen ±30 %), wanne 9/9 (neu sechs_brechung: α₂ auf ≤ 0,75°, sieben_gitter: Maxima ≤ 0,58°).
- Offen: pruefung dauert jetzt 490 s statt ~225 s, vor allem heiss_d (20000 Schritte mit Paarplasma, e±-Bahnen mit Coulomb-Teilschritten); nse_c prüft die Wandbilanz ohne Paarplasma (mit Paaren 3e-4 MeV Integrationsfehler).

## 2026-12-23 Stufe 3 Radar, Paarplasma, Wanne: Brechung und Gitter

- **Radar Lab** (kern/src/radar.rs, web/js/radar.js, radar-rechner.js, css/radar.css): RCS aus Physikalischer Optik (Gordon), Kantenbeugung nach Ufimzew (PTD, HH/VV), SBR-Mehrfachreflexion, Mie-Kugel, Absorber/Dielektrikum (Fresnel). Vorlagen Platte, Kugel, Zylinder, Dieder, Tripelspiegel, Facetten-Tarnkörper, Rundkörper, Kegel. Oberfläche: Messkammer 3D, Polardiagramm mit Vergleich, Radargleichung mit kTBF/Albersheim/R_max, Radarschirm mit Doppler. Tests radar.rs (12), Lehrbuchwerte alle innerhalb 0,5 dB; Tarnkörper 25–37 dB unter Rundkörper. Hinweis: erste Plattennullstelle in Rückstreuung bei sinθ = λ/(2a). Bilder radar-polar.jpg, radar-schirm.jpg (Echo dort noch ~0,8 km zu nah, vor Fix).
- **Paarplasma:** Breit-Wheeler γγ→e⁺e⁻ und exakte Vernichtung im Bad (Pauli-Blockade, detailliertes Gleichgewicht); Positronen in heiss_e 55 gegen Fermi-Dirac 54. Tests nse_d, nse_e.
- **Wanne:** Brechung an Untiefe (Snellius gemessen), Gitter mit N = 2…8. Bilder wanne-brechung.jpg, wanne-gitter.jpg.
- Offen: Kegel-Vorlage noch kein Chip in der Oberfläche; Rundkörper-Polar ~0,5 s; Bad-Tests nicht bitgenau wiederholbar (HashSet-Reihenfolge vermutet); pruefung-Suite jetzt ~8 min.
- bauen.cmd: optik 22, pruefung 46, radar 12, stress 1, wanne 9, wellen 16 grün; Atomwerk.exe 16:50.

## Supernova, Radiokarbon, Wiederholbarkeit (Nachtrag 2026-12-23, Trupp C)
- **Supernova: Gold schmieden** (Spielwiese): Reaktionsnetz Fe…Pu bis zur Abbruchkante (4719 Kerne), (n,γ) mit MACS (41 Ankerwerte KADoNiS, gerundet, sonst Systematik), (γ,n) per detailliertem Gleichgewicht, β⁻ mit NUBASE-Halbwertszeiten (fehlende aus Systematik, Modell), α ab Z 82, grobe Spaltung jenseits Pu (Modell). Massenmodell (12 Parameter, rms 1,41 MeV gegen 3262 Tabellenmassen) ausserhalb der Tabelle. Ergebnis (10²⁴ cm⁻³, 1,2 GK, 0,6 s Verweilzeit): Spitzen A = 78 / 128 / 195, Wartepunkte N = 50/82/126, 3,3 Au-197 je 1000 Fe. s-Prozess zum Vergleich bleibt am Tal (Spitzen 88/138/208). Bild supernova-gold.jpg.
- **Radiokarbon-Labor**: Kammer mit N-14 und Neutronen (¹⁴N + n → ¹⁴C + p, Q = 0,626 MeV), Zaehlrohr mit Poisson-Klicks, Fehlerbalken, Altersformel, Zerfall im Zeitraffer (400 Atome). T½ = 5700 ± 30 a (NUBASE2020). Kalibrierung nur als Hinweis. Bild radiokarbon.jpg.
- **welt.rs wiederholbar**: HashSet/HashMap → BTreeSet/BTreeMap; Test `welt_reproduzierbar_heisse_kammer` (bis 340 Koerper, bitgleich).
- Tests in pruefung.rs: nova_a…d, c14_a…c, welt_reproduzierbar.
- Gegenpruefung (2026-12-23): Das solare r-Muster (Vergleichskurve) mischte Element- und Isotopwerte, die Spitze bei A ≈ 130 lag gegen A ≈ 195 um Faktor ~3 zu hoch (z. B. A = 130: 10^0,65 statt 1,58, A = 133: Faktor 6). Ersetzt durch die Isotop-Residuen von Goriely 1999 (Standardwerte, Tab. 1 in Arnould, Goriely & Takahashi 2007, Phys. Rep. 450, 97), 111 Stuetzstellen, unsichere s-Kerne ausgelassen. Steckbrief der Nuklidkarte zeigte β⁺/EC- und α-Strahler als „stabil“ (z. B. ¹⁰⁹Cd, ²¹⁰Po); jetzt gemessene Gesamt-T½. Wartende Nova-Meilensteine werden beim Moduswechsel verworfen (knall.js: meilensteineVerwerfen). Szenentext Radiokarbon: 0,5-MeV-Neutronen als Darstellungstrick gekennzeichnet.

## Collider (Nachtrag 2026-12-23, Trupp B)
- **Collider** (Spielwiese „neue Teilchen aus Stoßenergie“; kern/src/beschleuniger.rs, web/js/beschleuniger.js, css/beschleuniger.css): e⁺e⁻, pp, pp̄ von 1 MeV bis 14 TeV (logarithmischer Regler, Voreinstellungen), fester Strahl im Vergleich. σ_μμ = 4πα²/(3s)·(ħc)²; γ/Z-Born mit gemessenen Z-Breiten und QCD-Faktor; Resonanzen ρ, ω, φ, J/ψ, ψ(2S), Υ(1S–4S) nach PDG (Strahlunschärfe Modell); WW, ZZ, ZH, γγ; pp aus Fits (COMPETE) und Tabellen (Modell). Ereignisse: Endzustand nach PDG-Verzweigungen, Phasenraum mit exakter Erhaltung (max. Abweichung 2·10⁻¹⁵), Zerfaelle mit echter Lebensdauer, vereinfachte Saiten-Hadronisierung (Modell). Detektor 2 T, Spuren r = p_T/(0,3 B), ECAL/HCAL-Tuerme, Myonkammern, fehlender Querimpuls; Querschnitt, Laengsschnitt, Vertex-Lupe. R(√s) mit eigener Messung, Massenhistogramme μμ/ee/γγ/4ℓ, Entdeckungen J/ψ, τ, Υ, Z, W, WW, t, H mit Geschichte.
- Tests kern/tests/beschleuniger.rs (9): σ_μμ(10 GeV) 0,8686 nb; Z-Spitze σ_had 41,54 nb; Schwellen; Erhaltung; K_S-Zerfallslaenge ⟨L/βγcτ⟩ 0,994; Z→μμ 91,25 GeV; fester Strahl 114,6 GeV bei 7 TeV; R-Stufen; R-Messung. Bilder collider-ereignis.jpg, collider-r.jpg.
- Gegenpruefung (2026-12-23): γ-Z-Interferenz in sigma_ferm_teile war um Faktor 4 zu klein (κ = 1/(16 sin²θ cos²θ) statt 1/(4 sin²θ cos²θ) bei v_f = T₃ − 2Q sin²θ, PDG); behoben, R(35 GeV) jetzt 3,88 (vorher 3,79). Handy: Massstabszeile oben statt abgeschnitten unten, √s-Zahl kleiner; R-Stufenbeschriftungen c/b ueberlappen nicht mehr. 9/9 Tests gruen.

## 2026-12-23 Elemente-Jagd, Collider, Supernova, Radiokarbon (Gesamtstand)
- Elemente-Jagd (web/js/jagd.js, Schlüssel `atomwerk.jagd.v1`, `window.atomwerkJagd`): zählt nur Kerne, die ein Ereignis der Kammer erzeugt; ein Element gilt erst ab T½ ≥ 10⁻¹⁴ s (IUPAC/IUPAP 1991), kürzere landen nur in der Nuklidsammlung. Periodensystem, Nuklidkarte mit echten Funden, Tipps mit geprüfter Ladungs-/Nukleonenbilanz für Z 1–118.
- Radar: Chip „08 Spitzer Kegel“, Kommentar zur Nullstelle sin θ = λ/(2a) korrigiert, radar-schirm.jpg neu.
- Collider (kern/src/beschleuniger.rs, 9 Tests), Supernova r-Prozess und Radiokarbon (nukleosynthese.rs, radiokarbon.rs, 8 neue pruefung-Tests), welt.rs auf BTreeSet/BTreeMap (heiße Kammer bitgleich wiederholbar).
- Offen: Navigation bei 1024 px zu eng; Feier-Karten überdecken kurz andere Ansichten; ISR fehlt (Z-Spitze 41,5 statt ~30 nb); J/ψ fehlt im pp-Myonspektrum (p_T-Schnitt); pp-Stöße ~8 ms im Browser.
