# Atomwerk: Architektur

Atomwerk ist eine Physik-Simulation von Elementarteilchen, Atomkernen und Atomen. Dieses Repository enthaelt den
**Physik-Kern** und eine duenne Huelle; die WebGL-Oberflaeche wird getrennt auf der Schnittstelle (SCHNITTSTELLE.md) gebaut.

## Cargo-Workspace

| Ordner | Aufgabe |
|---|---|
| `kern/` | Bibliothek, reine Physik, keine Abhaengigkeiten, plattformneutral (`std` nur fuer Rechnen/Text) |
| `daten/werkzeug/` | Liest `daten/roh/ground_states.csv` (IAEA LiveChart) und erzeugt `kern/src/daten/nuklide_tabelle.rs` (3386 Nuklide) |
| `wasm/` | cdylib mit C-ABI (`extern "C"`, `#[no_mangle]`) um `kern::api::Atomwerk` |
| `starter/` | `Atomwerk.exe`: nur `std`; bettet `web/` per `build.rs` + `include_bytes!` ein, HTTP auf 127.0.0.1, oeffnet den Browser, beendet sich 15 s nach dem letzten Ping `/lebt` |
| `web/` | `atomwerk.wasm`, `js/kern.js` (Bruecke, ES-Modul), `test.html` |
| `DOKU/` | diese Dokumente |

`bauen.cmd` baut alles in der Reihenfolge Datenwerkzeug, Kern-Tests, wasm (nach `web/`), Starter.
Es werden keine externen Crates verwendet.

## Module im Kern (`kern/src`)

- `typen`: Konstanten, `Herkunft` (Gemessen / Gesetz / Modell(Name)), Zufall (splitmix64), Vierervektor `V3` (E,px,py), JSON-Schreiber.
- `teilchen`: Katalog (75 Eintraege inkl. Antiteilchen) aus einer Textzeilen-Tabelle mit PDG-Werten; Ladung und Baryonenzahl der Hadronen werden aus dem Quarkinhalt berechnet.
- `nuklide`: Tabellenzugriff per (Z,N), Kernmassen (Messung, sonst Weizsaecker), Separationsenergien, Radien, Steckbrief, Nuklidkarte.
- `koerper`: `Art` (Kern oder Teilchen), `Produkt`, `Posten` (Erhaltungsgroessen), `Koerper` der Kammer.
- `erhaltung`: die zentrale Pruefung. Jeder Prozess laeuft durch `pruefe` (Ladung, Baryonenzahl, Leptonenzahl je Familie, Energie, Impuls).
- `kinematik`: relativistische Mehrkoerper-Zerlegung (2D), Beta-Spektrum mit Fermi-Funktion.
- `zerfall`: Zerfallsarten und Kanaele eines Kerns mit Q-Werten aus Atommassen. `compound`: Abregung angeregter Kerne (Weisskopf-Ewing, Gamma, Spaltung). `spaltung`: Barriere und Fragmentverteilung.
- `atom`: Huelle (Madelung + Ausnahmen), Ionisierungsenergien, wasserstoffartige Orbitale (Stichproben), Spektrallinien.
- `quark`: Innenleben eines Hadrons (Farbe, Gluonen, Saite).
- `regelwerk` + `prozesse/`: Erweiterbarkeit (siehe unten).
- `welt`: die Kammer. `reaktion`: Vorschau der Kanaele. `szenen`: fertige Versuche, gefuehrte Schrittfolgen, Bindungskurve.
- `api`: Fassade (`Atomwerk`) fuer wasm und eine spaetere DLL.

## Erweiterbarkeit: neuer Prozess

1. Neue Datei `kern/src/prozesse/<name>.rs` mit einer Struktur, die den Trait `Prozess` implementiert
   (`name`, `beschreibung`, `herkunft`, optional `einzeln` fuer spontane Ausgaenge und `paar` fuer Treffer zweier Koerper).
2. In `prozesse/mod.rs` die Zeile `pub mod <name>;` ergaenzen.
3. In `Regelwerk::standard()` eine Zeile `r.registriere(Box::new(<name>::<Struct>));` einfuegen.

Ein Prozess liefert `Kandidat`en (Produkte, Q, Gewicht, Kinematik, Herkunft). Die Kammer wuerfelt, platziert die Produkte,
verteilt Energie und Impuls und prueft alles durch `erhaltung::pruefe`; verletzt ein Kanal einen Erhaltungssatz, wird er verworfen
und gezaehlt. Prozesse lassen sich einzeln an- und abschalten (`aw_prozess`).

## Die Kammer (`welt`)

2D-Ebene, Koerper mit Ort, relativistischem Impuls, Anregung, Elektronenzahl, eigener Zerfallsuhr. Kraefte: Coulomb (weichgezeichnet,
Epsilon 0,5 fm), optionales Magnetfeld senkrecht zur Ebene (Boris-Drehung), Kernkraft nur als Ausloeser (Kontaktradius, Tunnel-Umkehrpunkte).
Integration: Leapfrog mit adaptiver Schrittweite. Die Energiebuchhaltung enthaelt die Coulomb-Feldenergie zwischen allen Paaren;
bei jedem Prozess wird die Feldenergie vor und nach dem Prozess verbucht, damit die Gesamtenergie erhalten bleibt.
Zwei Uhren: Bewegungszeit (fm/c) und Zerfallsuhr (echte Bewegungszeit des Schritts plus einstellbare Beschleunigung in s/Schritt).
Zufall: eigener PRNG mit Startwert, gleicher Startwert ergibt gleichen Verlauf.

## Native DLL fuer C# (PrimSieb) – nicht gebaut, nur beschrieben

Die C-ABI aus `wasm/src/lib.rs` ist plattformneutral. `cargo build -p atomwerk_wasm --release` (Host-Ziel, ohne `--target`) erzeugt
`atomwerk_wasm.dll` mit denselben Funktionen (`aw_neu`, `aw_schritt`, `aw_hinzu`, ...). In C# per `[DllImport("atomwerk_wasm")]`
einbinden: Zahlen direkt, Text ueber den Eingabepuffer (`aw_eingabe(len)` liefert die Adresse, UTF-8 hineinkopieren) und
Ausgabepuffer (`aw_ausgabe_ptr()` plus die zurueckgegebene Laenge). Geteilter Speicher (`aw_ints_ptr`, `aw_floats_ptr`) ist dann ein
normaler nativer Zeiger (`Marshal.Copy` oder `Span<T>`). Es gibt genau eine globale Instanz; fuer mehrere Instanzen muesste man
`INST` in einen Handle verwandeln.
