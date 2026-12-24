# Atomwerk – Gestaltungsrichtung

Stand 2026-12-08, zweite Fassung. Der Nutzer wünscht einen Stil in der Art der Erklärvideos von „Kurzgesagt – In a Nutshell“. Das ersetzt die erste, einfarbige Richtung (Blasenkammer in Schwarz-Weiß + Blau).

**Inspiration, keine Kopie:** Wir übernehmen die Haltung (flach, farbig, freundlich, klar), nicht deren Figuren, Vögel, Logo, Bilder, Schrift oder konkrete Szenen. Alles wird selbst gezeichnet.

Bautyp: Bühne. Kein Seiten-Scroll, die Szene füllt den Schirm, Bedienung liegt am Rand.

## Was den Stil ausmacht
- **Flache Formen ohne Konturlinien.** Alles besteht aus einfachen, runden Geometrien: Kreise, Kapseln, weiche Ecken.
- **Zwei-Ton-Schattierung.** Jede Form hat eine Grundfarbe, eine dunklere Sichel als Schatten und einen kleinen hellen Glanzpunkt. Keine weichen 3D-Verläufe, kein Glas.
- **Tiefer, dunkler Hintergrund in Schichten.** Nachtblau bis Violett, aus mehreren flachen Ebenen (ferne Sterne, Nebelflecken als weiche Flächen, Staubpunkte), die sich bei Bewegung leicht gegeneinander verschieben.
- **Kräftige, satte Farben, die etwas bedeuten.** Leuchten als weicher Schein um helle Dinge (additiv), sparsam.
- **Weiche, federnde Bewegung.** Dinge ploppen auf, wackeln nach, verschmelzen mit einem kleinen Stauchen und Strecken.
- **Freundlich, aber nicht kindisch.** Die Physik bleibt ernst; die Form macht sie zugänglich.

## Farbe
Hintergrund: `#0f1033` (Nacht) → `#1b1650` → `#2a1a66` (Violett), in Flächen, nicht als weicher Verlauf.

Teilchen bekommen feste Farben, überall gleich (Kammer, Tafel, Gleichungen, Nuklidkarte):

| Was | Farbe | Form |
|---|---|---|
| Proton | Korallrot `#ff5a5f` | Kugel mit „+“ |
| Neutron | Graublau `#8fa3c8` | Kugel ohne Zeichen |
| Elektron | Sonnengelb `#ffd23f` | kleine Kugel mit „−“, zieht Schweif |
| Positron | Gelb mit rotem Kern | kleine Kugel mit „+“ |
| Photon / γ | Weißgelb `#fff4b8` | Wellenpaket mit Schein |
| Neutrino | Türkis `#3ee6c1`, halb durchsichtig | winziger Geist-Punkt |
| Myon, Tauon | Orange `#ff9a3c`, dunkleres Orange | größere Elektron-Geschwister |
| Quarks | Farbladung: Rot `#ff4d6d`, Grün `#3ddc84`, Blau `#4da3ff` | Tropfen im Nukleon |
| Gluon | zweifarbige Feder zwischen Quarks | |
| W, Z | Magenta `#e056fd` | kurzlebige, pulsierende Blase |
| Higgs | Gold `#ffc857` | Blase mit Ring |
| Antiteilchen | gleiche Farbe, gestreift | |
| Energie (MeV) | Weißgelb, als Funken und Zahl | |

Oberfläche: Tafeln in `#191a4a` mit hellerer Kante, Text in Cremeweiß `#f6f1e7`, eine Bedienfarbe Türkis `#3ee6c1` für alles Anklickbare.

## Schrift
- Überschriften und große Symbole: rund und fett. Systemschrift-Kette `"Bahnschrift", "Segoe UI Variable Display", "Arial Rounded MT Bold", sans-serif`, fett, leicht enger Buchstabenabstand.
- Fließtext: `"Segoe UI Variable Text", "Segoe UI", sans-serif`, mindestens 14 px.
- Zahlen und Gleichungen: `"Cascadia Mono", Consolas, monospace`.
- Keine Web-Schriften laden.

## Aufbau
- **Szene** randlos: die Kammer bzw. der Stern, der Reaktor, das Innere eines Protons.
- **Links: Baukasten.** Teilchen als runde Knöpfe in ihrer Farbe (Standardmodell als Tafel aufklappbar), darunter Kerne. Ziehen in die Szene erzeugt das Teilchen.
- **Unten: Erzählleiste.** Große, kurze Sätze erklären, was gerade passiert ist, mit der Reaktionsgleichung in Schulschreibweise und farbigen Teilchen-Symbolen. Daneben das Protokoll.
- **Rechts: Steckbrief** des angewählten Körpers und Regler (Temperatur, Magnetfeld, Zeit, Schussenergie) als dicke, runde Schieber mit sichtbarer Zahl.
- **Nuklidkarte** als aufklappbare Sammelkarte: entdeckte Kerne farbig, unbekannte als dunkle Felder.
- Jede Zahl zeigt auf Wunsch ihre Herkunft (gemessen, Gesetz, Modell) als kleines Zeichen.

## Darstellung der Physik
- **Kerne** sind sichtbare Haufen aus roten und graublauen Kugeln, die leicht wabern (Tröpfchen). Große Kerne zeigen die äußeren Nukleonen, die Zahl steht daneben.
- **Fusion:** zwei Haufen drücken gegen die Coulombwall (sichtbar als heller Rand, der sich eindellt), tunneln, verschmelzen mit einem Plopp; Energie fliegt als Funken und Photon davon, die MeV-Zahl zählt hoch.
- **Spaltung:** Tropfen streckt sich, schnürt ein, reißt; Neutronen spritzen heraus.
- **Betazerfall:** ein Neutron wechselt die Farbe zu Rot, eine magentafarbene W-Blase platzt in Elektron und Neutrino.
- **Atom-Ebene:** Elektronen als weiche gelbe Wolke (Aufenthaltswahrscheinlichkeit), nicht als Planetenbahnen; der Schulvergleich „Schalen“ ist als Ansicht zuschaltbar.
- **Quark-Ebene:** im Nukleon drei Tropfen in Rot, Grün, Blau, verbunden durch federnde Gluon-Bänder.
- **Zoom durch die Maßstäbe:** Stern → Plasma → Atom → Kern → Quarks, mit Maßstabsleiste.
- **Stern-Modus:** Stern als große, flache Scheibe mit Schichten; innen läuft sichtbar die Fusion.

## Bewegung
- Ein Takt (requestAnimationFrame), geglättete Werte, nur Canvas/WebGL und transform/opacity.
- Aufploppen mit Überschwingen (ca. 250 ms), Verschmelzen mit Stauchen/Strecken, Hintergrund-Parallaxe sehr langsam.
- `prefers-reduced-motion`: kein Wackeln, keine Blitze, harte Zustandswechsel.

## Verständlichkeit (Nutzer: Oberstufe, Q13 Gymnasium Bayern, Thema Kernfusion in Sternen)
- Einstieg über **Versuche** statt über Regler: „Wie die Sonne leuchtet (pp-Kette)“, „CNO-Zyklus“, „Heliumbrennen (3α)“, „Warum bei Eisen Schluss ist“. Jeder Versuch läuft in Schritten, die man einzeln weiterklickt.
- Zwei Stufen: **Einfach** (wenige Regler, Klartext) und **Genau** (alle Werte, Herkunft, Prozesse an/aus). Start in „Einfach“.
- Jede Reaktion erscheint als Gleichung in Schulschreibweise (Massenzahl oben, Ordnungszahl unten) plus ein Satz in Alltagssprache: was passiert ist und warum Energie frei wird (Massendefekt, E = mc²).
- Schulbegriffe verwenden: Massendefekt, Bindungsenergie pro Nukleon, Coulombwall, Tunneleffekt, Halbwertszeit, Nuklidkarte. Fachwort beim ersten Auftreten kurz erklären (antippen = Erklärung).
- Kurve der Bindungsenergie pro Nukleon als eigenes kleines Diagramm.
- Nichts verstecken, was stimmt, aber nichts zeigen, was man nicht gerade braucht.

## Nicht machen
Fremde Figuren oder Motive nachzeichnen, Konturlinien, Glasflächen, weiche bewegte Farbverläufe, Standard-Dashboard mit grauen Karten, Icons aus Fertig-Bibliotheken, winziger Text.
