// Light Lab: optischer Tisch zum Spielen. Physik im Rust-Kern (aw_optik), hier nur Bedienung und Bild.
// Leitidee: Im Labor ist es dunkel. Die einzige Farbe kommt vom Licht selbst.
import { farbe, rgb, nmText, bereich } from './licht.js';
import { meilenstein } from './knall.js';

const TB = 1200, TH = 700;                       // Tischgroesse in mm
const RAD = Math.PI / 180, ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
const GLAS = ['BK7 · Kronglas', 'F2 · Flintglas', 'SF11 · Schwerflint', 'Wasser', 'Diamant', 'Quarzglas'];
const SPEKTRUM = ['Sonne', 'Wasserstoff', 'Natrium', 'Quecksilber', 'Neon', 'Helium', 'Glühlampe'];
const TYP = { laser: 1, lampe: 2, spiegel: 3, hohlspiegel: 4, linse: 5, prisma: 6, block: 7, filter: 8, pol: 9, spalt: 10, schirm: 11, ziel: 12, wand: 13, strahlteiler: 14, tropfen: 15, streu: 16, leucht: 17, zelle: 18, kalkspat: 19, pfeil: 20, dipol: 22 };
const KATHODE = ['Cäsium', 'Kalium', 'Natrium', 'Zink', 'Kupfer', 'Platin'];

// ---------- Werkzeuge: Name, Startwerte, Regler, Erklaerung ----------
const W = {
  laser: { name: 'Laser', neu: { nm: 632.8, pol: null, breite: 0, strahlen: 1 },
    was: 'Ein Laser sendet Licht einer einzigen Wellenlänge als schmalen, geraden Strahl.', tipp: 'Stell die Farbe ein. Der klassische rote Helium-Neon-Laser hat 632,8 nm.', echt: 'Supermarktkassen, Glasfaser-Internet, Laserpointer.' },
  lampe: { name: 'Lampe', neu: { spektrum: 0, breite: 30, strahlen: 5, div: 0 },
    was: 'Sonne und Glühlampe leuchten in allen Farben. Eine Gaslampe leuchtet nur in den Linien ihres Gases.', tipp: 'Schick das Licht durch ein Prisma oder ein Gitter, dann siehst du, welche Farben drinstecken.', echt: 'Natriumdampf-Straßenlampen leuchten gelb, Neonröhren rot.' },
  spiegel: { name: 'Spiegel', neu: { l: 120 }, was: 'Einfallswinkel gleich Ausfallswinkel.', tipp: 'Dreh ihn mit dem Mausrad oder mit Q und E.', echt: 'Periskope, Laserprojektoren, Teleskope.' },
  hohlspiegel: { name: 'Hohlspiegel', neu: { l: 140, f: 200 }, was: 'Ein gewölbter Spiegel sammelt paralleles Licht im Brennpunkt.', tipp: 'Negative Brennweite: Wölbspiegel, er fächert das Licht auf.', echt: 'Große Teleskope sammeln Sternlicht mit Hohlspiegeln.' },
  linse: { name: 'Linse', neu: { l: 120, f: 200, glas: 0 }, was: 'Eine Sammellinse bündelt Licht im Brennpunkt, eine Zerstreuungslinse fächert es auf.', tipp: 'Blaues Licht wird etwas stärker gebrochen als rotes: Die Brennpunkte liegen nicht genau aufeinander (Farbfehler).', echt: 'Brillen, Kameras, dein Auge.' },
  prisma: { name: 'Prisma', neu: { s: 120, glas: 1 }, was: 'Glas bricht blaues Licht stärker als rotes (Dispersion). Darum zerlegt ein Prisma weißes Licht in einen Regenbogen.', tipp: 'Flintglas und Diamant streuen die Farben stärker auseinander als Kronglas.', echt: 'Regentropfen wirken wie kleine Prismen: der Regenbogen.' },
  block: { name: 'Glasblock', neu: { b: 200, h: 80, glas: 0 }, was: 'An Glas wird Licht gebrochen und ein kleiner Teil gespiegelt. Trifft es von innen zu flach auf die Wand, bleibt es ganz drin: Totalreflexion.', tipp: 'Schick einen Laser schräg in die Stirnseite eines langen Blocks.', echt: 'So läuft Licht durch Glasfaserkabel um die ganze Welt.' },
  filter: { name: 'Farbfilter', neu: { l: 100, nm: 530, bw: 40 }, was: 'Ein Farbfilter lässt nur einen Bereich von Wellenlängen durch und verschluckt den Rest.', tipp: 'Stell ihn vor eine weiße Lampe.', echt: 'Bühnenscheinwerfer, Sonnenbrillen, Kamerasensoren.' },
  pol: { name: 'Polfilter', neu: { l: 100, achse: 0 }, was: 'Licht ist eine Querwelle. Ein Polarisationsfilter lässt nur eine Schwingungsrichtung durch.', tipp: 'Zwei Filter hintereinander: Dreh einen, bis es dunkel wird (90°). Dazwischen gilt I = I₀·cos²φ.', echt: 'Sonnenbrillen gegen Spiegelungen, 3D-Kinobrillen, Handy-Displays.' },
  spalt: { name: 'Spalt · Gitter', neu: { l: 100, n: 2, b: 2, g: 10 }, was: 'Hinter engen Spalten breitet sich Licht als Welle aus. Wo Berg auf Berg trifft, wird es hell, wo Berg auf Tal trifft, dunkel.', tipp: 'Ein Gitter mit vielen Spalten trennt Farben sehr scharf: Damit misst man Spektren.', echt: 'Die Regenbogenfarben auf einer CD sind Gitterbeugung.' },
  schirm: { name: 'Schirm', neu: { l: 300 }, was: 'Hier siehst du, was ankommt: Farben, Streifen, Spektren.', tipp: 'Stell ihn quer in den Strahl.', echt: 'Fotofilm, Kamerasensor, Netzhaut.' },
  ziel: { name: 'Ziel', neu: { r: 18 }, was: 'Triff das Ziel mit Licht.', tipp: '', echt: '' },
  wand: { name: 'Wand', neu: { l: 120 }, was: 'Schluckt alles Licht.', tipp: '', echt: '' },
  strahlteiler: { name: 'Strahlteiler', neu: { l: 100, R: .5 }, was: 'Ein halbdurchlässiger Spiegel: Ein Teil des Lichts geht durch, der Rest wird gespiegelt.', tipp: 'Teile einen Laserstrahl und führe beide Hälften wieder zusammen. Dann überlagern sich die Wellen: hell oder dunkel, je nach Weglänge.', echt: 'Michelson-Interferometer, Gravitationswellen-Detektoren wie LIGO.' },
  tropfen: { name: 'Wassertropfen', neu: { r: 70, glas: 3 }, was: 'Ein Tropfen bricht Licht beim Eintritt, spiegelt es innen und bricht es beim Austritt wieder. Jede Farbe kommt unter einem etwas anderen Winkel zurück.', tipp: 'Beleuchte ihn mit Sonnenlicht in voller Breite. Das zurückkommende Licht häuft sich bei 42°: der Regenbogen.', echt: 'Darum steht ein Regenbogen immer gegenüber der Sonne.' },
  streu: { name: 'Luft · Nebel', neu: { b: 500, h: 160, k: 3, art: 0 }, was: 'Winzige Teilchen streuen Licht zur Seite. Luftmoleküle streuen Blau viel stärker als Rot (Rayleigh-Streuung, ∝ 1/λ⁴).', tipp: 'Schick weißes Licht der Länge nach hindurch: Seitlich leuchtet es blau, hinten kommt rötliches Licht an.', echt: 'Darum ist der Himmel blau und die Abendsonne rot. Nebel streut alle Farben gleich, deshalb ist er weiß.' },
  leucht: { name: 'Leuchtstoff', neu: { l: 100, kante: 430, aus: 520, ausbeute: .8 }, was: 'Ein Leuchtstoff verschluckt kurzwelliges Licht und leuchtet in einer längeren Wellenlänge (Fluoreszenz). Jedes Photon verliert dabei etwas Energie.', tipp: 'Beleuchte ihn mit dem violetten Laser (405 nm). Rotes Licht geht einfach hindurch.', echt: 'Textmarker, Sicherheitsmerkmale auf Geldscheinen, weiße LEDs.' },
  zelle: { name: 'Fotozelle', neu: { l: 80, kathode: 0 }, was: 'Licht schlägt Elektronen aus dem Metall (Photoeffekt). Ob das klappt, hängt nur von der Farbe ab, nicht von der Helligkeit.', tipp: 'Dreh die Wellenlänge des Lasers langsam hoch: Ab der Grenzwellenlänge fließt schlagartig kein Strom mehr, egal wie hell.', echt: 'Einstein bekam dafür 1921 den Nobelpreis. Solarzellen und Kamerasensoren nutzen den Photoeffekt.' },
  kalkspat: { name: 'Kalkspat', neu: { b: 160, h: 100, achse: 45 * RAD }, was: 'Ein Kalkspatkristall bricht Licht doppelt: Aus einem Strahl werden zwei, die senkrecht zueinander polarisiert sind.', tipp: 'Stell einen Polfilter dahinter und dreh ihn: Mal verschwindet der eine Strahl, mal der andere.', echt: 'Durch einen Kalkspat sieht man jede Schrift doppelt. Wikinger sollen damit die Sonne hinter Wolken gefunden haben.' },
  dipol: { name: 'Hertzscher Dipol', neu: { nm: 632.8, l: 44 }, was: 'Ein kurzer Stab, in dem Ladung hin und her schwingt: oben plus, unten minus, dann umgekehrt. Die beschleunigte Ladung strahlt eine elektromagnetische Welle ab, am stärksten quer zum Stab, längs des Stabs gar nicht.', tipp: 'Schalte zwischen E-Feld und B-Feld um. E liegt in der Tischebene, B steht senkrecht darauf. Weit weg laufen beide im Gleichtakt.', echt: 'Jede Antenne (Radio, WLAN, Handy) ist im Kern ein Dipol. Auch ein Atom, das Licht aussendet, strahlt wie ein winziger Dipol.' },
  pfeil: { name: 'Gegenstand', neu: { hoehe: 70, spektrum: 0, strahlen: 7, oeff: .12 }, was: 'Ein leuchtender Pfeil. Von jedem seiner Punkte gehen Lichtstrahlen in viele Richtungen.', tipp: 'Stell eine Linse davor und einen Schirm dahinter. Wo sich die Strahlen wieder treffen, entsteht ein umgekehrtes Bild (1/f = 1/g + 1/b).', echt: 'So entsteht das Bild in einer Kamera und auf deiner Netzhaut.' },
};
const REIHE = ['laser', 'lampe', 'pfeil', 'dipol', 'spiegel', 'strahlteiler', 'hohlspiegel', 'linse', 'prisma', 'block', 'tropfen', 'kalkspat', 'streu', 'filter', 'pol', 'spalt', 'leucht', 'zelle', 'schirm', 'wand', 'ziel'];
const de = (v, n = 0) => Number(v).toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n });
const REGLER = {
  laser: [['nm', 'Wellenlänge', 250, 1000, .1, v => nmText(v) + ' · ' + bereich(v)], ['breite', 'Bündelbreite', 0, 80, 1, v => de(v) + ' mm'], ['strahlen', 'Strahlen', 1, 9, 1, v => de(v)]],
  lampe: [['breite', 'Bündelbreite', 0, 120, 1, v => de(v) + ' mm'], ['strahlen', 'Strahlen', 1, 11, 1, v => de(v)], ['div', 'Auffächern', 0, 25, .5, v => de(v, 1) + '°', true]],
  spiegel: [['l', 'Länge', 30, 400, 1, v => de(v) + ' mm'], ['fein', 'Feinverschiebung', -1000, 1000, 1, v => de(v) + ' nm']],
  strahlteiler: [['l', 'Länge', 30, 300, 1, v => de(v) + ' mm'], ['R', 'gespiegelt', 0, 1, .01, v => de(v * 100) + ' %']],
  tropfen: [['r', 'Radius', 10, 200, 1, v => de(v) + ' mm']],
  streu: [['b', 'Länge', 50, 1000, 1, v => de(v) + ' mm'], ['h', 'Dicke', 20, 400, 1, v => de(v) + ' mm'], ['k', 'Streustärke', 0, 20, .1, v => de(v, 1) + ' pro m']],
  leucht: [['l', 'Länge', 30, 400, 1, v => de(v) + ' mm'], ['kante', 'schluckt unter', 300, 650, 1, v => nmText(v)], ['aus', 'leuchtet bei', 400, 750, 1, v => nmText(v)], ['ausbeute', 'Ausbeute', 0, 1, .01, v => de(v * 100) + ' %']],
  zelle: [['l', 'Länge', 30, 200, 1, v => de(v) + ' mm']],
  kalkspat: [['b', 'Breite', 40, 400, 1, v => de(v) + ' mm'], ['h', 'Dicke (Lichtweg)', 20, 300, 1, v => de(v) + ' mm'], ['achse', 'Optische Achse', -90, 90, 1, v => de(v) + '°', true]],
  pfeil: [['hoehe', 'Höhe', 10, 200, 1, v => de(v) + ' mm'], ['strahlen', 'Strahlen je Punkt', 1, 15, 1, v => de(v)], ['oeff', 'Öffnung', 1, 40, .5, v => de(v, 1) + '°', true]],
  hohlspiegel: [['l', 'Länge', 30, 300, 1, v => de(v) + ' mm'], ['f', 'Brennweite', -400, 400, 5, v => de(v) + ' mm']],
  linse: [['l', 'Durchmesser', 30, 250, 1, v => de(v) + ' mm'], ['f', 'Brennweite', -400, 600, 5, v => de(v) + ' mm']],
  prisma: [['s', 'Seitenlänge', 40, 260, 1, v => de(v) + ' mm']],
  block: [['b', 'Länge', 20, 1000, 1, v => de(v) + ' mm'], ['h', 'Dicke', 10, 300, 1, v => de(v) + ' mm']],
  filter: [['nm', 'Durchlass', 380, 750, 1, v => nmText(v)], ['bw', 'Breite', 5, 200, 1, v => de(v) + ' nm']],
  pol: [['achse', 'Durchlassrichtung', 0, 180, 1, v => de(v) + '°', true]],
  spalt: [['b', 'Spaltbreite', .3, 50, .1, v => de(v, 1) + ' µm'], ['g', 'Spaltabstand', .5, 100, .1, v => de(v, 1) + ' µm']],
  schirm: [['l', 'Länge', 50, 700, 1, v => de(v) + ' mm']],
  ziel: [['r', 'Größe', 6, 40, 1, v => de(v) + ' mm']],
  wand: [['l', 'Länge', 20, 700, 1, v => de(v) + ' mm']],
  dipol: [['nm', 'Wellenlänge', 380, 750, .1, v => nmText(v)]],
};
const PARAM_RAD = new Set(['div', 'achse', 'oeff']); // im Regler Grad, gespeichert rad

function datensatz(e) {
  const r = [TYP[e.typ], e.id, e.x, e.y, e.w, 0, 0, 0, 0, 0];
  const p = { laser: [e.nm, e.pol == null ? NaN : e.pol, e.breite, e.strahlen], lampe: [e.spektrum, e.breite, e.strahlen, e.div], spiegel: [e.l, e.fein || 0], strahlteiler: [e.l, e.R], tropfen: [e.r, 0, e.glas], streu: [e.b, e.h, e.k, e.art], leucht: [e.l, e.kante, e.aus, e.ausbeute], zelle: [e.l, e.kathode], kalkspat: [e.b, e.h, e.achse], pfeil: [-e.hoehe, e.spektrum, e.strahlen, e.oeff], hohlspiegel: [e.l, e.f], linse: [e.l, e.f, e.glas],
    prisma: [e.s, 0, e.glas], block: [e.b, e.h, e.glas], filter: [e.l, e.nm, e.bw], pol: [e.l, e.achse], spalt: [e.l, e.n, e.b, e.g, e.weg ? 1 : 0], schirm: [e.l], dipol: [e.nm], ziel: [e.r], wand: [e.l] }[e.typ];
  p.forEach((v, i) => r[5 + i] = v); return r;
}

// ---------- Vorlagen ----------
const V = (typ, x, y, wGrad, p = {}) => ({ typ, x, y, w: wGrad * RAD, ...W[typ].neu, ...p });
const VORLAGEN = [
  { name: 'Regenbogen', text: 'Sonnenlicht durch ein Prisma', el: () => [V('lampe', 165, 471, -33.2, { breite: 8, strahlen: 5 }), V('prisma', 470, 318, -90, { s: 150, glas: 2 }), V('schirm', 926, 570, 123.2, { l: 300 })] },
  { name: 'Spektroskop', text: 'Wasserstofflampe und Gitter', el: () => [V('lampe', 110, 350, 0, { spektrum: 1, breite: 2, strahlen: 1 }), V('spalt', 420, 350, 90, { n: 40, b: .8, g: 1.667 }), V('schirm', 880, 350, 90, { l: 680 })] },
  { name: 'Doppelspalt', text: 'Licht ist eine Welle', el: () => [V('laser', 110, 350, 0), V('spalt', 400, 350, 90, { n: 2, b: 2, g: 10 }), V('schirm', 1000, 350, 90, { l: 640 })] },
  { name: 'Glasfaser', text: 'Totalreflexion im langen Block', el: () => [V('laser', 70, 322, 14, { nm: 532 }), V('block', 620, 350, 0, { b: 900, h: 44 }), V('schirm', 1130, 350, 90, { l: 200 })] },
  { name: 'Fernrohr', text: 'Zwei Linsen nach Kepler', el: () => [V('lampe', 90, 350, 0, { breite: 70, strahlen: 7 }), V('linse', 330, 350, 90, { f: 320, l: 120 }), V('linse', 760, 350, 90, { f: 100, l: 90 }), V('schirm', 1100, 350, 90, { l: 200 })] },
  { name: 'Brewster', text: 'Wann Glas nicht spiegelt', el: () => [V('laser', 100, 143, 33.4, { pol: 0 }), V('block', 600, 500, 0, { b: 600, h: 120 }), V('schirm', 1050, 170, 90, { l: 300 })] },
  { name: 'Farben mischen', text: 'Rot + Grün + Blau', el: () => [V('laser', 110, 170, 11.3, { nm: 640 }), V('laser', 110, 350, 0, { nm: 532 }), V('laser', 110, 530, -11.3, { nm: 450 }), V('schirm', 1010, 350, 90, { l: 240 })] },
  { name: 'Polfilter', text: 'Gesetz von Malus', el: () => [V('lampe', 110, 350, 0, { breite: 40, strahlen: 5 }), V('pol', 420, 350, 90, { achse: 0 }), V('pol', 640, 350, 90, { achse: 60 * RAD }), V('schirm', 1000, 350, 90, { l: 220 })] },
  { name: 'Regenbogen echt', text: 'Sonne auf einen Wassertropfen', el: () => [V('lampe', 1120, 350, 180, { breite: 140, strahlen: 7 }), V('tropfen', 300, 350, 0, { r: 70 }), V('schirm', 600, 85, 48, { l: 240 }), V('schirm', 600, 615, 132, { l: 240 })] },
  { name: 'Abendrot', text: 'Warum der Himmel blau ist', el: () => [V('lampe', 70, 350, 0, { breite: 40, strahlen: 5 }), V('streu', 560, 350, 0, { b: 760, h: 150, k: 2.5 }), V('schirm', 1100, 350, 90, { l: 200 }), V('schirm', 560, 130, 0, { l: 620 })] },
  { name: 'Fluoreszenz', text: 'Violett rein, Grün raus', el: () => [V('laser', 100, 260, 0, { nm: 405 }), V('laser', 100, 440, 0, { nm: 650 }), V('leucht', 620, 350, 90, { l: 360 }), V('schirm', 1050, 350, 90, { l: 500 })] },
  { name: 'Photoeffekt', text: 'Einsteins Nobelpreis', el: () => [V('laser', 100, 350, 0, { nm: 450 }), V('zelle', 700, 350, 90, { kathode: 0 })] },
  { name: 'Kalkspat', text: 'Ein Strahl wird zu zwei', el: () => [V('laser', 100, 350, 0, { nm: 589.3 }), V('kalkspat', 420, 350, 90, { b: 160, h: 220 }), V('pol', 720, 350, 90, { achse: 0 }), V('schirm', 1000, 350, 90, { l: 200 })] },
  { name: 'Linsenbild', text: 'Bild durch eine Sammellinse', el: () => [V('pfeil', 200, 420, 0, { hoehe: 80 }), V('linse', 500, 420, 90, { f: 150, l: 160 }), V('schirm', 800, 420, 90, { l: 320 })] },
  { name: 'Michelson', text: 'Interferenz mit zwei Spiegeln', el: () => [V('laser', 100, 350, 0), V('strahlteiler', 450, 350, -45), V('spiegel', 760, 350, 90, { l: 80 }), V('spiegel', 450, 90, 0, { l: 80 }), V('ziel', 450, 620, 0, { r: 22 })] },
  // Periskop: zwei parallele Planspiegel unter 45°, Licht kommt über die Mauer hinweg ins Auge (Schirm)
  { name: 'Periskop', text: 'Über die Mauer schauen', info: 'Zwei parallele Spiegel unter 45° lenken das Licht zweimal um 90° um. Es kommt in derselben Richtung heraus, nur tiefer: Du siehst über die Mauer, ohne selbst hochzuschauen.',
    el: () => [V('lampe', 1110, 170, 180, { breite: 40, strahlen: 5 }), V('spiegel', 300, 170, -45, { l: 110 }), V('spiegel', 300, 560, -45, { l: 110 }), V('wand', 650, 520, 90, { l: 360 }), V('schirm', 90, 560, 90, { l: 150 })] },
  // Lochkamera: Darstellungstrick, der Gegenstand sendet nur wenige Strahlen je Punkt; Öffnung 39,6° = 7 · 5,66°,
  // damit von jedem der drei Pfeilpunkte (Abstand 60 mm, 300 mm vor dem Loch) genau ein Strahl durch das 12-mm-Loch geht.
  { name: 'Lochkamera', text: 'Ein Loch macht ein Bild', info: 'Durch ein kleines Loch kommt von jedem Punkt des Pfeils nur ein schmales Lichtbündel. Die Strahlen kreuzen sich im Loch, darum steht das Bild auf dem Kopf. Bildgröße/Gegenstandsgröße = Bildweite/Gegenstandsweite (hier 400/300).',
    el: () => [V('pfeil', 200, 410, 0, { hoehe: 120, strahlen: 15, oeff: 39.6 * RAD }), V('wand', 500, 175, 90, { l: 338 }), V('wand', 500, 528, 90, { l: 344 }), V('schirm', 900, 350, 90, { l: 400 })] },
  // Wasser n = 1,333 (bei 589 nm, CRC Handbook) -> Grenzwinkel arcsin(1/1,333) = 48,6°; Laser unter 30°, 45° und 55° zum Lot
  { name: 'Unter Wasser', text: 'Grenzwinkel der Totalreflexion', info: 'Drei Laser leuchten im Wasser schräg nach oben (30°, 45° und 55° zum Lot). Die ersten beiden kommen heraus und knicken vom Lot weg. Ab 48,6° (sin α = 1/1,333) kommt oben nichts mehr heraus, die Oberfläche spiegelt alles zurück: Totalreflexion. Der gespiegelte Strahl verlässt das Becken erst an der Seitenwand, weil er dort steiler auftrifft. Darum glänzt die Wasseroberfläche von unten wie ein Spiegel.',
    el: () => [V('block', 600, 450, 0, { b: 1100, h: 400, glas: 3 }), V('laser', 200, 620, -60, { nm: 532 }), V('laser', 200, 620, -45, { nm: 589.3 }), V('laser', 200, 620, -35, { nm: 650 }), V('schirm', 600, 90, 0, { l: 1000 })] },
];
// ---------- Raetsel ----------
const RAETSEL = [
  { name: 'Um die Ecke', text: 'Lenk den grünen Strahl ins Ziel. Du hast zwei Spiegel.', vorrat: { spiegel: 2 },
    el: () => [V('laser', 100, 600, 0, { nm: 532, fest: true }), V('wand', 650, 560, 90, { l: 260, fest: true }), V('ziel', 1000, 170, 0, { fest: true, id: 901 })],
    geloest: z => z(901) > .1, lob: 'Zwei Spiegel unter 45° lenken Licht um jede Ecke. So funktioniert ein Periskop.' },
  { name: 'Über Kreuz', text: 'Rot ins obere, Blau ins untere Ziel. Du hast vier Spiegel.', vorrat: { spiegel: 4 },
    el: () => [V('laser', 100, 520, 0, { nm: 650, fest: true }), V('laser', 100, 180, 0, { nm: 450, fest: true }), V('wand', 700, 350, 0, { l: 600, fest: true }), V('ziel', 1080, 90, 0, { fest: true, id: 911 }), V('ziel', 1080, 610, 0, { fest: true, id: 912 })],
    geloest: (z, nm) => z(911) > .1 && nm(911) > 600 && z(912) > .1 && nm(912) < 500, lob: 'Zwei Strahlen können sich kreuzen, ohne sich zu stören. Licht geht durch Licht einfach hindurch.' },
  { name: 'Nur Grün', text: 'Das kleine Ziel will nur grünes Licht (500–565 nm), weißes zählt nicht. Du hast ein Prisma, zwei Wände und einen Spiegel. Tipp: Shift + Mausrad dreht fein.', vorrat: { prisma: 1, wand: 2, spiegel: 1 },
    el: () => [V('lampe', 100, 350, 0, { breite: 4, strahlen: 1, fest: true }), V('ziel', 1050, 560, 0, { r: 6, fest: true, id: 921 })],
    geloest: (z, nm) => z(921) > .004 && z(921) < .45 && nm(921) > 500 && nm(921) < 565, lob: 'Genau so trennt ein Monochromator eine einzige Farbe aus weißem Licht heraus.' },
  { name: 'Ein Viertel', text: 'Das Ziel soll genau ein Viertel des Laserlichts bekommen (23–27 %). Der Laser ist in der Tischebene polarisiert. Du hast einen Polfilter.', vorrat: { pol: 1 },
    el: () => [V('laser', 100, 350, 0, { pol: 0, fest: true }), V('ziel', 1050, 350, 0, { fest: true, id: 931 })],
    geloest: z => z(931) > .23 && z(931) < .27, lob: 'Malus: I = I₀·cos²φ. Ein Viertel heißt cos φ = 1/2, also φ = 60°.' },
  { name: 'Farbwechsel', text: 'Das Ziel will grünes Licht, du hast aber nur einen violetten Laser. Du hast einen Leuchtstoff und zwei Spiegel.', vorrat: { leucht: 1, spiegel: 2 },
    el: () => [V('laser', 100, 600, 0, { nm: 405, fest: true }), V('wand', 600, 600, 90, { l: 200, fest: true }), V('ziel', 1050, 180, 0, { fest: true, id: 941 })],
    geloest: (z, nm) => z(941) > .005 && nm(941) > 500 && nm(941) < 565, lob: 'Fluoreszenz: Ein Photon wird verschluckt, ein energieärmeres kommt heraus. Umgekehrt geht es nicht.' },
  { name: 'Dunkel', text: 'Mach das Ziel des Interferometers dunkel (unter 3 %), ohne den Strahl zu blockieren. Verschieb einen Spiegel um Nanometer.', vorrat: {},
    el: () => [V('laser', 100, 350, 0, { fest: true }), V('strahlteiler', 450, 350, -45, { fest: true }), V('spiegel', 760, 350, 90, { l: 80, fest: true }), V('spiegel', 450, 90, 0, { l: 80 }), V('ziel', 450, 620, 0, { r: 22, fest: true, id: 951 })],
    geloest: (z, nm, k) => k(951) && z(951) < .03, lob: 'Die beiden Wellen kommen jetzt um eine halbe Wellenlänge versetzt an und löschen sich aus. Ein Viertel Wellenlänge Spiegelweg reicht dafür, rund 160 nm.' },
  { name: 'Halbe-halbe', text: 'Beide Ziele sollen gleich viel Laserlicht bekommen, jedes 40–60 %. Die Mauer bleibt stehen. Du hast einen Strahlteiler und drei Spiegel.', vorrat: { strahlteiler: 1, spiegel: 3 },
    el: () => [V('laser', 100, 350, 0, { nm: 532, fest: true }), V('wand', 700, 350, 90, { l: 300, fest: true }), V('ziel', 1050, 150, 0, { fest: true, id: 961 }), V('ziel', 1050, 550, 0, { fest: true, id: 962 })],
    geloest: z => z(961) > .4 && z(961) < .6 && z(962) > .4 && z(962) < .6, lob: 'Ein Strahlteiler mit R = 50 % teilt die Leistung gerecht. Die Energie bleibt erhalten: Was nicht durchgeht, wird gespiegelt.' },
  { name: 'Sonnenofen', text: 'Bring mindestens 80 % des breiten Lichtbündels in das kleine Ziel. Du hast einen Hohlspiegel. Stell Winkel und Brennweite genau ein (Shift + Mausrad oder der Winkel-Regler dreht in 1°-Schritten).', vorrat: { hohlspiegel: 1 },
    el: () => [V('lampe', 100, 300, 0, { breite: 100, strahlen: 11, fest: true }), V('ziel', 500, 520, 0, { r: 8, fest: true, id: 971 })],
    geloest: z => z(971) > .8, lob: 'Ein Hohlspiegel sammelt paralleles Licht im Brennpunkt. Große Sonnenöfen bündeln so Sonnenlicht auf über 3000 °C.' },
];

// ---------- Zustand ----------
const L = { el: [], sel: null, erg: null, rechnen: true, modus: 'frei', raetsel: null, geloest: false, zeige: 0, nid: 1, s: 1, ox: 0, oy: 0, ziehen: null, verlauf: [], show: null, intro: false };
let ctx, root, cv, g, dpr = 1, lauf = false;

export function oeffneLabor(c) {
  ctx = c;
  if (!root) bauen();
  root.hidden = false; document.body.classList.add('im-labor'); groesse();
  if (!L.intro && !ruhig) { L.intro = true; intro(); }
  if (!L.el.length) ladeVorlage(0, ruhig ? 0 : 1300);
  if (!lauf) { lauf = true; requestAnimationFrame(takt); }
}
/** Aufbau Photoeffekt mit einem Laser der Wellenlaenge nm (fuer das Spektrum) */
export function laserVersuch(nm) { ladeVorlage(VORLAGEN.findIndex(v => v.name === 'Photoeffekt')); const l = L.el.find(e => e.typ === 'laser'); if (l) l.nm = nm; const z = L.el.find(e => e.typ === 'zelle'); if (z) waehle(z.id); neuRechnen(); }
export function schliesseLabor() { showStop(); if (root) root.hidden = true; document.body.classList.remove('im-labor'); lauf = false; }

function bauen() {
  root = document.createElement('section'); root.id = 'labor'; root.className = 'labor'; root.setAttribute('aria-label', 'Light Lab');
  root.innerHTML = `<canvas class="lb-tisch" aria-label="Optischer Tisch"></canvas>
    <div class="lb-marke" aria-hidden="true">LIGHT</div>
    <aside class="lb-werkzeug" aria-label="Optische Bauteile"></aside>
    <aside class="lb-panel" aria-live="polite"></aside>
    <div class="lb-reihe"><div class="lb-wm-schalter" role="radiogroup" aria-label="Lichtmodell"><i class="lb-wm-knauf" aria-hidden="true"></i><button role="radio" aria-checked="true" data-ansicht="strahlen" title="Licht als Strahlen (geometrische Optik)"><svg viewBox="0 0 22 10" aria-hidden="true"><path d="M1 5h20"/></svg>Strahlen</button><button role="radio" aria-checked="false" data-ansicht="wellen" title="Licht als Welle: Maxwell-Gleichungen auf einem Gitter"><svg viewBox="0 0 22 10" aria-hidden="true"><path d="M1 5q2.5-5 5 0t5 0 5 0 5 0"/></svg>Wellen</button></div><span class="lb-wm-leiste"><button data-wm="darst" title="Momentaufnahme der Welle oder zeitlich gemittelte Helligkeit">Welle</button><button data-wm="puls" title="Einen kurzen Lichtblitz losschicken">Puls</button><button data-wm="lauf" title="Anhalten oder weiterlaufen lassen">❚❚</button></span><button class="lb-show" title="Automatische Lichtshow">▶ Lichtshow</button><button class="lb-welle" aria-pressed="false" title="Strahlen mit ihrer Schwingung zeichnen (Taste W)">Schwingung</button><button class="lb-undo" title="Rückgängig (Strg+Z)">↶</button></div>
    <div class="lb-wm-hinweis" hidden><b class="lb-wm-faktor"></b><span><em>Darstellungstrick</em> <span class="lb-wm-satz"></span></span></div>
    <div class="lb-showtext" hidden><span class="nr"></span><h2></h2><p></p><small>Klick auf den Tisch oder Esc beendet die Show</small></div>
    <div class="lb-fuss"><span class="lb-hilfe">Ziehen = verschieben · Mausrad, Q/E = drehen · Entf = löschen</span><span class="lb-zahl"></span></div>`;
  document.body.append(root);
  cv = root.querySelector('canvas'); g = cv.getContext('2d');
  addEventListener('resize', () => { if (!root.hidden) groesse(); });
  cv.addEventListener('pointerdown', druck); cv.addEventListener('pointermove', zug); cv.addEventListener('pointerup', los); cv.addEventListener('pointercancel', los);
  cv.addEventListener('wheel', e => { const el = treffer(...tischVon(e)); if (!el || el.fest) return; e.preventDefault(); drehe(el, Math.sign(e.deltaY) * (e.shiftKey ? 1 : 5)); }, { passive: false });
  addEventListener('keydown', e => {
    if (root.hidden || e.target.closest?.('input,select,textarea')) return;
    const el = L.el.find(x => x.id === L.sel); if (!el || el.fest) { if (e.key === 'Escape') waehle(null); return; }
    if (e.key === 'q' || e.key === 'Q') drehe(el, e.shiftKey ? -1 : -5);
    if (e.key === 'e' || e.key === 'E') drehe(el, e.shiftKey ? 1 : 5);
    if (e.key === 'Delete' || e.key === 'Backspace') loesche(el);
    if (e.key === 'Escape') waehle(null);
  });
  const wk = root.querySelector('.lb-welle'); wk.onclick = () => { L.welle = !L.welle; welleKnopf(); };
  root.querySelector('.lb-show').onclick = () => L.show ? showStop() : showStart();
  root.querySelectorAll('[data-ansicht]').forEach(b => b.onclick = () => setzeAnsicht(b.dataset.ansicht === 'wellen'));
  root.querySelectorAll('[data-wm]').forEach(b => b.onclick = () => wmKnopf(b.dataset.wm));
  root.querySelector('.lb-undo').onclick = () => rueck();
  addEventListener('keydown', e => { if (root.hidden) return; if ((e.ctrlKey || e.metaKey) && (e.key === 'z' || e.key === 'Z')) { e.preventDefault(); rueck(); } if (e.key === 'Escape' && L.show) showStop(); });
  addEventListener('keydown', e => { if (!root.hidden && (e.key === 'w' || e.key === 'W') && !e.target.closest?.('input,select,textarea')) wk.click(); });
  werkzeugBauen();
}
function welleKnopf() { const wk = root.querySelector('.lb-welle'); wk.setAttribute('aria-pressed', !!L.welle); wk.classList.toggle('an', !!L.welle); }
// ---------- Rueckgaengig ----------
let letzteMerke = 0;
function merke(zusammen) { const jetzt = performance.now(); if (zusammen && jetzt - letzteMerke < 700) { letzteMerke = jetzt; return; } letzteMerke = jetzt; L.verlauf.push(JSON.stringify({ el: L.el, modus: L.modus, r: L.raetsel ? RAETSEL.indexOf(L.raetsel) : -1, g: L.geloest })); if (L.verlauf.length > 80) L.verlauf.shift(); }
function rueck() { if (L.show) showStop(); const v = L.verlauf.pop(); if (!v) return; const o = JSON.parse(v); L.el = o.el; L.modus = o.modus; L.raetsel = o.r >= 0 ? RAETSEL[o.r] : null; L.geloest = !!o.g; L.sel = null; neuRechnen(); werkzeugBauen(); panel(); }
// ---------- Einstieg ----------
function intro() {
  const d = document.createElement('div'); d.className = 'lb-intro'; d.setAttribute('aria-hidden', 'true');
  d.innerHTML = `<div class="lbi-wort">${'LIGHT'.split('').map((c, i) => `<span style="--i:${i}"><b>${c}</b></span>`).join('')}<i class="lbi-strahl"></i></div><p>Ein Tisch. Ein Lichtstrahl. Alles, was Licht kann.</p>`;
  root.append(d); d.onclick = () => d.remove(); setTimeout(() => d.remove(), 2900);
}
// ---------- Lichtshow ----------
const SHOWS = [
  { name: 'Prisma im Sonnenlicht', text: 'Das Prisma dreht sich. Blau wird stärker gebrochen als Rot, deshalb fächert weißes Licht in einen Regenbogen auf.',
    el: () => [V('lampe', 100, 330, -8, { breite: 10, strahlen: 5 }), V('prisma', 430, 330, -90, { s: 170, glas: 2 }), V('schirm', 1170, 350, 90, { l: 680 }), V('schirm', 640, 680, 0, { l: 1080 }), V('schirm', 640, 20, 0, { l: 1080 })],
    anim: (el, tt) => { el[1].w = (-90 + 22 * Math.sin(tt * .45)) * RAD; } },
  { name: 'Spiegelkabinett', text: 'Drei Laser, ein drehender Spiegel, elf Spiegel im Kreis. Einfallswinkel gleich Ausfallswinkel, immer wieder.',
    el: () => { const a = [V('laser', 70, 290, 6, { nm: 640 }), V('laser', 70, 350, 0, { nm: 532 }), V('laser', 70, 410, -6, { nm: 450 }), V('spiegel', 650, 350, 0, { l: 90 })];
      for (let g2 = 0; g2 < 360; g2 += 30) if (g2 !== 180) a.push(V('spiegel', 650 + 300 * Math.cos(g2 * RAD), 350 + 300 * Math.sin(g2 * RAD), g2 + 90, { l: 150 })); return a; }, // Kreis aus Spiegeln, nur links offen
    anim: (el, tt) => { el[3].w = tt * .35; } },
  { name: 'Wellen in Farbe', text: 'Der Laser wandert durch alle Farben. Längere Wellen geben breitere Streifen: Der Abstand der Streifen wächst mit λ.', welle: true,
    el: () => [V('laser', 90, 350, 0, { nm: 532 }), V('spalt', 380, 350, 90, { n: 2, b: 2, g: 9 }), V('schirm', 1050, 350, 90, { l: 660 })],
    anim: (el, tt) => { el[0].nm = 550 + 150 * Math.sin(tt * .5); } },
  { name: 'Ein Strahl wird zwei', text: 'Ein drehender Polfilter vor dem Kalkspat: Mal leuchtet der eine Strahl, mal der andere. Die beiden sind senkrecht zueinander polarisiert.',
    el: () => [V('lampe', 90, 350, 0, { breite: 4, strahlen: 1 }), V('pol', 260, 350, 90, { achse: 0 }), V('kalkspat', 520, 350, 90, { b: 200, h: 260 }), V('schirm', 1000, 350, 90, { l: 200 })],
    anim: (el, tt) => { el[1].achse = tt * .6; } },
  // Zwei Laser im Wasser (n = 1,333, CRC) schwenken zwischen 20° und 70° zum Lot; Grenzwinkel 48,6°
  { name: 'Grenzwinkel', text: 'Zwei Laser im Wasser schwenken hin und her. Bei kleinem Winkel zum Lot kommen sie oben heraus. Ab 48,6° spiegelt die Oberfläche alles zurück: Totalreflexion. Dann kommt das Licht erst an der Seitenwand heraus.',
    el: () => [V('block', 600, 470, 0, { b: 1160, h: 420, glas: 3 }), V('laser', 600, 660, -45, { nm: 650 }), V('laser', 600, 660, -135, { nm: 450 }), V('schirm', 600, 40, 0, { l: 1100 })],
    anim: (el, tt) => { const a = 45 + 25 * Math.sin(tt * .4); el[1].w = (-90 + a) * RAD; el[2].w = (-90 - a) * RAD; } },
];
function showStart() {
  if (L.show) return; if (WM.an) setzeAnsicht(false); merke(); L.vorShow = { el: L.el, modus: L.modus, raetsel: L.raetsel, welle: L.welle, sel: L.sel };
  L.modus = 'frei'; L.raetsel = null; L.show = { nr: -1 }; root.classList.add('zeigt'); root.querySelector('.lb-show').textContent = '■ Show beenden'; groesse(); showNaechste();
}
function showNaechste() {
  const nr = (L.show.nr + 1) % SHOWS.length, sh = SHOWS[nr], jetzt = performance.now();
  L.show = { nr, t0: jetzt }; L.el = sh.el().map((e, i) => ({ ...e, id: L.nid++, fest: true, _ein: jetzt + i * 70 })); L.welle = !!sh.welle; welleKnopf();
  L.zeige = jetzt + L.el.length * 70 + 300; L.sel = null; neuRechnen();
  const t = root.querySelector('.lb-showtext'); t.hidden = false; t.querySelector('.nr').textContent = String(nr + 1).padStart(2, '0') + ' / ' + String(SHOWS.length).padStart(2, '0'); t.querySelector('h2').textContent = sh.name; t.querySelector('p').textContent = sh.text;
  t.classList.remove('neu'); void t.offsetWidth; t.classList.add('neu');
}
function showStop() {
  if (!L.show || !root) return; const v = L.vorShow; L.show = null; L.el = v.el; L.modus = v.modus; L.raetsel = v.raetsel; L.welle = v.welle; L.sel = null; welleKnopf();
  root.classList.remove('zeigt'); root.querySelector('.lb-showtext').hidden = true; root.querySelector('.lb-show').textContent = '▶ Lichtshow'; groesse(); neuRechnen(); werkzeugBauen(); panel();
}
function groesse() {
  dpr = Math.min(devicePixelRatio || 1, 2); const r = cv.getBoundingClientRect();
  cv.width = r.width * dpr; cv.height = r.height * dpr;
  const handy = r.width < 760, voll = !!L.show, links = handy || voll ? 10 : 108, rechts = handy || voll ? 10 : 330, oben = voll ? 50 : 10, unten = voll ? 20 : handy ? 200 : 46;
  const bw = r.width - links - rechts, bh = r.height - oben - unten;
  L.s = Math.min(bw / TB, bh / TH); L.ox = links + (bw - TB * L.s) / 2; L.oy = oben + (bh - TH * L.s) / 2;
  if (WM.an) wmGitter();
}
const S = (x, y) => [L.ox + x * L.s, L.oy + y * L.s];
function tischVon(e) { const r = cv.getBoundingClientRect(); return [(e.clientX - r.left - L.ox) / L.s, (e.clientY - r.top - L.oy) / L.s]; }

// ---------- Rechnen ----------
function neuRechnen() { L.rechnen = true; }
function rechne() {
  L.rechnen = false;
  const t0 = performance.now();
  try { L.erg = ctx.A.k.optik(TB, TH, L.el.map(datensatz)); L.ms = performance.now() - t0; } catch (err) { console.error(err); L.erg = { fehler: String(err) }; }
  if (L.erg?.fehler) console.warn('Optik:', L.erg.fehler);
  if (L.modus === 'raetsel' && !L.geloest && L.erg?.ziele) {
    const z = id => L.erg.ziele.find(t => t.id === id)?.summe || 0, nm = id => L.erg.ziele.find(t => t.id === id)?.nm || 0, k = id => !!L.erg.ziele.find(t => t.id === id)?.kohaerent;
    if (L.raetsel.geloest(z, nm, k)) { L.geloest = true; setTimeout(() => meilenstein({ titel: 'Gelöst!', text: L.raetsel.lob, echt: L.raetsel === RAETSEL.at(-1) ? 'Das war das letzte Rätsel. Bau jetzt frei weiter.' : 'Weiter geht es mit dem nächsten Rätsel rechts.', farbe: '#3ee6c1' }), 250); panel(); }
  }
  messZeigen();
  const segs = L.erg?.segmente?.length || 0; root.querySelector('.lb-zahl').textContent = L.erg?.fehler ? 'Optik-Kern nicht bereit' : `${de(segs)} Lichtwege · ${de(L.ms ?? 0, 1)} ms${L.erg?.gekappt ? ' · gekappt' : ''}`;
}

// ---------- Bedienung ----------
function neuesElement(typ, x, y) {
  if (L.modus === 'raetsel') { const rest = vorratRest(typ); if (rest <= 0) return null; }
  merke();
  const e = { id: L.nid++, _ein: performance.now(), typ, x, y, w: typ === 'laser' || typ === 'lampe' ? 0 : typ === 'prisma' ? -90 * RAD : 90 * RAD, ...structuredClone(W[typ].neu) };
  L.el.push(e); waehle(e.id); neuRechnen(); L.zeige = performance.now(); return e;
}
function vorratRest(typ) { const v = L.raetsel?.vorrat?.[typ] || 0; return v - L.el.filter(e => e.typ === typ && !e.fest).length; }
function waehle(id) { L.sel = id; panel(); }
function drehe(el, grad) { merke(true); el.w = (el.w + grad * RAD) % (2 * Math.PI); L.winkel = { id: el.id, bis: performance.now() + 1100 }; neuRechnen(); panelWerte(); }
function loesche(el) { merke(); L.el = L.el.filter(e => e !== el); waehle(null); neuRechnen(); werkzeugBauen(); }

function treffer(x, y) {
  const tol = 14 / L.s;
  for (let i = L.el.length - 1; i >= 0; i--) {
    const e = L.el[i], d = [Math.cos(e.w), Math.sin(e.w)], dx = x - e.x, dy = y - e.y, u = dx * d[0] + dy * d[1], v = -dx * d[1] + dy * d[0];
    if (e.typ === 'laser' && u > -70 && u < 10 && Math.abs(v) < 16 + tol) return e;
    if ((e.typ === 'lampe' || e.typ === 'ziel') && Math.hypot(dx, dy) < (e.typ === 'ziel' ? e.r : 26) + tol) return e;
    if (e.typ === 'prisma' && Math.hypot(dx, dy) < e.s * .55 + tol) return e;
    if (e.typ === 'tropfen' && Math.hypot(dx, dy) < e.r + tol) return e;
    if (e.typ === 'pfeil' && Math.abs(u) < tol + 8 && v < tol && v > -e.hoehe - tol) return e; // Pfeil vom Fuss zur Spitze laengs der Normalen
    if (e.h != null && e.b != null && Math.abs(u) < e.b / 2 + tol && Math.abs(v) < e.h / 2 + tol) return e;
    if (e.l != null && Math.abs(u) < e.l / 2 + tol && Math.abs(v) < tol + 6) return e;
  }
  return null;
}
function groesse2(e) { return e.typ === 'laser' ? 50 : e.typ === 'lampe' ? 34 : e.typ === 'prisma' ? e.s * .62 : e.b != null && e.h != null ? Math.hypot(e.b, e.h) / 2 + 8 : e.typ === 'ziel' ? e.r + 10 : e.typ === 'tropfen' ? e.r + 10 : e.typ === 'pfeil' ? e.hoehe / 2 + 14 : e.l / 2 + 10; }
function griff(e) { const r = groesse2(e) + 22; return [e.x + Math.cos(e.w) * r, e.y + Math.sin(e.w) * r]; }
function druck(ev) {
  if (L.show) { showStop(); return; }
  const [x, y] = tischVon(ev), sel = L.el.find(e => e.id === L.sel);
  if (sel && !sel.fest) { const [gx, gy] = griff(sel); if (Math.hypot(x - gx, y - gy) < 16 / L.s) { merke(); L.ziehen = { art: 'dreh', el: sel }; cv.setPointerCapture(ev.pointerId); return; } }
  const e = treffer(x, y);
  if (!e) { waehle(null); return; }
  if (L.sel !== e.id) waehle(e.id);
  if (e.fest) return;
  merke(); L.ziehen = { art: 'schieb', el: e, dx: e.x - x, dy: e.y - y }; cv.setPointerCapture(ev.pointerId); cv.style.cursor = 'grabbing';
}
function zug(ev) {
  const [x, y] = tischVon(ev);
  if (!L.ziehen) { cv.style.cursor = treffer(x, y) ? 'grab' : 'default'; return; }
  const { art, el } = L.ziehen;
  if (art === 'schieb') { el.x = Math.max(0, Math.min(TB, x + L.ziehen.dx)); el.y = Math.max(0, Math.min(TH, y + L.ziehen.dy)); }
  else { let w = Math.atan2(y - el.y, x - el.x); const st = ev.shiftKey ? 15 : 1; w = Math.round(w / RAD / st) * st * RAD; el.w = w; L.winkel = { id: el.id, bis: performance.now() + 1100 }; panelWerte(); }
  neuRechnen();
}
function los(ev) {
  if (L.ziehen?.leiste && Math.hypot(ev.clientX - L.ziehen.leiste[0], ev.clientY - L.ziehen.leiste[1]) < 6) { const e = L.ziehen.el; e.x = TB * .5 + (Math.random() - .5) * 120; e.y = TH * .5 + (Math.random() - .5) * 120; e._ein = performance.now(); neuRechnen(); } // nur geklickt: in die Tischmitte
  if (L.ziehen) { L.ziehen = null; cv.style.cursor = 'grab'; try { cv.releasePointerCapture(ev.pointerId); } catch (e) { } } }

// ---------- Werkzeugleiste ----------
function werkzeugBauen() {
  const el = root.querySelector('.lb-werkzeug'); el.innerHTML = '';
  const liste = L.modus === 'raetsel' ? Object.keys(L.raetsel.vorrat) : REIHE.filter(t => t !== 'ziel' && (t !== 'dipol' || WM.an)); // Dipol nur im Wellenmodus
  for (const typ of liste) {
    const b = document.createElement('button'); b.className = 'lb-teil'; b.title = W[typ].name + ' auf den Tisch legen';
    const rest = L.modus === 'raetsel' ? vorratRest(typ) : null;
    b.innerHTML = `<canvas></canvas><span>${W[typ].name}</span>${rest != null ? `<b class="lb-anz">${rest}</b>` : ''}`; b.disabled = rest != null && rest <= 0;
    b.onpointerdown = ev => { if (L.show) showStop(); const [x, y] = tischVon(ev), e = neuesElement(typ, Math.max(0, Math.min(TB, x)), Math.max(0, Math.min(TH, y))); if (!e) return; ev.preventDefault(); L.ziehen = { art: 'schieb', el: e, dx: 0, dy: 0, leiste: [ev.clientX, ev.clientY] }; cv.setPointerCapture(ev.pointerId); cv.style.cursor = 'grabbing'; setTimeout(werkzeugBauen, 0); };
    el.append(b); symbol(b.querySelector('canvas'), typ);
  }
}
function symbol(c, typ) {
  const d = Math.min(devicePixelRatio || 1, 2); c.width = c.height = 40 * d; const q = c.getContext('2d'); q.scale(d, d);
  const e = { typ, x: 20, y: 20, w: typ === 'laser' || typ === 'lampe' ? 0 : typ === 'prisma' ? -90 * RAD : 90 * RAD, ...W[typ].neu };
  const s = { laser: .5, lampe: .6, spiegel: .3, hohlspiegel: .26, linse: .3, prisma: .3, block: .17, filter: .36, pol: .36, spalt: .36, schirm: .12, wand: .3, ziel: .9, strahlteiler: .36, tropfen: .26, streu: .07, leucht: .36, zelle: .42, kalkspat: .2, pfeil: .42, dipol: .55 }[typ];
  q.translate(20, 20); q.scale(s, s); q.translate(-20, -20); if (typ === 'laser') q.translate(30, 0); if (typ === 'pfeil') q.translate(0, 35);
  zeichneElement(q, e, 1, 0, true);
}

// ---------- Panel ----------
function panel() {
  const p = root.querySelector('.lb-panel'), e = L.el.find(x => x.id === L.sel);
  if (!e) {
    const knopf = (i, v, art) => `<button class="lb-plakat${art === 'raetsel' && L.modus === 'raetsel' && L.raetsel === RAETSEL[i] ? ' an' : ''}" data-${art}="${i}"><span class="nr">${String(i + 1).padStart(2, '0')}</span><b>${v.name}</b><small>${v.text}</small></button>`;
    if (WM.an) {
      const wv = WELLEN_VORLAGEN[L.wvorlage];
      p.innerHTML = `<h3 class="lb-titel">Wellen</h3><p class="lb-lead">Hier rechnet der Kern die Maxwell-Gleichungen selbst, Zelle für Zelle. Beugung, Interferenz und Totalreflexion sind nirgends als Formel eingebaut, sie entstehen von allein.</p>${wv ? `<p class="lb-lead"><b>${wv.name}:</b> ${wv.info}</p>` : ''}${wmExtraHtml()}`
        + `<div class="lb-gruppe">Wellen-Aufbauten</div><div class="lb-plakate">${WELLEN_VORLAGEN.map((v, i) => `<button class="lb-plakat${L.wvorlage === i ? ' an' : ''}" data-wvorlage="${i}"><span class="nr">W${String(i + 1).padStart(2, '0')}</span><b>${v.name}</b><small>${v.text}</small></button>`).join('')}</div>`
        + `<p class="lb-tipp lb-wm-modell"><b>Modell:</b> bis zu drei Farben gleichzeitig, jede auf einem eigenen Gitter mit ihrer eigenen Brechzahl (Dispersion). Weißes Licht wird durch drei Farben ersetzt (450, 550 und 630 nm, je mit der Leistung ihres Spektralbereichs), eine Gaslampe durch ihre bis zu drei hellsten Linien. Gerechnet wird nur die Schwingung senkrecht zum Tisch. Metall spiegelt ganz, Wände und Schirme schlucken.</p>`
        + `<div class="lb-gruppe">Strahlen-Aufbauten als Welle</div><div class="lb-plakate">${VORLAGEN.map((v, i) => knopf(i, v, 'vorlage')).join('')}</div>`
        + `<button class="klein lb-leer" data-leer>Tisch leeren</button>`;
      p.querySelectorAll('[data-wvorlage]').forEach(b => b.onclick = () => ladeWellenVorlage(+b.dataset.wvorlage));
      wmExtraBinden(p);
      p.querySelectorAll('[data-vorlage]').forEach(b => b.onclick = () => ladeVorlage(+b.dataset.vorlage));
      p.querySelector('[data-leer]').onclick = () => { merke(); L.el = L.el.filter(x => x.fest); neuRechnen(); werkzeugBauen(); };
      return;
    }
    p.innerHTML = (L.modus === 'raetsel' ? `<div class="lb-auftrag"><small>Rätsel ${RAETSEL.indexOf(L.raetsel) + 1} von ${RAETSEL.length}</small><h3>${L.raetsel.name}</h3><p>${L.raetsel.text}</p>${L.geloest ? '<p class="lb-ok">Gelöst!</p>' : ''}<button class="klein" data-frei>Zurück zum freien Spielen</button></div>` : `<h3 class="lb-titel">Light Lab</h3><p class="lb-lead">Leg Bauteile auf den Tisch und schick Licht hindurch. Alles wird mit echten Brechzahlen und Wellenlängen gerechnet.</p>${VORLAGEN[L.vorlage]?.info ? `<p class="lb-lead"><b>${VORLAGEN[L.vorlage].name}:</b> ${VORLAGEN[L.vorlage].info}</p>` : ''}`)
      + `<div class="lb-gruppe">Aufbauten</div><div class="lb-plakate">${VORLAGEN.map((v, i) => knopf(i, v, 'vorlage')).join('')}</div>`
      + `<div class="lb-gruppe">Rätsel</div><div class="lb-plakate">${RAETSEL.map((v, i) => knopf(i, v, 'raetsel')).join('')}</div>`
      + `<button class="klein lb-leer" data-leer>Tisch leeren</button>`;
    p.querySelectorAll('[data-vorlage]').forEach(b => b.onclick = () => ladeVorlage(+b.dataset.vorlage));
    p.querySelectorAll('[data-raetsel]').forEach(b => b.onclick = () => ladeRaetsel(+b.dataset.raetsel));
    p.querySelector('[data-leer]').onclick = () => { merke(); L.el = L.el.filter(x => x.fest); neuRechnen(); werkzeugBauen(); };
    const fr = p.querySelector('[data-frei]'); if (fr) fr.onclick = () => { L.modus = 'frei'; L.raetsel = null; ladeVorlage(0); };
    return;
  }
  const w = W[e.typ];
  let h = `<button class="lb-zu" aria-label="Auswahl aufheben">×</button><div class="lb-kopf"><canvas></canvas><div><small>${e.fest ? 'festgeschraubt' : 'Bauteil'}</small><h3>${w.name}</h3></div></div><p class="lb-text">${w.was}</p>${w.tipp ? `<p class="lb-tipp">${w.tipp}</p>` : ''}`;
  if (!e.fest) {
    if (e.typ === 'laser') h += `<div class="lb-chips">${[[632.8, 'He-Ne'], [532, 'Grün'], [450, 'Blau'], [405, 'Violett'], [266, 'UV'], [780, 'Infrarot']].map(([v, n]) => `<button data-nm="${v}" style="--c:${farbe(v)}">${n}</button>`).join('')}</div>`;
    if (e.typ === 'zelle') h += `<div class="lb-chips">${KATHODE.map((n, i) => `<button data-kathode="${i}" class="${e.kathode === i ? 'an' : ''}">${n}</button>`).join('')}</div>`;
    if (e.typ === 'streu') h += `<div class="lb-chips">${['Luft (Rayleigh)', 'Nebel (weiß)'].map((n, i) => `<button data-art="${i}" class="${e.art === i ? 'an' : ''}">${n}</button>`).join('')}</div>`;
    if (e.typ === 'zelle' || e.typ === 'ziel') h += `<div class="lb-mess" data-mess></div>`;
    if (e.typ === 'lampe' || e.typ === 'pfeil') h += `<div class="lb-chips">${SPEKTRUM.map((n, i) => `<button data-sp="${i}" class="${e.spektrum === i ? 'an' : ''}">${n}</button>`).join('')}</div><canvas class="lb-linien"></canvas>`;
    if (e.typ === 'spalt') h += `<div class="lb-chips">${[[1, 'Einzelspalt'], [2, 'Doppelspalt'], [40, 'Gitter']].map(([n, t]) => `<button data-n="${n}" class="${(n > 2 ? e.n > 2 : e.n === n) ? 'an' : ''}">${t}</button>`).join('')}</div>`;
    if (e.glas != null) h += `<div class="lb-chips">${GLAS.map((n, i) => `<button data-glas="${i}" class="${e.glas === i ? 'an' : ''}">${n.split(' · ')[0]}</button>`).join('')}</div><div class="lb-mono" data-brech></div>`;
    if (e.typ === 'laser') h += `<label class="lb-check"><input type="checkbox" data-pol ${e.pol != null ? 'checked' : ''}> polarisiert</label>`;
    for (const [k, name, min, max, step, , grad] of reglerVon(e)) h += `<label class="lb-regler"><span>${name}<b data-v="${k}"></b></span><input type="range" min="${min}" max="${max}" step="${step}" data-k="${k}"></label>`;
    if (e.typ === 'laser' && e.pol != null) h += `<label class="lb-regler"><span>Schwingungsrichtung<b data-v="pol"></b></span><input type="range" min="0" max="180" step="1" data-k="pol"></label>`;
    h += `<label class="lb-regler"><span>Winkel<b data-v="w"></b></span><input type="range" min="-180" max="180" step="1" data-k="w"></label>`;
    h += `<div class="lb-knoepfe"><button class="klein" data-kopie>Kopie</button><button class="klein" data-weg>Löschen</button></div>`;
  }
  if (e.fest && (e.typ === 'zelle' || e.typ === 'ziel')) h += `<div class="lb-mess" data-mess></div>`;
  if (w.echt) h += `<p class="lb-echt"><b>In echt:</b> ${w.echt}</p>`;
  p.innerHTML = h;
  const kc = p.querySelector('.lb-kopf canvas'); kc.width = kc.height = 0; symbol(kc, e.typ);
  p.querySelector('.lb-zu').onclick = () => waehle(null);
  p.querySelectorAll('input[data-k]').forEach(i => i.addEventListener('pointerdown', () => merke()));
  p.querySelectorAll('.lb-chips button').forEach(b => b.addEventListener('click', () => merke(), true));
  p.querySelectorAll('input[data-k]').forEach(i => i.oninput = () => { const k = i.dataset.k; let v = +i.value; if (k === 'w' || k === 'pol' || PARAM_RAD.has(k)) v *= RAD; if (k === 'f' && v === 0) v = 5; e[k] = v; neuRechnen(); panelWerte(); });
  p.querySelectorAll('[data-nm]').forEach(b => b.onclick = () => { e.nm = +b.dataset.nm; neuRechnen(); panelWerte(); });
  p.querySelectorAll('[data-sp]').forEach(b => b.onclick = () => { e.spektrum = +b.dataset.sp; neuRechnen(); panel(); });
  p.querySelectorAll('[data-n]').forEach(b => b.onclick = () => { const n = +b.dataset.n; e.n = n; if (n > 2) { e.g = 1.667; e.b = .8; } else if (e.g < 3) { e.g = 10; e.b = 2; } neuRechnen(); panel(); });
  p.querySelectorAll('[data-kathode]').forEach(b => b.onclick = () => { e.kathode = +b.dataset.kathode; neuRechnen(); panel(); });
  p.querySelectorAll('[data-art]').forEach(b => b.onclick = () => { e.art = +b.dataset.art; neuRechnen(); panel(); });
  p.querySelectorAll('[data-glas]').forEach(b => b.onclick = () => { e.glas = +b.dataset.glas; neuRechnen(); panel(); });
  const pc = p.querySelector('[data-pol]'); if (pc) pc.onchange = () => { merke(); e.pol = pc.checked ? 0 : null; neuRechnen(); panel(); };
  const kp = p.querySelector('[data-kopie]'); if (kp) kp.onclick = () => { const n = { ...structuredClone(e), id: L.nid++, x: e.x + 40, y: e.y + 40 }; if (L.modus === 'raetsel' && vorratRest(e.typ) <= 0) return; merke(); L.el.push(n); waehle(n.id); neuRechnen(); werkzeugBauen(); };
  const wg = p.querySelector('[data-weg]'); if (wg) wg.onclick = () => { loesche(e); };
  panelWerte();
}
function messZeigen() {
  const p = root.querySelector('.lb-panel'), e = L.el.find(x => x.id === L.sel), m = p?.querySelector('[data-mess]'); if (!e || !m) return;
  if (e.typ === 'zelle') { const z = L.erg?.zellen?.find(x => x.id === e.id);
    m.innerHTML = z ? `<span>Austrittsarbeit</span><b>${de(z.austritt_ev, 2)} eV</b><span>Grenzwellenlänge</span><b>${nmText(z.grenz_nm)}</b><span>Strom</span><b>${z.strom > 1e-6 ? de(z.strom * 100, 1) + ' %' : 'keiner'}</b><span>Eₖ der schnellsten Elektronen</span><b>${z.strom > 1e-6 ? de(z.ekin_max_ev, 2) + ' eV' : '–'}</b>` : ''; }
  if (e.typ === 'ziel') { const z = L.erg?.ziele?.find(x => x.id === e.id);
    m.innerHTML = z ? `<span>Helligkeit</span><b>${de((z.summe || 0) * 100, 1)} %</b><span>Farbe im Mittel</span><b>${z.getroffen ? nmText(z.nm) : '–'}</b>${z.kohaerent ? '<span>Wellen überlagert</span><b>ja</b>' : ''}` : ''; }
}
function panelWerte() {
  messZeigen();
  const p = root.querySelector('.lb-panel'), e = L.el.find(x => x.id === L.sel); if (!e || e.fest) return;
  for (const [k, , , , , fmt, grad] of reglerVon(e)) {
    const v = PARAM_RAD.has(k) ? e[k] / RAD : e[k], i = p.querySelector(`input[data-k="${k}"]`), b = p.querySelector(`[data-v="${k}"]`);
    if (i && document.activeElement !== i) i.value = v; if (b) b.textContent = fmt(v);
  }
  const wi = p.querySelector('input[data-k="w"]'), wb = p.querySelector('[data-v="w"]'); let wg = ((e.w / RAD + 540) % 360) - 180;
  if (wi && document.activeElement !== wi) wi.value = wg; if (wb) wb.textContent = de(wg) + '°';
  const pi = p.querySelector('input[data-k="pol"]'), pb = p.querySelector('[data-v="pol"]');
  if (pi && e.pol != null) { if (document.activeElement !== pi) pi.value = e.pol / RAD; pb.textContent = de(e.pol / RAD) + '°' + (Math.abs(e.pol / RAD) < 3 ? ' · in der Tischebene (p)' : Math.abs(e.pol / RAD - 90) < 3 ? ' · senkrecht dazu (s)' : ''); }
  const br = p.querySelector('[data-brech]');
  if (br && e.glas != null) { const n = (nm) => ctx.A.k.glasN(e.glas, nm); br.textContent = `n = ${de(n(486.1), 4)} (blau) · ${de(n(587.6), 4)} (gelb) · ${de(n(656.3), 4)} (rot)`; }
  const ln = p.querySelector('.lb-linien'); if (ln) linienBild(ln, e);
}
function linienBild(c, e) { // Spektrum der Lampe als kleiner Strichcode
  const d = Math.min(devicePixelRatio || 1, 2), w = c.clientWidth, h = c.clientHeight; if (!w) return; c.width = w * d; c.height = h * d; const q = c.getContext('2d'); q.scale(d, d);
  q.fillStyle = '#05061a'; q.fillRect(0, 0, w, h);
  const li = L.erg?.lampen?.find(x => x.id === e.id)?.linien || []; const max = Math.max(1e-9, ...li.map(x => x[1]));
  const X = nm => (nm - 380) / (750 - 380) * w;
  q.globalCompositeOperation = 'lighter';
  for (const [nm, I] of li) { q.fillStyle = farbe(nm, Math.min(1, .25 + .75 * I / max)); const bw = li.length > 20 ? w / 37 + 1 : 2.5; q.fillRect(X(nm) - bw / 2, 4, bw, h - 8); }
  q.globalCompositeOperation = 'source-over'; q.fillStyle = '#a9a8d6'; q.font = '9px "Cascadia Mono",Consolas,monospace'; q.fillText('400', X(400) - 8, h - 1); q.fillText('700 nm', X(700) - 14, h - 1);
}

// ---------- Vorlagen/Raetsel laden ----------
function einflug(start = 0) { const j = performance.now() + start; L.el.forEach((e, i) => e._ein = j + i * 90); L.zeige = j + L.el.length * 90 + 350; }
function ladeVorlage(i, start = 0) { if (L.el.length) merke(); L.wvorlage = null; L.modus = 'frei'; L.raetsel = null; L.vorlage = i; L.el = VORLAGEN[i].el().map(e => ({ ...e, id: L.nid++ })); L.sel = null; einflug(start); neuRechnen(); werkzeugBauen(); panel(); }
function ladeRaetsel(i) { merke(); L.vorlage = null; L.modus = 'raetsel'; L.raetsel = RAETSEL[i]; L.geloest = false; L.nid = Math.max(L.nid, 1000); L.el = L.raetsel.el().map(e => ({ ...e, id: e.id ?? L.nid++ })); L.sel = null; einflug(); neuRechnen(); werkzeugBauen(); panel(); }

// ---------- Zeichnen ----------
function takt(jetzt) {
  if (!lauf) return;
  try {
    if (L.show) { const tt = (jetzt - L.show.t0) / 1000; if (tt > 14) showNaechste(); else if (jetzt > L.zeige - 600) { SHOWS[L.show.nr].anim(L.el, tt); L.rechnen = true; } }
    if (WM.an) { wmTakt(); wmBild(jetzt); } else { if (L.rechnen) rechne(); bild(jetzt); }
  } catch (err) { console.error(err); }
  requestAnimationFrame(takt);
}
// ---------- Bild ----------
// Lichtnebel: Staub im Raum, der nur aufleuchtet, wo ein Strahl ihn trifft (wie Laser im Nebel)
const STAUB = Array.from({ length: 520 }, () => ({ x: Math.random() * TB, y: Math.random() * TH, vx: (Math.random() - .5) * .012, vy: (Math.random() - .5) * .012, p: Math.random() * 6.28, r: .6 + Math.random() * 1.2 }));
let lc, lg, tAlt = 0, vign = null;
const zurueckEase = k => 1 + 2.4 * Math.pow(k - 1, 3) + 1.4 * Math.pow(k - 1, 2);
function bild(t) {
  const r = cv.getBoundingClientRect(), W2 = r.width, H2 = r.height, dt = Math.min(50, t - (tAlt || t)); tAlt = t;
  g.setTransform(dpr, 0, 0, dpr, 0, 0); g.globalCompositeOperation = 'source-over'; g.clearRect(0, 0, W2, H2);
  // Tisch: Lochrasterplatte wie auf einem echten optischen Tisch (Raster 25 mm)
  const [x0, y0] = S(0, 0), tw = TB * L.s, th = TH * L.s;
  g.fillStyle = 'rgba(6,7,26,.8)'; g.beginPath(); g.roundRect(x0, y0, tw, th, 18); g.fill();
  g.fillStyle = '#161841'; const st = 25 * L.s;
  for (let y = y0 + st; y < y0 + th - 4; y += st) for (let x = x0 + st; x < x0 + tw - 4; x += st) g.fillRect(x - .9, y - .9, 1.8, 1.8);
  // Licht: sichtbare Segmente sammeln (beim Zuenden nach und nach)
  const segs = L.erg?.segmente || [], frei = ruhig ? 1 : Math.min(1, Math.max(0, (t - L.zeige) / 900)), n = Math.ceil(segs.length * frei);
  let itop = 1e-9; for (const e of L.el) if (e.typ === 'laser' || e.typ === 'lampe') itop = Math.max(itop, 1 / Math.max(1, e.strahlen)); else if (e.typ === 'pfeil') itop = Math.max(itop, 1 / (3 * Math.max(1, e.strahlen)));
  // linear verstaerkt (nicht gestaucht), damit Farbmischungen stimmen (Darstellungstrick: Verstaerkung 7)
  const hell = I => Math.min(1, 7 * I / itop), breit = Math.max(1.2, L.s * 1.5), vis = [];
  for (let i = 0; i < n; i++) { const s = segs[i], a = hell(s[5]); if (a < .01) continue; const [ax, ay] = S(s[0], s[1]), [bx, by] = S(s[2], s[3]); vis.push([ax, ay, bx, by, s[4], a, s[6] || 1, s]); }
  // 1) Leuchtschicht in halber Aufloesung: breite Strahlen, leuchtendes Glas, Auftreffpunkte
  if (!lc) { lc = document.createElement('canvas'); lg = lc.getContext('2d'); }
  const lw = Math.max(1, Math.round(W2 / 2)), lh = Math.max(1, Math.round(H2 / 2));
  if (lc.width !== lw || lc.height !== lh) { lc.width = lw; lc.height = lh; }
  lg.setTransform(.5, 0, 0, .5, 0, 0); lg.globalCompositeOperation = 'source-over'; lg.clearRect(0, 0, W2, H2); lg.globalCompositeOperation = 'lighter'; lg.lineCap = 'round';
  for (const v of vis) {
    lg.strokeStyle = farbe(v[4], v[5] * .85); lg.lineWidth = breit * 3.2; lg.beginPath(); lg.moveTo(v[0], v[1]); lg.lineTo(v[2], v[3]); lg.stroke();
    if (v[6] > 1.01) { lg.strokeStyle = farbe(v[4], v[5] * .16); lg.lineWidth = breit * 18; lg.beginPath(); lg.moveTo(v[0], v[1]); lg.lineTo(v[2], v[3]); lg.stroke(); } // Licht im Glas: das Glas glimmt
  }
  const fl = new Map();
  for (const v of vis) { if (v[5] < .12) continue; const s = v[7]; if (s[2] < 1 || s[3] < 1 || s[2] > TB - 1 || s[3] > TH - 1) continue; const k = Math.round(s[2] / 5) + '_' + Math.round(s[3] / 5), o = fl.get(k); fl.set(k, [v[2], v[3], o && o[3] > v[5] ? o[2] : v[4], Math.min(1, (o ? o[3] : 0) + v[5])]); }
  let zf = 0;
  for (const [x, y, nm, a] of fl.values()) { if (zf++ > 400) break; const rr = (6 + 18 * a) * Math.max(.6, L.s); const gr = lg.createRadialGradient(x, y, 0, x, y, rr); gr.addColorStop(0, farbe(nm, .95 * a)); gr.addColorStop(.3, farbe(nm, .28 * a)); gr.addColorStop(1, 'rgba(0,0,0,0)'); lg.fillStyle = gr; lg.beginPath(); lg.arc(x, y, rr, 0, 7); lg.fill(); }
  // 2) Bloom: Leuchtschicht zweimal weichgezeichnet aufaddieren
  g.globalCompositeOperation = 'lighter';
  g.filter = 'blur(16px)'; g.globalAlpha = .65; g.drawImage(lc, 0, 0, W2, H2);
  g.filter = 'blur(4px)'; g.globalAlpha = .6; g.drawImage(lc, 0, 0, W2, H2);
  g.filter = 'none'; g.globalAlpha = 1;
  // 3) scharfe Kernlinien, sehr helles Licht mit weissem Kern
  g.lineCap = 'round';
  for (const v of vis) {
    const [ax, ay, bx, by, nm, a, nn] = v; g.strokeStyle = farbe(nm, a); g.lineWidth = breit * .9; g.beginPath();
    if (L.welle && a > .12) { // Wellenansicht: Wellenlaenge riesig vergroessert (Darstellungstrick), im Glas kuerzer (lambda/n)
      const len = Math.hypot(bx - ax, by - ay), ux = (bx - ax) / (len || 1), uy = (by - ay) / (len || 1), lwv = Math.max(6, nm / 650 * 22 / nn), ph = ruhig ? 0 : t * .006 * 22 / nn;
      for (let d = 0; d <= len; d += 2) { const o = 3.2 * Math.sin((d - ph * (lwv / 22)) / lwv * 2 * Math.PI + (v[7][0] + v[7][1]) * .01), x = ax + ux * d - uy * o, y = ay + uy * d + ux * o; d ? g.lineTo(x, y) : g.moveTo(x, y); }
    } else { g.moveTo(ax, ay); g.lineTo(bx, by); }
    g.stroke();
    if (a > .55 && !L.welle) { g.strokeStyle = `rgba(255,255,255,${Math.min(.9, (a - .55) * 1.6)})`; g.lineWidth = breit * .4; g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke(); }
  }
  // 4) Lichtnebel
  staub(vis, t, dt);
  // 5) Kopf des Strahls beim Zuenden
  if (frei < 1 && n > 0) { const s = segs[n - 1], [hx, hy] = S(s[2], s[3]), gr = g.createRadialGradient(hx, hy, 0, hx, hy, 26); gr.addColorStop(0, 'rgba(255,255,255,.95)'); gr.addColorStop(.25, farbe(s[4], .5)); gr.addColorStop(1, 'rgba(0,0,0,0)'); g.fillStyle = gr; g.beginPath(); g.arc(hx, hy, 26, 0, 7); g.fill(); }
  // 6) Lichtpulse: kleine helle Punkte wandern mit dem Licht, im Glas langsamer (c/n)
  if (!ruhig && frei >= 1 && !L.welle) {
    let z = 0; const abst = 70, vv = t * .12;
    for (const v of vis) {
      const s = v[7], a = v[5]; if (a < .3) continue; const len = Math.hypot(s[2] - s[0], s[3] - s[1]); if (len < 20) continue;
      const nn = v[6], ab = abst / nn;
      for (let d = (vv / nn + s[0] * .7 + s[1] * .3) % ab; d < len && z < 700; d += ab, z++) {
        const f = d / len, [px, py] = S(s[0] + (s[2] - s[0]) * f, s[1] + (s[3] - s[1]) * f);
        g.fillStyle = farbe(s[4], .9 * a); g.beginPath(); g.arc(px, py, breit * 1.3, 0, 7); g.fill();
      }
    }
  }
  g.globalCompositeOperation = 'source-over';
  // Bauteile (beim Laden fallen sie federnd herein)
  for (const e of L.el) {
    const k = e._ein ? Math.min(1, Math.max(0, (t - e._ein) / 650)) : 1; if (k <= 0) continue;
    if (k < 1 && !ruhig) { g.save(); g.globalAlpha = Math.min(1, k * 1.6); g.translate(0, -(1 - zurueckEase(k)) * 40); zeichneElement(g, e, L.s, t, false); g.restore(); }
    else zeichneElement(g, e, L.s, t, false);
  }
  auswahl(t);
  vignette(W2, H2);
  if (L.erg?.fehler) { g.fillStyle = '#ff9a3c'; g.font = '600 14px "Segoe UI",sans-serif'; g.textAlign = 'center'; g.fillText('Der Optik-Rechenkern ist noch nicht eingebaut (atomwerk.wasm neu bauen).', x0 + tw / 2, y0 + th / 2); g.textAlign = 'left'; }
}
function auswahl(t) {
  // Auswahl und Winkelanzeige
  const sel = L.el.find(e => e.id === L.sel);
  if (sel) {
    const [sx, sy] = S(sel.x, sel.y); g.strokeStyle = '#f6f1e7'; g.globalAlpha = .7; g.lineWidth = 1.5; g.setLineDash([5, 5]); g.lineDashOffset = ruhig ? 0 : -t / 60;
    const rr = groesse2(sel) * L.s;
    g.beginPath(); g.arc(sx, sy, rr, 0, 7); g.stroke(); g.setLineDash([]); g.globalAlpha = 1;
    if (!sel.fest) { const [gx, gy] = S(...griff(sel)); g.strokeStyle = '#f6f1e7'; g.beginPath(); g.moveTo(sx, sy); g.lineTo(gx, gy); g.globalAlpha = .35; g.stroke(); g.globalAlpha = 1; g.fillStyle = '#f6f1e7'; g.beginPath(); g.arc(gx, gy, 6, 0, 7); g.fill(); g.fillStyle = '#06071a'; g.beginPath(); g.arc(gx, gy, 2.4, 0, 7); g.fill(); }
    if (L.winkel && L.winkel.id === sel.id && t < L.winkel.bis) {
      const grad = ((sel.w / RAD % 360) + 540) % 360 - 180, R2 = rr + 22, al = Math.min(1, (L.winkel.bis - t) / 300);
      g.globalAlpha = al; g.strokeStyle = '#fff4b8'; g.lineWidth = 2; g.beginPath(); g.moveTo(sx, sy); g.lineTo(sx + R2 + 12, sy); g.stroke();
      g.beginPath(); g.arc(sx, sy, R2, 0, sel.w, sel.w < 0); g.stroke();
      g.fillStyle = '#fff4b8'; g.font = '700 15px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'left'; g.fillText(de(grad) + '°', sx + Math.cos(sel.w / 2) * (R2 + 14), sy + Math.sin(sel.w / 2) * (R2 + 14)); g.globalAlpha = 1;
    }
  }
}
function vignette(W2, H2) {
  // Vignette
  if (!vign || vign.w !== W2 || vign.h !== H2) { const gr = g.createRadialGradient(W2 / 2, H2 / 2, Math.min(W2, H2) * .3, W2 / 2, H2 / 2, Math.max(W2, H2) * .75); gr.addColorStop(0, 'rgba(2,3,14,0)'); gr.addColorStop(1, 'rgba(2,3,14,.6)'); vign = { w: W2, h: H2, gr }; }
  g.fillStyle = vign.gr; g.fillRect(0, 0, W2, H2);
}
function staub(vis, t, dt) {
  const hell = []; for (const v of vis) if (v[5] > .08 && hell.length < 600) hell.push([Math.min(v[0], v[2]) - 10, Math.max(v[0], v[2]) + 10, Math.min(v[1], v[3]) - 10, Math.max(v[1], v[3]) + 10, v]);
  g.globalCompositeOperation = 'lighter';
  for (const p of STAUB) {
    if (!ruhig) { p.x += p.vx * dt; p.y += p.vy * dt; if (p.x < 0) p.x += TB; if (p.x > TB) p.x -= TB; if (p.y < 0) p.y += TH; if (p.y > TH) p.y -= TH; }
    if (!hell.length) continue;
    const [px, py] = S(p.x, p.y); let best = 0, col = 0;
    for (const [x1, x2, y1, y2, v] of hell) {
      if (px < x1 || px > x2 || py < y1 || py > y2) continue;
      const dx = v[2] - v[0], dy = v[3] - v[1], l2 = dx * dx + dy * dy || 1, u = Math.max(0, Math.min(1, ((px - v[0]) * dx + (py - v[1]) * dy) / l2)), d = Math.hypot(px - v[0] - u * dx, py - v[1] - u * dy);
      if (d < 9) { const w = v[5] * (1 - d / 9); if (w > best) { best = w; col = v[4]; } }
    }
    if (best > .02) { g.fillStyle = farbe(col, Math.min(1, best * (.55 + .45 * Math.sin(t * .004 + p.p)))); g.beginPath(); g.arc(px, py, p.r * 1.3, 0, 7); g.fill(); }
  }
  g.globalCompositeOperation = 'source-over';
}

const GLASFARBE = ['rgba(150,200,255,', 'rgba(175,190,255,', 'rgba(200,185,255,', 'rgba(120,200,255,', 'rgba(230,245,255,', 'rgba(170,225,255,'];
function zeichneElement(q, e, s, t, icon) {
  const P = icon ? (x, y) => [x, y] : S, k = icon ? 1 : s, [cx, cy] = P(e.x, e.y), c = Math.cos(e.w), sn = Math.sin(e.w);
  const linie = (l) => { const h = l / 2 * k; return [cx - c * h, cy - sn * h, cx + c * h, cy + sn * h]; };
  q.save(); q.lineCap = 'round'; q.lineJoin = 'round';
  if (e.typ === 'laser') {
    q.translate(cx, cy); q.rotate(e.w); const L0 = 62 * k, B = 20 * k;
    q.fillStyle = '#2a2d5e'; q.beginPath(); q.roundRect(-L0, -B / 2, L0, B, 5 * k); q.fill();
    q.fillStyle = '#3a3e7a'; q.fillRect(-L0 * .78, -B / 2, L0 * .12, B);
    q.fillStyle = farbe(e.nm); q.beginPath(); q.arc(-2 * k, 0, 3.4 * k, 0, 7); q.fill();
    q.shadowColor = farbe(e.nm); q.shadowBlur = icon ? 0 : 12; q.beginPath(); q.arc(-2 * k, 0, 2 * k, 0, 7); q.fill();
  } else if (e.typ === 'lampe') {
    const col = e.spektrum === 0 || e.spektrum === 6 ? (e.spektrum === 6 ? '#ffcf8a' : '#fff6de') : farbe([0, 656, 589, 436, 640, 587][e.spektrum]);
    q.translate(cx, cy); q.rotate(e.w);
    const glut = e.spektrum === 0 ? 'rgba(255,246,222,.35)' : e.spektrum === 6 ? 'rgba(255,207,138,.35)' : farbe([0, 656, 589, 436, 640, 587][e.spektrum], .35);
    if (!icon) { const gr = q.createRadialGradient(0, 0, 0, 0, 0, 46 * k); gr.addColorStop(0, glut); gr.addColorStop(1, 'rgba(0,0,0,0)'); q.fillStyle = gr; q.beginPath(); q.arc(0, 0, 46 * k, 0, 7); q.fill(); }
    q.fillStyle = '#2a2d5e'; q.beginPath(); q.arc(-8 * k, 0, 20 * k, Math.PI * .5, Math.PI * 1.5); q.lineTo(4 * k, -20 * k); q.lineTo(4 * k, 20 * k); q.fill();
    q.fillStyle = col; q.beginPath(); q.arc(-6 * k, 0, 9 * k, 0, 7); q.fill();
  } else if (e.typ === 'spiegel' || e.typ === 'hohlspiegel') {
    q.translate(cx, cy); q.rotate(e.w); const h = e.l / 2 * k, kr = e.typ === 'hohlspiegel' ? Math.min(.35, e.l / 4 / Math.abs(e.f)) * (e.f > 0 ? 1 : -1) * e.l * k : 0;
    q.strokeStyle = '#3a3e7a'; q.lineWidth = 7 * k; q.beginPath(); q.moveTo(-h, 4 * k); q.quadraticCurveTo(0, 4 * k - kr * 2, h, 4 * k); q.stroke();
    q.strokeStyle = '#e8eefc'; q.lineWidth = Math.max(2, 3 * k); q.beginPath(); q.moveTo(-h, 0); q.quadraticCurveTo(0, -kr * 2, h, 0); q.stroke();
  } else if (e.typ === 'linse') {
    q.translate(cx, cy); q.rotate(e.w); const h = e.l / 2 * k, b = Math.max(3, Math.min(e.l * .22, 2400 / Math.abs(e.f || 1))) * k * (e.f > 0 ? 1 : -1);
    q.fillStyle = GLASFARBE[e.glas] + '.13)'; q.strokeStyle = GLASFARBE[e.glas] + '.75)'; q.lineWidth = 1.5;
    q.beginPath(); if (e.f > 0) { q.moveTo(-h, 0); q.quadraticCurveTo(0, -b * 2, h, 0); q.quadraticCurveTo(0, b * 2, -h, 0); }
    else { const d = 4 * k - b; q.moveTo(-h, -d); q.quadraticCurveTo(0, -4 * k, h, -d); q.lineTo(h, d); q.quadraticCurveTo(0, 4 * k, -h, d); q.closePath(); }
    q.fill(); q.stroke();
  } else if (e.typ === 'prisma') {
    const R = e.s / Math.sqrt(3) * k; q.fillStyle = GLASFARBE[e.glas] + '.12)'; q.strokeStyle = GLASFARBE[e.glas] + '.8)'; q.lineWidth = 1.6;
    q.beginPath(); for (let i = 0; i < 3; i++) { const a = e.w + i * 2 * Math.PI / 3; i ? q.lineTo(cx + Math.cos(a) * R, cy + Math.sin(a) * R) : q.moveTo(cx + Math.cos(a) * R, cy + Math.sin(a) * R); } q.closePath(); q.fill(); q.stroke();
  } else if (e.typ === 'block') {
    q.translate(cx, cy); q.rotate(e.w); q.fillStyle = GLASFARBE[e.glas] + '.11)'; q.strokeStyle = GLASFARBE[e.glas] + '.75)'; q.lineWidth = 1.5;
    q.beginPath(); q.roundRect(-e.b / 2 * k, -e.h / 2 * k, e.b * k, e.h * k, 3 * k); q.fill(); q.stroke();
  } else if (e.typ === 'filter') {
    const [a, b2, c2, d] = linie(e.l); q.strokeStyle = farbe(e.nm, .7); q.lineWidth = 7 * k; q.beginPath(); q.moveTo(a, b2); q.lineTo(c2, d); q.stroke();
  } else if (e.typ === 'pol') {
    q.translate(cx, cy); q.rotate(e.w); const h = e.l / 2 * k; q.strokeStyle = '#5a5e9a'; q.lineWidth = 7 * k; q.beginPath(); q.moveTo(-h, 0); q.lineTo(h, 0); q.stroke();
    q.strokeStyle = '#f6f1e7'; q.lineWidth = 1.2; const sx = Math.cos(e.achse) * 6 * k;
    for (let u = -h + 6 * k; u < h - 4 * k; u += 9 * k) { q.beginPath(); q.moveTo(u - sx / 2, -3 * k); q.lineTo(u + sx / 2, 3 * k); q.stroke(); }
  } else if (e.typ === 'spalt') {
    q.translate(cx, cy); q.rotate(e.w); const h = e.l / 2 * k; q.strokeStyle = '#2f3366'; q.lineWidth = 6 * k; q.beginPath(); q.moveTo(-h, 0); q.lineTo(h, 0); q.stroke();
    q.strokeStyle = '#06071a'; q.lineWidth = 7 * k; const m = Math.min(e.n, 9), ab = Math.min(8, 30 / m) * k;
    for (let i = 0; i < m; i++) { const u = (i - (m - 1) / 2) * ab; q.beginPath(); q.moveTo(u - .9 * k, 0); q.lineTo(u + .9 * k, 0); q.stroke(); }
  } else if (e.typ === 'schirm') {
    const [a, b2, c2, d] = linie(e.l); q.strokeStyle = '#d8d3c4'; q.globalAlpha = .55; q.lineWidth = 4 * k; q.beginPath(); q.moveTo(a, b2); q.lineTo(c2, d); q.stroke(); q.globalAlpha = 1;
    const sc = L.erg?.schirme?.find(x => x.id === e.id);
    if (sc && !icon) { // Bild auf dem Schirm, leuchtend
      q.globalCompositeOperation = 'lighter'; const n = sc.rgb.length, dx = (c2 - a) / n, dy = (d - b2) / n, nx = -dy / Math.hypot(dx, dy || 1e-9), ny = dx / Math.hypot(dx, dy || 1e-9);
      for (let i = 0; i < n; i++) { const [r, gg, b] = sc.rgb[i]; if (r + gg + b < .004) continue; const f = v => Math.round(255 * Math.min(1, Math.pow(v, 1 / 2.2)));
        q.strokeStyle = `rgb(${f(r)},${f(gg)},${f(b)})`; q.lineWidth = Math.abs(dx) + Math.abs(dy) + 1; q.beginPath(); q.moveTo(a + dx * (i + .5) - nx * 7 * k, b2 + dy * (i + .5) - ny * 7 * k); q.lineTo(a + dx * (i + .5) + nx * 7 * k, b2 + dy * (i + .5) + ny * 7 * k); q.stroke(); }
      q.globalCompositeOperation = 'source-over';
    }
  } else if (e.typ === 'dipol') {
    // Stab mit schwingender Ladung: Vorzeichen und Groesse aus dem Dipolmoment des Kerns (im Werkzeug: ruhend)
    const h = e.l / 2 * k, p = icon ? .8 : (WM.dp || 0), r0 = 5.5 * k, hx = c * h, hy = sn * h;
    q.strokeStyle = '#3a3e7a'; q.lineWidth = 4.5 * k; q.beginPath(); q.moveTo(cx - hx, cy - hy); q.lineTo(cx + hx, cy + hy); q.stroke();
    q.strokeStyle = '#e8eefc'; q.lineWidth = Math.max(1.4, 1.6 * k); q.beginPath(); q.moveTo(cx - hx, cy - hy); q.lineTo(cx + hx, cy + hy); q.stroke();
    for (const sg of [1, -1]) { const qq = p * sg, r = r0 * (.45 + .55 * Math.abs(qq)), x = cx + sg * hx, y = cy + sg * hy; q.fillStyle = qq >= 0 ? '#ff5a5f' : '#4da3ff'; if (!icon) { q.shadowColor = q.fillStyle; q.shadowBlur = 14 * Math.abs(qq); }
      q.beginPath(); q.arc(x, y, r, 0, 7); q.fill(); q.shadowBlur = 0; if (r > 3.2) { q.strokeStyle = '#0f1033'; q.lineWidth = 1.4; q.beginPath(); q.moveTo(x - r * .5, y); q.lineTo(x + r * .5, y); if (qq >= 0) { q.moveTo(x, y - r * .5); q.lineTo(x, y + r * .5); } q.stroke(); } }
  } else if (e.typ === 'wand') {
    const [a, b2, c2, d] = linie(e.l); q.strokeStyle = '#000'; q.lineWidth = 9 * k; q.beginPath(); q.moveTo(a, b2); q.lineTo(c2, d); q.stroke();
    q.strokeStyle = '#3a3e7a'; q.lineWidth = 1.5; q.beginPath(); q.moveTo(a, b2); q.lineTo(c2, d); q.stroke();
  } else if (e.typ === 'strahlteiler') {
    q.translate(cx, cy); q.rotate(e.w); const h = e.l / 2 * k; q.fillStyle = 'rgba(150,200,255,.16)'; q.fillRect(-h, -3 * k, 2 * h, 6 * k);
    q.strokeStyle = 'rgba(232,238,252,.85)'; q.lineWidth = Math.max(1.5, 2 * k); q.setLineDash([6 * k, 4 * k]); q.beginPath(); q.moveTo(-h, 0); q.lineTo(h, 0); q.stroke(); q.setLineDash([]);
  } else if (e.typ === 'tropfen') {
    const R = e.r * k; q.fillStyle = 'rgba(110,190,255,.13)'; q.strokeStyle = 'rgba(150,215,255,.75)'; q.lineWidth = 1.5; q.beginPath(); q.arc(cx, cy, R, 0, 7); q.fill(); q.stroke();
    q.strokeStyle = 'rgba(255,255,255,.5)'; q.lineWidth = Math.max(1.2, R * .06); q.beginPath(); q.arc(cx, cy, R * .72, Math.PI * 1.1, Math.PI * 1.45); q.stroke();
  } else if (e.typ === 'streu' || e.typ === 'kalkspat') {
    q.translate(cx, cy); q.rotate(e.w); const bw = e.b * k, bh = e.h * k;
    q.fillStyle = e.typ === 'kalkspat' ? 'rgba(255,238,215,.1)' : e.art ? 'rgba(230,232,245,.07)' : 'rgba(110,160,255,.06)';
    q.strokeStyle = e.typ === 'kalkspat' ? 'rgba(255,228,200,.65)' : 'rgba(170,190,240,.35)'; q.lineWidth = 1.4; q.beginPath(); q.roundRect(-bw / 2, -bh / 2, bw, bh, 4 * k); q.fill(); q.stroke();
    if (e.typ === 'kalkspat') { q.strokeStyle = 'rgba(255,228,200,.45)'; q.setLineDash([4, 4]); const a = e.achse, d = Math.min(bw, bh) * .42; q.beginPath(); q.moveTo(-Math.cos(a) * d, -Math.sin(a) * d); q.lineTo(Math.cos(a) * d, Math.sin(a) * d); q.stroke(); q.setLineDash([]); }
    else if (!icon) { q.fillStyle = e.art ? 'rgba(235,235,245,.22)' : 'rgba(140,180,255,.22)'; for (let i = 0; i < 70; i++) { const u = ((i * 97.13) % 1 - .5) * bw, v = ((i * 61.7) % 1 - .5) * bh; q.fillRect(u, v, 1.4, 1.4); } }
  } else if (e.typ === 'leucht') {
    const [a, b2, c2, d] = linie(e.l); q.strokeStyle = farbe(e.aus, .55); q.lineWidth = 7 * k; q.beginPath(); q.moveTo(a, b2); q.lineTo(c2, d); q.stroke();
    q.strokeStyle = farbe(e.kante, .5); q.lineWidth = 1.5; q.setLineDash([3, 4]); q.beginPath(); q.moveTo(a, b2); q.lineTo(c2, d); q.stroke(); q.setLineDash([]);
  } else if (e.typ === 'zelle') {
    q.translate(cx, cy); q.rotate(e.w); const h = e.l / 2 * k; q.fillStyle = '#3b3f6e'; q.beginPath(); q.roundRect(-h, -2 * k, 2 * h, 12 * k, 3 * k); q.fill();
    q.fillStyle = ['#e8c27a', '#c9d2e6', '#e3e3d6', '#a9b3c4', '#d98b5f', '#d7dbe3'][e.kathode] || '#ccc'; q.fillRect(-h, -3 * k, 2 * h, 3 * k);
    const ze = L.erg?.zellen?.find(x => x.id === e.id);
    if (ze && !icon) { q.rotate(-e.w); q.fillStyle = ze.strom > 1e-6 ? '#fff4b8' : '#a9a8d6'; q.font = '600 11px "Cascadia Mono",Consolas,monospace'; q.textAlign = 'center';
      q.fillText(ze.strom > 1e-6 ? `Strom ${de(ze.strom * 100, 1)} % · Eₖ ≤ ${de(ze.ekin_max_ev, 2)} eV` : 'kein Strom', 0, -18 * k - 10); q.textAlign = 'left'; }
  } else if (e.typ === 'pfeil') {
    q.translate(cx, cy); q.rotate(e.w); const H = e.hoehe * k, col = e.spektrum === 0 ? '#fff6de' : e.spektrum === 6 ? '#ffcf8a' : farbe([0, 656, 589, 436, 640, 587][e.spektrum]);
    q.strokeStyle = col; q.fillStyle = col; q.lineWidth = Math.max(2, 3 * k); q.beginPath(); q.moveTo(0, 0); q.lineTo(0, -H + 8 * k); q.stroke();
    q.beginPath(); q.moveTo(0, -H); q.lineTo(-6 * k, -H + 11 * k); q.lineTo(6 * k, -H + 11 * k); q.closePath(); q.fill();
  } else if (e.typ === 'ziel') {
    const zt = L.erg?.ziele?.find(x => x.id === e.id), an = zt?.getroffen && zt.summe > .004, R = e.r * k;
    if (an && !icon) { q.fillStyle = farbe(zt.nm, .25 + .1 * Math.sin(t / 150)); q.beginPath(); q.arc(cx, cy, R * 1.9, 0, 7); q.fill(); }
    for (const [f, col] of [[1, '#f6f1e7'], [.66, '#ff5a5f'], [.33, '#f6f1e7']]) { q.fillStyle = an ? farbe(zt.nm) : col; q.globalAlpha = an ? 1 - f * .4 : .9; q.beginPath(); q.arc(cx, cy, R * f, 0, 7); q.fill(); }
    q.globalAlpha = 1;
    if (zt && !icon && (L.modus === 'raetsel' || L.sel === e.id || zt.kohaerent)) { q.fillStyle = '#f6f1e7'; q.font = '600 11px "Cascadia Mono",Consolas,monospace'; q.textAlign = 'center'; q.fillText(de((zt.summe || 0) * 100, 1) + ' %', cx, cy + R + 16); q.textAlign = 'left'; }
  }
  q.restore();
  if (e.fest && !icon && e.typ !== 'ziel') { const [px, py] = S(e.x, e.y); q.fillStyle = '#a9a8d6'; q.beginPath(); q.arc(px, py, 2.2, 0, 7); q.fill(); }
}
// ---------- Wellenmodus: Licht als Welle (FDTD der Maxwell-Gleichungen im Rust-Kern, kern/src/wellen.rs) ----------
// Darstellungstrick: Die Wellenlaenge wird 75 000-fach vergroessert (0,075 mm Tisch je nm: 632,8 nm -> 47,5 mm), sonst waeren
// die Wellen auf einem 1,2-m-Tisch unsichtbar klein. Spaltbreiten in Mikrometer werden mit demselben Faktor vergroessert.
const MM_PRO_NM = .075;
const WM = { feld: 'EB', dp: 0, bmax: 0, psiS: 0, kenn: null, ph: null, an: false, gitter: null, zelle: 0, darst: ruhig ? 'hell' : 'welle', lauf: true, puls: false, ms: .6, imax: 0, pmax: 0, ruhe: 0, bc: null, bctx: null, bild: null, schirme: [], schirmeK: null, farben: [], kfarbe: null, abgleich: [1, 1, 1], verworfen: 0, info: null, nr: 0 };
const WELLEN_REGLER = {
  laser: [REGLER.laser[0], ['breite', 'Strahlbreite', 0, 700, 1, v => v ? de(v) + ' mm' : 'schmal']],
  spalt: [['b', 'Spaltbreite', .2, 6, .05, v => de(v, 2) + ' µm → ' + de(v * 1000 * MM_PRO_NM) + ' mm'], ['g', 'Spaltabstand', .5, 12, .05, v => de(v, 2) + ' µm → ' + de(v * 1000 * MM_PRO_NM) + ' mm']],
  dipol: [['nm', 'Wellenlänge', 380, 750, .1, v => nmText(v) + ' → ' + de(v * MM_PRO_NM, 1) + ' mm']],
};
function reglerVon(e) { return (WM.an && WELLEN_REGLER[e.typ]) || REGLER[e.typ] || []; }
// Tunnel-Aufbau: gleichseitige Prismen (s = 340 mm, Umkreis R = s/sqrt 3 = 196,3 mm); das obere ist am unteren Prisma gespiegelt,
// 12 mm Luftspalt (= 0,25 der vergroesserten Wellenlaenge 47,5 mm). Der Laser tritt senkrecht durch die linke untere Flaeche (bei 70 % zur
// oberen Ecke hin, Punkt (441, 460)) und trifft innen unter 60 Grad auf die Spaltflaeche (Grenzwinkel BK7: 41,3 Grad).
const WELLEN_VORLAGEN = [
  { name: 'Beugung an der Kante', text: 'Licht im Schatten',
    info: 'Eine Wand verdeckt die untere Hälfte des Strahls. Nach der Strahlenoptik gäbe es dahinter eine scharfe Schattengrenze. Die Welle läuft aber um die Kante herum: Im Schatten ist es nicht ganz dunkel, auf der hellen Seite entstehen Streifen (Fresnel-Beugung). Genau an der geometrischen Schattengrenze kommt ein Viertel der Intensität an.',
    // Kante 300 mm vor dem Schirm, breiter Strahl knapp ueber der Kante: Fresnel-Laenge sqrt(lambda L / 2) = 84 mm, also
    // 1. Maximum 1,37 bei 103 mm, 1. Minimum 0,78 bei 158 mm ueber der Kante (gemessen im Browser: 1,38 bei 105 mm, 0,77 bei 167 mm, Kante 0,255)
    el: () => [V('laser', 90, 300, 0, { breite: 700 }), V('wand', 760, 520, 90, { l: 340 }), V('schirm', 1060, 350, 90, { l: 660 })] },
  { name: 'Einzelspalt', text: 'Eine Öffnung, viele Richtungen',
    info: 'Der Spalt ist nur 2,5 Wellenlängen breit (1,6 µm, 75 000-fach vergrößert). Dahinter läuft die Welle auseinander. Unter dem Winkel mit sin α = λ/b löschen sich die Wellen aus der oberen und der unteren Spalthälfte genau aus: das erste dunkle Minimum.',
    el: () => [V('laser', 90, 350, 0, { breite: 480 }), V('spalt', 380, 350, 90, { l: 720, n: 1, b: 1.6, g: 10 }), V('schirm', 1080, 350, 90, { l: 680 })] },
  { name: 'Doppelspalt (echt)', text: 'Zwei Kreiswellen überlagern sich',
    info: 'Zwei schmale Spalte im Abstand g = 3,8 Wellenlängen. Hinter ihnen überlagern sich zwei Kreiswellen. Wo Berg auf Berg trifft, entstehen helle Streifen, ihr Abstand auf dem Schirm ist etwa λ·L/g. Schau zwischen Spalt und Schirm: Die hellen Bahnen sind schon unterwegs zu sehen.',
    el: () => [V('laser', 90, 350, 0, { breite: 480 }), V('spalt', 380, 350, 90, { l: 720, n: 2, b: .6, g: 2.4 }), V('schirm', 1080, 350, 90, { l: 680 })] },
  { name: 'Tunneleffekt', text: 'Totalreflexion, aber nicht ganz',
    info: 'Im unteren Prisma trifft das Licht unter 60° auf die Fläche, mehr als der Grenzwinkel von Glas (41°): Totalreflexion. Liegt aber ein zweites Prisma weniger als eine Wellenlänge daneben, springt ein Teil der Welle über den Luftspalt (frustrierte Totalreflexion). Zieh das obere Prisma weg: Je breiter der Spalt, desto weniger kommt durch. Genauso tunneln Elektronen durch eine Energiebarriere.',
    el: () => [V('laser', 311, 535, -30, { nm: 632.8, breite: 140 }), V('prisma', 560, 470, 90, { s: 340, glas: 0 }), V('prisma', 560, 261.7, 150, { s: 340, glas: 0 }), V('schirm', 1000, 126, 60, { l: 280 }), V('schirm', 1000, 606, 120, { l: 280 })] },
  { name: 'Linse mit Beugungsscheibchen', text: 'Kein Brennpunkt ist ein Punkt',
    info: 'Eine Blende lässt 310 mm des breiten Strahls auf die Linse. Im Brennpunkt entsteht kein unendlich kleiner Punkt, sondern ein Beugungsscheibchen mit dunklen Rändern und schwachen Nebenmaxima. Seine Breite (etwa 2·λ·f/D) begrenzt die Schärfe jedes Fernrohrs und Mikroskops.',
    el: () => [V('laser', 90, 350, 0, { breite: 700 }), V('wand', 380, 95, 90, { l: 190 }), V('wand', 380, 605, 90, { l: 190 }), V('linse', 380, 350, 90, { f: 420, l: 310, glas: 0 }), V('schirm', 818, 350, 90, { l: 360 })] },
  { name: 'Doppelspalt mit weißem Licht', text: 'Bunte Streifen, weiße Mitte',
    info: 'Dieselben zwei Spalte, aber mit weißem Licht (im Modell drei Farben: 450, 550 und 630 nm, jede auf ihrem eigenen Gitter). In der Mitte sind alle Wege gleich lang: Alle Farben sind dort hell, zusammen weiß. Daneben liegen die Streifen jeder Farbe bei y ≈ λ·L/g: Blau innen, Rot außen. Darum haben die Streifen bunte Ränder, und weiter außen verwaschen sie.',
    // g = 2,4 um -> 180 mm; L = 700 mm: 1. Maximum Blau 133 mm, Gruen 165 mm, Rot 190 mm (L tan(asin(lambda/g)))
    el: () => [V('lampe', 90, 350, 0, { spektrum: 0, breite: 480, strahlen: 5 }), V('spalt', 380, 350, 90, { l: 720, n: 2, b: .6, g: 2.4 }), V('schirm', 1080, 350, 90, { l: 680 })] },
  { name: 'Prisma als Welle', text: 'Jede Farbe ihre Brechzahl',
    info: 'Weißes Licht fällt auf ein Prisma aus SF11 (Schwerflintglas). Jede Farbe läuft auf ihrem eigenen Gitter mit ihrer eigenen Brechzahl: Blau n = 1,82, Rot n = 1,78. Blau wird darum stärker abgelenkt (etwa 5° mehr). Der Strahl ist hier nur wenige Wellenlängen breit und läuft selbst etwas auseinander, deshalb trennen sich die Farben vor allem an den Rändern: Blau auf der einen, Rot auf der anderen Seite. Genau das begrenzt das Auflösungsvermögen eines Prismas.',
    // Symmetrischer Durchgang (minimale Ablenkung SF11 bei 550 nm: 2 asin(n/2) - 60 = 66 Grad): Einfall -33 Grad, Austritt +33 Grad
    // Prisma s = 420 mm (Umkreis 242,5 mm): Mitte der Eintrittsflaeche (315, 240), der Austrittsflaeche (525, 240); Schirm 450 mm hinter dem Prisma, quer zum Strahl
    el: () => [V('lampe', 122, 365, -33, { spektrum: 0, breite: 220, strahlen: 5 }), V('prisma', 420, 300, -90, { s: 420, glas: 2 }), V('schirm', 903, 485, 123, { l: 400 })] },
  { name: 'Hertzscher Dipol', text: 'Eine Antenne strahlt', art: 'dipol',
    info: 'Im Stab schwingt Ladung auf und ab, mit der Frequenz f = c/λ. Beschleunigte Ladung strahlt: Die Feldlinien des E-Felds schnüren sich vom Stab ab und laufen als geschlossene Schleifen davon. Quer zum Stab ist die Strahlung am stärksten, längs des Stabs null, dazwischen gilt I ∝ sin²θ. Das B-Feld steht senkrecht auf dem Tisch, also senkrecht auf E, und weit weg laufen E und B im Gleichtakt: E = c·B.',
    el: () => [V('dipol', 600, 350, 90)] },
  { name: 'Photonen am Doppelspalt', text: 'Einzeln und doch Welle', art: 'photonen',
    info: 'Der Laser ist so stark abgeschwächt, dass die Photonen einzeln ankommen. Jedes landet an einem zufälligen Ort, aber nicht irgendwo: Die Wahrscheinlichkeit ist proportional zur Intensität |E|² der gerechneten Welle (Born-Regel). Nach wenigen Treffern sieht man nur Zufall, nach Tausenden das Streifenmuster. Schalte den Welcher-Weg-Detektor ein: Weiß man, durch welchen Spalt jedes Photon ging, verschwinden die Streifen.',
    el: () => [V('laser', 90, 350, 0, { breite: 480 }), V('spalt', 380, 350, 90, { l: 720, n: 2, b: .6, g: 2.4, weg: false }), V('schirm', 1080, 350, 90, { l: 680 })] },
];
const wmKern = () => ctx?.A?.k;
const wmBereit = () => !!wmKern()?.wellenDa?.();
function setzeAnsicht(an) {
  an = !!an && wmBereit();
  if (an && L.show) showStop();
  WM.an = an; root.classList.toggle('lb-wm-modus', an);
  root.querySelectorAll('[data-ansicht]').forEach(b => b.setAttribute('aria-checked', String((b.dataset.ansicht === 'wellen') === an)));
  root.querySelector('.lb-marke').textContent = an ? 'WAVE' : 'LIGHT';
  root.querySelector('.lb-wm-hinweis').hidden = !an;
  if (an) { if (L.modus === 'raetsel') { L.modus = 'frei'; L.raetsel = null; } wmGitter(); L.erg = null; }
  else { L.wvorlage = null; WM.ph = null; }
  werkzeugBauen();
  neuRechnen(); wmLeiste(); panel();
}
function wmGitter() {
  const z = innerWidth < 760 ? 4 : 3; // Handy: groebere Zellen, kleineres Gitter
  if (WM.gitter && WM.zelle === z) return;
  WM.zelle = z; WM.gitter = wmKern().wellenNeu(TB, TH, z, MM_PRO_NM); WM.puls = false; WM.imax = 0; WM.pmax = 0; WM.bc = null; L.rechnen = true;
}
function ladeWellenVorlage(i) {
  if (L.el.length) merke(); L.modus = 'frei'; L.raetsel = null; L.vorlage = null; L.wvorlage = i;
  L.el = WELLEN_VORLAGEN[i].el().map(e => ({ ...e, id: L.nid++ })); L.sel = null; einflug();
  WM.ph = WELLEN_VORLAGEN[i].art === 'photonen' ? phNeu(WM.ph?.rate) : null; WM.kenn = null; WM.bmax = 0; WM.psiS = 0;
  if (!WM.an) setzeAnsicht(true);
  const k = wmKern(); if (WM.an && k) { k.wellenDauer(); k.wellenLeeren(); } WM.puls = false; WM.imax = 0; WM.pmax = 0;
  neuRechnen(); werkzeugBauen(); wmLeiste(); panel();
}
function wmLeiste() {
  if (!root) return; const q = s => root.querySelector(`[data-wm="${s}"]`);
  q('darst').textContent = WM.darst === 'welle' ? '≈ Welle' : '◐ Helligkeit';
  q('puls').textContent = WM.puls ? '● Dauerlicht' : '⚡ Puls';
  q('lauf').textContent = WM.lauf ? '❚❚' : '▶'; q('lauf').setAttribute('aria-label', WM.lauf ? 'Anhalten' : 'Weiterlaufen');
}
function wmKnopf(was) {
  const k = wmKern(); if (!k) return;
  if (was === 'darst') WM.darst = WM.darst === 'welle' ? 'hell' : 'welle';
  if (was === 'puls') { if (WM.puls) k.wellenDauer(); else { k.wellenPuls(); WM.lauf = true; } WM.puls = !WM.puls; }
  if (was === 'lauf') WM.lauf = !WM.lauf;
  WM.ruhe = 0; wmLeiste();
}
function wmAufbau() {
  L.rechnen = false; const k = wmKern();
  try { WM.verworfen = k.wellenAufbau(TB, TH, L.el.map(datensatz)); } catch (err) { console.error(err); }
  WM.ruhe = 0; WM.info = k.wellenInfo(); wmFarben(); WM.kenn = null;
  if (WM.ph && L.wvorlage != null && WELLEN_VORLAGEN[L.wvorlage]?.art !== 'photonen') WM.ph = null;
  if (WM.ph) { phLeeren(); const F = k.wellenFelder(); WM.ph.bereit = Math.round(2.4 * (F.nx - 2 * F.rand)); }
  const f = WM.info.faktor, nms = WM.farben.length ? [...WM.farben].sort((a, b) => a - b) : [WM.info.nm];
  root.querySelector('.lb-wm-faktor').textContent = '×' + de(f);
  const weg = k.wellenWeg?.();
  root.querySelector('.lb-wm-satz').textContent = weg ? `Licht hier ${de(f)}-mal vergrößert: ${de(nms[0], 1)} nm werden ${de(nms[0] * MM_PRO_NM, 1)} mm. Welcher Weg (Modell): je Spalt ein eigenes Gitter, nur dieser Spalt offen.` : nms.length === 1 ? `Licht hier ${de(f)}-mal vergrößert, damit man die Wellen sieht: ${de(nms[0], 1)} nm werden ${de(nms[0] * MM_PRO_NM, 1)} mm.`
    : `Licht hier ${de(f)}-mal vergrößert, damit man die Wellen sieht. ${nms.length} Farben, je ein eigenes Gitter: ${nms.map(n => de(n, 0) + ' nm → ' + de(n * MM_PRO_NM, 1) + ' mm').join(', ')}.`;
}
// Farbkanaele: Wellenlaengen, Anzeigefarben (0..1) und Weissabgleich. **Darstellungstrick**: Die Farbanteile werden so gewichtet,
// dass gleich helle Kanaele zusammen Weiss ergeben (wie beim Bildschirm, der aus R, G und B mischt).
function wmFarben() {
  const k = wmKern(), K = k.wellenKanaele ? k.wellenKanaele() : [{ nm: WM.info?.nm || 550 }];
  WM.farben = K.map(c => c.nm); WM.kfarbe = WM.farben.map(n => rgb(n).map(v => v / 255));
  const sum = [0, 1, 2].map(i => WM.kfarbe.reduce((a, c) => a + c[i], 0));
  WM.abgleich = sum.map(v => WM.kfarbe.length > 1 ? 1 / Math.max(1, v) : 1);
}
function wmTakt() {
  const k = wmKern(); if (!k) return;
  if (L.rechnen) wmAufbau();
  if (!WM.lauf) return;
  if (ruhig && WM.ruhe > 4000 && !WM.puls) { if (WM.ph) phTakt(); return; } // reduzierte Bewegung: rechnet bis eingeschwungen, dann steht das Bild (Photonen kommen weiter an)
  // gleichmaessiges Tempo: hoechstens 4 Schritte (2 Zellen) je Bild, damit die Wellenberge nicht springen
  // reduzierte Bewegung: Helligkeitsbild schnell einschwingen; Wellenbild dagegen langsamer als sonst (1 Schritt je Bild)
  let n = ruhig ? (WM.darst === 'welle' ? 1 : Math.max(1, Math.min(40, Math.floor(12 / WM.ms)))) : Math.max(1, Math.min(4, Math.floor(9 / WM.ms)));
  if (WM.ph && WM.ruhe < WM.ph.bereit) n = Math.max(n, Math.min(16, Math.floor(14 / WM.ms))); // Photonen: Einschwingen im Zeitraffer
  const t0 = performance.now(); k.wellenSchritt(n); WM.ms = .9 * WM.ms + .1 * Math.max(.01, (performance.now() - t0) / n); WM.ruhe += n;
  if (WM.ph) phTakt();
}
function wmBild(t) {
  const k = wmKern(), r = cv.getBoundingClientRect(), W2 = r.width, H2 = r.height;
  g.setTransform(dpr, 0, 0, dpr, 0, 0); g.globalCompositeOperation = 'source-over'; g.filter = 'none'; g.globalAlpha = 1; g.clearRect(0, 0, W2, H2);
  const [x0, y0] = S(0, 0), tw = TB * L.s, th = TH * L.s;
  g.fillStyle = '#03041a'; g.beginPath(); g.roundRect(x0, y0, tw, th, 18); g.fill();
  if (!k || !WM.gitter) return;
  const F = k.wellenFelder(), { nx, ny, rand } = F, iw = nx - 2 * rand, ih = ny - 2 * rand;
  const K = k.wellenKanaele ? k.wellenKanaele() : [{ nm: WM.info?.nm || 550, ez: F.ez, iq: F.iq }], nk = K.length;
  const TE = k.wellenTE ? k.wellenTE() : null; WM.dp = TE ? TE.p : 0;
  if (!WM.kfarbe || WM.kfarbe.length !== nk) wmFarben();
  if (!WM.bc || WM.bc.width !== iw || WM.bc.height !== ih) { WM.bc = document.createElement('canvas'); WM.bc.width = iw; WM.bc.height = ih; WM.bctx = WM.bc.getContext('2d'); WM.bild = WM.bctx.createImageData(iw, ih); }
  // Helligkeitsmassstab: fast das Maximum der gemittelten Intensitaet (Brennpunkte duerfen ueberstrahlen), weich nachgefuehrt
  if (WM.nr++ % 8 === 0 || !(WM.imax > 0)) {
    const pr = []; for (let j = rand; j < ny - rand; j += 3) for (let i = rand; i < nx - rand; i += 3) { const q = j * nx + i, a = F.art[q]; if (a === 0 || a === 1 || a === 5) { let s = 0; for (let c = 0; c < nk; c++) s = Math.max(s, K[c].iq[q]); pr.push(s); } }
    pr.sort((a, b) => a - b); const p = pr[Math.floor(pr.length * .996)] || 0;
    WM.imax = p > WM.imax ? p : WM.imax * .85 + p * .15;
    WM.schirmeK = K.map((_, c) => k.wellenSchirmeK ? k.wellenSchirmeK(c) : (c ? [] : k.wellenSchirme())); WM.schirme = WM.schirmeK[0];
    let m = 0; for (const L2 of WM.schirmeK) for (const s of L2) for (const v of s.werte) m = Math.max(m, v);
    WM.pmax = m > WM.pmax ? m : WM.pmax * .85 + m * .15;
    root.querySelector('.lb-zahl').textContent = `Maxwell-Gleichungen · ${de(iw)} × ${de(ih)} Zellen à ${de(WM.zelle)} mm${nk > 1 ? ' · ' + nk + (WM.ph && k.wellenWeg?.() ? ' Gitter (je Spalt eins)' : ' Farben') : ''} · ${de(WM.ms, 2)} ms je Schritt`;
  }
  const I0 = Math.max(1e-9, WM.imax), A0 = Math.sqrt(2 * I0), d = WM.bild.data, welle = WM.darst === 'welle';
  const KF = WM.kfarbe, [gr, gg, gb] = WM.abgleich, EZ = K.map(c => c.ez), IQ = K.map(c => c.iq);
  let o = 0;
  if (TE && welle) wmPixelTE(F, TE, d); else // Dipol: zweite Polarisation (E in der Ebene, B senkrecht)
  for (let j = rand; j < ny - rand; j++) {
    let q = j * nx + rand;
    for (let i = 0; i < iw; i++, q++, o += 4) {
      const a = F.art[q];
      let R = 0, G = 0, B = 0;
      for (let c = 0; c < nk; c++) {
        const I = IQ[c][q] / I0; let v;
        if (welle) { const e = EZ[c][q] / A0; v = .2 * Math.sqrt(Math.min(4, I)) + (e > 0 ? .9 * e : 0); } else v = Math.pow(Math.min(4, I), .55);
        const kf = KF[c]; R += kf[0] * v; G += kf[1] * v; B += kf[2] * v;
      }
      R *= gr; G *= gg; B *= gb;
      const mx = Math.max(R, G, B), w = mx > 1 ? Math.min(.8, (mx - 1) * .5) : 0;
      if (mx > 1) { R /= mx; G /= mx; B /= mx; }
      R += w; G += w; B += w;
      if (a === 2) { R = .66; G = .69; B = .8; }                                     // Metall (perfekter Leiter)
      else if (a === 3) { R = R * .3 + .05; G = G * .3 + .05; B = B * .3 + .08; }     // Schlucker
      else if (a === 4) { R = R * .4 + .16; G = G * .4 + .15; B = B * .4 + .13; }     // Schirm
      else if (a === 1 || a === 5) { const tt = Math.min(1, (F.eps[q] - 1) / 1.6); R += .04 * tt; G += .1 * tt; B += .2 * tt; } // Glas leicht getoent
      d[o] = 255 * Math.min(1, R); d[o + 1] = 255 * Math.min(1, G); d[o + 2] = 255 * Math.min(1, B); d[o + 3] = 255;
    }
  }
  WM.bctx.putImageData(WM.bild, 0, 0);
  const z = WM.zelle * L.s, bx = x0 - z / 2, by = y0 - z / 2, bw = iw * z, bh = ih * z;
  g.save(); g.beginPath(); g.roundRect(x0, y0, tw, th, 18); g.clip();
  g.imageSmoothingEnabled = true; g.drawImage(WM.bc, bx, by, bw, bh);
  if (W2 >= 760) { g.globalCompositeOperation = 'lighter'; g.filter = 'blur(9px)'; g.globalAlpha = .45; g.drawImage(WM.bc, bx, by, bw, bh); g.filter = 'none'; g.globalAlpha = 1; g.globalCompositeOperation = 'source-over'; }
  if (TE && welle && WM.feld !== 'B') wmFeldlinien(F, TE);
  g.restore();
  // Bauteile darueber (Spalt und Linse zeigt das Gitter selbst in echter Form)
  for (const e of L.el) { if (e.typ === 'spalt' || e.typ === 'linse') continue; if (e.typ === 'schirm') (WM.ph ? wmSchirmPhotonen(e, t) : wmSchirm(e)); else zeichneElement(g, e, L.s, t, false); }
  auswahl(t); vignette(W2, H2);
  if (TE) wmDipolMessung(F, TE, welle, x0, y0, tw, th);
  if (WM.ph) phZaehler(x0, y0, tw, th, W2);
}
// Schirm im Wellenmodus: Leuchtstreifen mit dem gemittelten Intensitaetsprofil und dahinter die Kurve
function wmSchirm(e) {
  const c = Math.cos(e.w), s = Math.sin(e.w), h = e.l / 2, [ax, ay] = S(e.x - c * h, e.y - s * h), [bx, by] = S(e.x + c * h, e.y + s * h);
  g.strokeStyle = '#d8d3c4'; g.globalAlpha = .45; g.lineWidth = 4 * L.s; g.beginPath(); g.moveTo(ax, ay); g.lineTo(bx, by); g.stroke(); g.globalAlpha = 1;
  const SK = WM.schirmeK || [WM.schirme], prs = SK.map(L2 => L2.find(x => x.id === e.id)); if (!prs[0] || WM.pmax <= 0) return;
  const n = prs[0].werte.length, KF = WM.kfarbe || [rgb(WM.info?.nm || 550).map(v => v / 255)], [gr, gg, gb] = WM.abgleich || [1, 1, 1];
  const qu = L.el.find(x => x.typ === 'laser' || x.typ === 'lampe' || x.typ === 'pfeil');
  const sg = qu && ((qu.x - e.x) * -s + (qu.y - e.y) * c) > 0 ? -1 : 1, nx = -s * sg, ny = c * sg; // Kurve auf der lichtabgewandten Seite
  g.globalCompositeOperation = 'lighter'; g.lineCap = 'butt';
  const lw = Math.hypot(bx - ax, by - ay) / n + .8;
  // Leuchtstreifen: additive Mischung aller Farben (so saehe der Schirm aus)
  for (let i = 0; i < n; i++) {
    let R = 0, G = 0, B = 0;
    for (let k = 0; k < prs.length; k++) { const p = prs[k]; if (!p) continue; const v = Math.pow(Math.min(1, p.werte[i] / WM.pmax), .6), f = KF[k] || KF[0]; R += f[0] * v; G += f[1] * v; B += f[2] * v; }
    R *= gr; G *= gg; B *= gb; const mx = Math.max(R, G, B); if (mx < .02) continue;
    const f = (i + .5) / n, px = ax + (bx - ax) * f, py = ay + (by - ay) * f, sk = 255 / Math.max(1, mx);
    g.strokeStyle = `rgba(${Math.round(R * sk)},${Math.round(G * sk)},${Math.round(B * sk)},${Math.min(1, mx).toFixed(3)})`; g.lineWidth = lw; g.beginPath(); g.moveTo(px - nx * 7, py - ny * 7); g.lineTo(px + nx * 7, py + ny * 7); g.stroke();
  }
  // Intensitaetskurve je Farbe
  for (let k = 0; k < prs.length; k++) {
    const p = prs[k]; if (!p) continue; const f0 = KF[k] || KF[0];
    g.beginPath();
    for (let i = 0; i < n; i++) { const v = Math.min(1.2, p.werte[i] / WM.pmax), f = (i + .5) / n, px = ax + (bx - ax) * f + nx * (12 + 70 * v), py = ay + (by - ay) * f + ny * (12 + 70 * v); i ? g.lineTo(px, py) : g.moveTo(px, py); }
    g.strokeStyle = `rgba(${Math.round(f0[0] * 255)},${Math.round(f0[1] * 255)},${Math.round(f0[2] * 255)},${prs.length > 1 ? .8 : .95})`; g.lineWidth = prs.length > 1 ? 1.3 : 1.6; g.lineJoin = 'round'; g.stroke();
  }
  g.globalCompositeOperation = 'source-over';
  g.strokeStyle = 'rgba(169,168,214,.35)'; g.lineWidth = 1; g.beginPath(); g.moveTo(ax + nx * 12, ay + ny * 12); g.lineTo(bx + nx * 12, by + ny * 12); g.stroke();
}
// ---------- Hertzscher Dipol: zweite Polarisation (TE) im Wellenmodus ----------
// E liegt in der Tischebene (Ex, Ey), B steht senkrecht darauf (Hz). Im Gitter zeigt z in den Tisch hinein (x rechts, y unten):
// Hz > 0 = B in den Tisch (⊗, blau), Hz < 0 = B aus dem Tisch heraus (⊙, koralle).
// E-Feldlinien: Hoehenlinien der Stromfunktion psi = Integral Hz dt (der Kern rechnet psi mit); ihre Dichte ist proportional zu |E| (im Glas zu |D| = eps |E|).
function wmPixelTE(F, TE, d) {
  const { nx, ny, rand } = F, f = WM.feld;
  if (WM.nr % 8 === 1 || !(WM.bmax > 0)) {
    const pr = []; for (let j = rand; j < ny - rand; j += 3) for (let i = rand; i < nx - rand; i += 3) { const q = j * nx + i; if (Math.hypot(i - TE.i, j - TE.j) > 6) pr.push(TE.ib[q]); }
    pr.sort((a, b) => a - b); const p = pr[Math.floor(pr.length * .99)] || 0; WM.bmax = p > WM.bmax ? p : WM.bmax * .85 + p * .15;
  }
  const B0 = Math.sqrt(2 * Math.max(1e-12, WM.bmax)), E0 = B0; // E = c B: gleicher Massstab fuer beide
  let o = 0;
  for (let j = rand; j < ny - rand; j++) for (let i = rand, q = j * nx + rand; i < nx - rand; i++, q++, o += 4) {
    let R = .012, G = .016, B = .07;
    if (f !== 'E') {
      const b = (TE.hz[q] + TE.hz[q - 1] + TE.hz[q - nx] + TE.hz[q - nx - 1]) / (4 * B0), a = Math.pow(Math.min(1, Math.abs(b)), .75) * (f === 'EB' ? .62 : .95);
      if (b > 0) { R += .3 * a; G += .64 * a; B += .93 * a; } else { R += 1 * a; G += .35 * a; B += .37 * a; }
    } else {
      const ex = .5 * (TE.ex[q] + TE.ex[q - 1]), ey = .5 * (TE.ey[q] + TE.ey[q - nx]), v = .22 * Math.pow(Math.min(1, Math.hypot(ex, ey) / E0), .8);
      R += v; G += .95 * v; B += .7 * v;
    }
    const a = F.art[q];
    if (a === 2) { R = .66; G = .69; B = .8; } else if (a === 3 || a === 4) { R = R * .4 + .1; G = G * .4 + .1; B = B * .4 + .12; } else if (a === 1 || a === 5) { const tt = Math.min(1, (F.eps[q] - 1) / 1.6); R += .04 * tt; G += .1 * tt; B += .2 * tt; }
    d[o] = 255 * Math.min(1, R); d[o + 1] = 255 * Math.min(1, G); d[o + 2] = 255 * Math.min(1, B); d[o + 3] = 255;
  }
}
function wmFeldlinien(F, TE) {
  const { nx, ny, rand } = F, P = TE.psi, st = 2;
  if (WM.nr % 8 === 1 || !(WM.psiS > 0)) {
    const pr = []; for (let j = rand; j < ny - rand; j += 4) for (let i = rand; i < nx - rand; i += 4) if (Math.hypot(i - TE.i, j - TE.j) > 10) pr.push(Math.abs(P[j * nx + i]));
    pr.sort((a, b) => a - b); const p = pr[Math.floor(pr.length * .985)] || 0; WM.psiS = p > WM.psiS ? p : WM.psiS * .8 + p * .2;
  }
  if (!(WM.psiS > 0)) return;
  const D = WM.psiS / 2.4, z = WM.zelle * L.s, [x0, y0] = S(0, 0), X = i => x0 + (i + .5 - rand) * z, Y = j => y0 + (j + .5 - rand) * z, pf = new Path2D(), pt = [0, 0, 0, 0, 0, 0, 0, 0];
  for (let j = rand; j < ny - rand - st; j += st) for (let i = rand; i < nx - rand - st; i += st) {
    if (Math.abs(i - TE.i) < 3 && Math.abs(j - TE.j) < 3) continue; // im Stab selbst keine Linien
    const a = P[j * nx + i], b = P[j * nx + i + st], c = P[(j + st) * nx + i + st], e = P[(j + st) * nx + i];
    const lo = Math.ceil(Math.min(a, b, c, e) / D - .5), hi = Math.min(lo + 10, Math.floor(Math.max(a, b, c, e) / D - .5));
    for (let m = lo; m <= hi; m++) {
      const v = (m + .5) * D; let n = 0;
      const kante = (va, vb, xa, ya, xb, yb) => { if ((va - v) * (vb - v) < 0) { const t = (v - va) / (vb - va); pt[n++] = xa + (xb - xa) * t; pt[n++] = ya + (yb - ya) * t; } };
      kante(a, b, i, j, i + st, j); kante(b, c, i + st, j, i + st, j + st); kante(c, e, i + st, j + st, i, j + st); kante(e, a, i, j + st, i, j);
      for (let k = 0; k + 3 < n; k += 4) { pf.moveTo(X(pt[k]), Y(pt[k + 1])); pf.lineTo(X(pt[k + 2]), Y(pt[k + 3])); }
    }
  }
  g.strokeStyle = 'rgba(255,244,184,.9)'; g.lineWidth = (WM.feld === 'EB' ? 1.15 : 1.35) * (cv.clientWidth < 760 ? .7 : 1); g.lineCap = 'round'; g.stroke(pf);
}
// Messung: Abstrahlcharakteristik (Polardiagramm, Vergleich mit sin²θ) und Fernfeld-Schnitt E und c·B quer zur Achse
function wmDipolMessung(F, TE, welle, x0, y0, tw, th) {
  const k = wmKern(), e = L.el.find(x => x.typ === 'dipol'); if (!e) return;
  const { nx, ny, rand } = F, lam = Math.max(5, (e.nm || 632.8) * MM_PRO_NM / WM.zelle), z = WM.zelle * L.s, klein = cv.clientWidth < 760;
  const rz = Math.min(TE.i - rand, nx - rand - TE.i, TE.j - rand, ny - rand - TE.j) * .82; // Messkreis in Zellen
  if (rz < 3 * lam) return;
  const bereit = WM.ruhe > (rz / S_COURANT) + 10 * lam / S_COURANT;
  if (bereit && (!WM.kenn || WM.nr % 8 === 2)) {
    const v = k.wellenKennlinie(72, rz), m = Math.max(1e-30, ...v.filter(Number.isFinite)); let f = 0;
    const rel = v.map((x, i) => { const r = x / m, s2 = Math.sin(2 * Math.PI * i / 72) ** 2; f = Math.max(f, Math.abs(r - s2)); return r; });
    WM.kenn = { rel, fehler: f, rz };
    const pe = root.querySelector('[data-dipolfehler]'); if (pe) pe.textContent = de(f * 100, 1) + ' %';
  }
  const [cx, cy] = S(e.x, e.y), w0 = e.w;
  // Messkreis auf dem Tisch
  g.save(); g.strokeStyle = 'rgba(246,241,231,.22)'; g.setLineDash([2, 5]); g.lineWidth = 1; g.beginPath(); g.arc(cx, cy, rz * z, 0, 7); g.stroke();
  // Schnittlinie quer zur Achse
  const ux = -Math.sin(w0), uy = Math.cos(w0); g.beginPath(); g.moveTo(cx + ux * 1.5 * lam * z, cy + uy * 1.5 * lam * z); g.lineTo(cx + ux * rz * 1.2 * z, cy + uy * rz * 1.2 * z); g.stroke(); g.setLineDash([]); g.restore();
  // Karte 1: Polardiagramm oben rechts
  const R = Math.max(34, Math.min(74, th * .15)), kx = x0 + tw - R - (klein ? 16 : 34), ky = y0 + R + (klein ? 30 : 46);
  karte(kx - R - 16, ky - R - 30, 2 * R + 32, 2 * R + (klein ? 50 : 62));
  g.fillStyle = '#a9a8d6'; g.font = `700 ${klein ? 8 : 10}px "Cascadia Mono",Consolas,monospace`; g.textAlign = 'left'; g.fillText('ABSTRAHLUNG  I(θ)', kx - R - 6, ky - R - 14);
  g.strokeStyle = 'rgba(169,168,214,.25)'; g.lineWidth = 1; for (const r of [.5, 1]) { g.beginPath(); g.arc(kx, ky, R * r, 0, 7); g.stroke(); }
  g.beginPath(); g.moveTo(kx - Math.cos(w0) * R * 1.08, ky - Math.sin(w0) * R * 1.08); g.lineTo(kx + Math.cos(w0) * R * 1.08, ky + Math.sin(w0) * R * 1.08); g.stroke();
  const kurve = (f, n) => { g.beginPath(); for (let i = 0; i <= n; i++) { const a = 2 * Math.PI * i / n, r = f(i % n, a) * R, ph = a + w0; i ? g.lineTo(kx + Math.cos(ph) * r, ky + Math.sin(ph) * r) : g.moveTo(kx + Math.cos(ph) * r, ky + Math.sin(ph) * r); } };
  g.setLineDash([3, 3]); g.strokeStyle = 'rgba(246,241,231,.7)'; g.lineWidth = 1.2; kurve((i, a) => Math.sin(a) ** 2, 144); g.stroke(); g.setLineDash([]);
  if (WM.kenn && bereit) { g.fillStyle = 'rgba(255,244,184,.16)'; g.strokeStyle = '#fff4b8'; g.lineWidth = 2; kurve(i => Math.max(0, WM.kenn.rel[Math.round(i / 2) % 72] || 0), 144); g.fill(); g.stroke(); }
  // Dipol-Symbol in der Mitte
  g.strokeStyle = '#e8eefc'; g.lineWidth = 2; g.beginPath(); g.moveTo(kx - Math.cos(w0) * 7, ky - Math.sin(w0) * 7); g.lineTo(kx + Math.cos(w0) * 7, ky + Math.sin(w0) * 7); g.stroke();
  g.font = `${klein ? 9 : 11}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = '#fff4b8';
  g.fillText(bereit && WM.kenn ? (klein ? `— Δ ${de(WM.kenn.fehler * 100, 1)} %` : `— gerechnet  Δ ${de(WM.kenn.fehler * 100, 1)} %`) : (klein ? '— …' : '— schwingt ein …'), kx - R - 6, ky + R + 18);
  g.fillStyle = 'rgba(246,241,231,.75)'; g.fillText('‑‑ sin²θ', kx - R - 6, ky + R + (klein ? 30 : 32));
  if (!welle || klein || tw < 760 || th < 430) return; // Fernfeld-Schnitt nur, wenn Platz ist
  // Karte 2: Momentaufnahme laengs der Schnittlinie: E (Komponente quer zur Laufrichtung) und c·B
  const n = 140, r0 = 1.5 * lam, r1 = rz * 1.2, Es = [], Bs = [];
  for (let s = 0; s < n; s++) {
    const r = r0 + (r1 - r0) * s / (n - 1), i = Math.round(TE.i + ux * r), j = Math.round(TE.j + uy * r), q = j * nx + i;
    if (i < 1 || j < 1 || i >= nx - 1 || j >= ny - 1) { Es.push(0); Bs.push(0); continue; }
    const ex = .5 * (TE.ex[q] + TE.ex[q - 1]), ey = .5 * (TE.ey[q] + TE.ey[q - nx]);
    Es.push(-ex * uy + ey * ux); Bs.push(.25 * (TE.hz[q] + TE.hz[q - 1] + TE.hz[q - nx] + TE.hz[q - nx - 1])); // E · (z × r) und Hz (= c B in normierten Einheiten)
  }
  const m = Math.max(1e-12, ...Es.map(Math.abs), ...Bs.map(Math.abs)), bw = 300, bh = 96, px = x0 + tw - bw - 34, py = y0 + th - bh - 30;
  karte(px - 14, py - 30, bw + 28, bh + 44);
  g.fillStyle = '#a9a8d6'; g.font = '700 10px "Cascadia Mono",Consolas,monospace'; g.fillText('FERNFELD QUER ZUM DIPOL · MOMENTAUFNAHME', px, py - 14);
  g.strokeStyle = 'rgba(169,168,214,.3)'; g.lineWidth = 1; g.beginPath(); g.moveTo(px, py + bh / 2); g.lineTo(px + bw, py + bh / 2); g.stroke();
  const linie = (v, farbe, lw) => { g.beginPath(); v.forEach((y, s) => { const X = px + bw * s / (n - 1), Y = py + bh / 2 - y / m * bh * .46; s ? g.lineTo(X, Y) : g.moveTo(X, Y); }); g.strokeStyle = farbe; g.lineWidth = lw; g.stroke(); };
  linie(Bs, '#4da3ff', 3); linie(Es, '#fff4b8', 1.6);
  g.font = '11px "Cascadia Mono",Consolas,monospace'; g.fillStyle = '#fff4b8'; g.fillText('E', px + bw + 4 - 14, py + 10); g.fillStyle = '#4da3ff'; g.fillText('c·B', px + bw - 40, py + 10);
  g.fillStyle = 'rgba(246,241,231,.7)'; g.fillText(`r = ${de(r0 * WM.zelle)} … ${de(r1 * WM.zelle)} mm · gleichphasig, E = c·B`, px, py + bh + 8);
}
const S_COURANT = .5; // Courant-Zahl des Kerns (kern/src/wellen.rs: S), Schritte je Zelle Lichtweg = 1/S
function karte(x, y, w, h) { g.fillStyle = 'rgba(9,10,32,.82)'; g.beginPath(); g.roundRect(x, y, w, h, 14); g.fill(); g.strokeStyle = '#2a2d66'; g.lineWidth = 1.5; g.stroke(); }

// ---------- Einzelne Photonen am Schirm (Born-Regel, Modell) ----------
// Jeder Treffer wird im Kern nach dem gerechneten <|E|^2> am Schirm gezogen. **Darstellungstrick**: Der Schirm ist im Gitter eine
// Linie; die Querlage der Punkte auf der gezeichneten Schirmflaeche ist gleichverteilt zufaellig.
const PH_MAX = 150000;
function phNeu(rate = 60) { return { rate, n: 0, rest: 0, tl: 0, bereit: 1e9, zeigeI: false, u: new Float32Array(PH_MAX), v: new Float32Array(PH_MAX), k: new Uint8Array(PH_MAX), hist: new Float64Array(160), neu: [], bild: null, schl: '', gemalt: 0 }; }
function phLeeren() { const p = WM.ph; if (!p) return; p.n = 0; p.rest = 0; p.hist.fill(0); p.neu = []; p.schl = ''; p.gemalt = 0; }
function phSchirm() { return L.el.find(x => x.typ === 'schirm'); }
function phTakt() {
  const p = WM.ph, jetzt = performance.now(), dt = p.tl ? Math.min(.25, (jetzt - p.tl) / 1000) : 0; p.tl = jetzt;
  if (WM.ruhe < p.bereit || !WM.lauf) return;
  p.rest += p.rate * dt; const n = Math.floor(p.rest); if (n > 0) { p.rest -= n; phTreffer(n); }
}
function phTreffer(n) {
  const p = WM.ph, s = phSchirm(), k = wmKern(); if (!s || !k?.wellenPhotonen) return 0;
  const t = k.wellenPhotonen(s.id, Math.min(n, 50000)), jetzt = performance.now();
  for (let a = 0; a < t.length; a += 2) {
    const z = p.n % PH_MAX; p.u[z] = t[a]; p.v[z] = Math.random() * 2 - 1; p.k[z] = t[a + 1]; p.n++;
    p.hist[Math.min(159, Math.floor(t[a] * 160))]++;
    if (t.length < 400) { p.neu.push([t[a], p.v[z], t[a + 1], jetzt]); }
  }
  if (p.neu.length > 60) p.neu.splice(0, p.neu.length - 60);
  phPanel(); return t.length / 2;
}
function phPanel() {
  const p = WM.ph, r = root.querySelector('[data-phn]'); if (r) r.textContent = de(p.n);
}
function wmSchirmPhotonen(e, t) {
  const p = WM.ph, c = Math.cos(e.w), s = Math.sin(e.w), h = e.l / 2, [ax, ay] = S(e.x - c * h, e.y - s * h), [bx, by] = S(e.x + c * h, e.y + s * h);
  const qu = L.el.find(x => x.typ === 'laser' || x.typ === 'lampe' || x.typ === 'pfeil' || x.typ === 'dipol');
  const sg = qu && ((qu.x - e.x) * -s + (qu.y - e.y) * c) > 0 ? -1 : 1, nx = -s * sg, ny = c * sg, bw = Math.max(9, 22 * L.s);
  // Schirmflaeche
  g.fillStyle = '#0c0d24'; g.beginPath(); g.moveTo(ax - nx * bw, ay - ny * bw); g.lineTo(bx - nx * bw, by - ny * bw); g.lineTo(bx + nx * bw, by + ny * bw); g.lineTo(ax + nx * bw, ay + ny * bw); g.closePath(); g.fill();
  g.strokeStyle = 'rgba(216,211,196,.35)'; g.lineWidth = 1; g.stroke();
  // Treffer: einmal in ein eigenes Bild gemalt, dort sammeln sie sich (bei neuer Groesse alles neu malen)
  const schl = [cv.width, cv.height, ax, ay, bx, by].map(v => Math.round(v)).join(',');
  if (!p.bild || p.bild.width !== cv.width || p.bild.height !== cv.height) { p.bild = document.createElement('canvas'); p.bild.width = cv.width; p.bild.height = cv.height; p.schl = ''; }
  const q = p.bild.getContext('2d');
  if (p.schl !== schl) { q.setTransform(1, 0, 0, 1, 0, 0); q.clearRect(0, 0, p.bild.width, p.bild.height); p.schl = schl; p.gemalt = Math.max(0, p.n - PH_MAX); }
  if (p.gemalt < p.n) {
    q.setTransform(dpr, 0, 0, dpr, 0, 0); q.globalCompositeOperation = 'lighter';
    const KF = WM.kfarbe || [[1, 1, 1]], rr = Math.max(.9, 1.25 * Math.min(1.4, L.s * 1.6));
    for (let a = p.gemalt; a < p.n; a++) {
      const z = a % PH_MAX, u = p.u[z], v = p.v[z], f = KF[p.k[z]] || KF[0], x = ax + (bx - ax) * u + nx * v * bw * .9, y = ay + (by - ay) * u + ny * v * bw * .9;
      q.fillStyle = `rgba(${Math.round(255 * Math.min(1, .3 + .8 * f[0]))},${Math.round(255 * Math.min(1, .3 + .8 * f[1]))},${Math.round(255 * Math.min(1, .3 + .8 * f[2]))},.3)`; q.beginPath(); q.arc(x, y, rr, 0, 7); q.fill();
    }
    p.gemalt = p.n;
  }
  g.save(); g.setTransform(1, 0, 0, 1, 0, 0); g.drawImage(p.bild, 0, 0); g.restore();
  // frische Treffer blitzen kurz auf (nicht bei reduzierter Bewegung)
  if (!ruhig) for (const [u, v, , t0] of p.neu) {
    const a = (t - t0) / 450; if (a < 0 || a > 1) continue; const x = ax + (bx - ax) * u + nx * v * bw * .9, y = ay + (by - ay) * u + ny * v * bw * .9;
    g.strokeStyle = `rgba(255,244,184,${(1 - a).toFixed(3)})`; g.lineWidth = 1.2; g.beginPath(); g.arc(x, y, 2 + 10 * a, 0, 7); g.stroke();
  }
  // Histogramm der Treffer auf der lichtabgewandten Seite (80 Gruppen zu je 2 Stuetzstellen) und Vorhersage |E|^2
  const G = 80, hg = new Float64Array(G); for (let b = 0; b < 160; b++) hg[b >> 1] += p.hist[b];
  let pr = null; const SK = WM.schirmeK || [WM.schirme];
  if (p.zeigeI && p.n > 0) {
    pr = new Float64Array(G); let sum = 0; const nm0 = WM.farben?.[0] || 1;
    SK.forEach((L2, c) => { const x = L2?.find(y => y.id === e.id); if (!x) return; const fw = (WM.farben?.[c] || nm0) / nm0; for (let b = 0; b < 160; b++) { pr[b >> 1] += x.werte[b] * fw; sum += x.werte[b] * fw; } });
    if (sum > 0) for (let b = 0; b < G; b++) pr[b] *= p.n / sum; else pr = null;
  }
  // Balkenlaenge an den Platz bis zum Canvas-Rand anpassen (am Handy sonst abgeschnitten: die hellen Streifen saehen gekappt aus)
  const platz = (x, y) => { let t = 74; const W = cv.clientWidth, H = cv.clientHeight; if (nx > 1e-6) t = Math.min(t, (W - x) / nx); if (nx < -1e-6) t = Math.min(t, -x / nx); if (ny > 1e-6) t = Math.min(t, (H - y) / ny); if (ny < -1e-6) t = Math.min(t, -y / ny); return t; };
  const lang = Math.max(18, Math.min(platz(ax + nx * (bw + 8), ay + ny * (bw + 8)), platz(bx + nx * (bw + 8), by + ny * (bw + 8))) - 4);
  const mx = Math.max(1, ...hg, ...(pr || [])), off = bw + 8, lw = Math.hypot(bx - ax, by - ay) / G;
  g.globalCompositeOperation = 'source-over'; g.lineCap = 'butt';
  g.strokeStyle = 'rgba(246,241,231,.55)'; g.lineWidth = Math.max(1, lw - 1);
  g.beginPath(); for (let b = 0; b < G; b++) { if (!hg[b]) continue; const f = (b + .5) / G, x = ax + (bx - ax) * f + nx * off, y = ay + (by - ay) * f + ny * off, L2 = lang * hg[b] / mx; g.moveTo(x, y); g.lineTo(x + nx * L2, y + ny * L2); } g.stroke();
  if (pr) { g.beginPath(); for (let b = 0; b < G; b++) { const f = (b + .5) / G, L2 = lang * pr[b] / mx, x = ax + (bx - ax) * f + nx * (off + L2), y = ay + (by - ay) * f + ny * (off + L2); b ? g.lineTo(x, y) : g.moveTo(x, y); } g.strokeStyle = '#fff4b8'; g.lineWidth = 1.7; g.lineJoin = 'round'; g.stroke(); }
}
// Grosser Zaehler oben links auf dem Tisch
function phZaehler(x0, y0, tw, th, W2) {
  const p = WM.ph, nm = WM.farben?.[0] || WM.info?.nm || 632.8, ev = 1239.841984 / nm, klein = W2 < 760, gr = klein ? 40 : 76;
  const xa = x0 + (klein ? 16 : 30), ya = y0 + (klein ? 22 : 34);
  g.textAlign = 'left'; g.fillStyle = '#a9a8d6'; g.font = `700 ${klein ? 9 : 11}px "Cascadia Mono",Consolas,monospace`;
  g.fillText(WM.ph && WM.ruhe < p.bereit ? `WELLE SCHWINGT EIN · ${de(Math.min(99, 100 * WM.ruhe / p.bereit))} %` : (p.n === 1 ? 'PHOTON AM SCHIRM' : 'PHOTONEN AM SCHIRM'), xa, ya);
  g.fillStyle = '#f6f1e7'; g.font = `800 ${gr}px Bahnschrift,"Segoe UI Variable Display","Arial Rounded MT Bold",sans-serif`;
  if ('letterSpacing' in g) g.letterSpacing = '-2px';
  g.fillText(de(p.n), xa - 3, ya + gr * .92); if ('letterSpacing' in g) g.letterSpacing = '0px';
  g.font = `${klein ? 10 : 12}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = '#fff4b8';
  g.fillText(klein ? `E = h·c/λ = ${de(ev, 2)} eV` : `je Photon E = h·c/λ = ${de(ev, 2)} eV`, xa, ya + gr * .92 + (klein ? 15 : 22));
  g.fillStyle = 'rgba(246,241,231,.6)'; g.fillText(`${de(p.rate)} pro Sekunde${wmKern()?.wellenWeg?.() ? ' · Welcher-Weg-Detektor an' : ''}`, xa, ya + gr * .92 + (klein ? 28 : 40));
}
// Panel-Zusatz fuer die Dipol- und die Photonen-Vorlage
function wmExtraHtml() {
  const art = WELLEN_VORLAGEN[L.wvorlage]?.art;
  if (art === 'dipol') {
    const e = L.el.find(x => x.typ === 'dipol'), nm = e?.nm || 632.8, f = 299792458 / (nm * 1e-9);
    return `<div class="lb-gruppe">Anzeige</div><div class="lb-chips" role="group" aria-label="Feld wählen">${[['E', 'E-Feld (Feldlinien)'], ['B', 'B-Feld (⊙ ⊗)'], ['EB', 'beide']].map(([k, t]) => `<button data-feld="${k}" class="${WM.feld === k ? 'an' : ''}" aria-pressed="${WM.feld === k}">${t}</button>`).join('')}</div>`
      + `<p class="lb-tipp">B-Feld: <b style="color:#ff5a5f">⊙ koralle</b> zeigt aus dem Tisch heraus, <b style="color:#4da3ff">⊗ blau</b> in den Tisch hinein. Gelbe Linien: E-Feldlinien in der Tischebene. Taste „◐ Helligkeit“ zeigt die zeitlich gemittelte Strahlung.</p>`
      + `<div class="lb-mess"><span>Abweichung von sin²θ</span><b data-dipolfehler>–</b><span>Frequenz f = c/λ</span><b>${de(f / 1e12)} THz</b><span>Schwingungsdauer T</span><b>${de(1e15 / f, 2)} fs</b></div>`
      + `<p class="lb-tipp lb-wm-modell"><b>Modell:</b> Das Gitter ist zweidimensional. Jeder Punkt steht für eine ganze Reihe gleich schwingender Dipole senkrecht zum Tisch. In der Tischebene hat ihre Strahlung genau die Winkelverteilung des einzelnen Hertzschen Dipols (sin²θ), die Intensität fällt aber wie bei einer Zylinderwelle mit 1/r statt mit 1/r². Gerechnet wird die zweite Polarisation: E in der Tischebene, B senkrecht dazu. Die Maxwell-Gleichungen im Vakuum kennen keinen Maßstab: Ein 1-m-Radiodipol strahlt genauso.</p>`;
  }
  if (art === 'photonen' && WM.ph) {
    const s = L.el.find(x => x.typ === 'spalt'), nm = L.el.find(x => x.typ === 'laser')?.nm || 632.8, ev = 1239.841984 / nm, v = Math.round(25 * Math.log10(Math.max(1, WM.ph.rate)));
    return `<div class="lb-mess lb-ph"><span>Photonen am Schirm</span><b data-phn>${de(WM.ph.n)}</b><span>Energie je Photon E = h·c/λ</span><b>${de(ev, 3)} eV</b><span></span><b>${de(ev * 1.602176634, 3)}·10⁻¹⁹ J</b></div>`
      + `<label class="lb-regler"><span>Photonen pro Sekunde<b data-phrate>${de(WM.ph.rate)}</b></span><input type="range" min="0" max="100" step="1" value="${v}" data-phr></label>`
      + `<div class="lb-knoepfe"><button class="klein" data-ph1000>+ 1 000 sofort</button><button class="klein" data-ph0>Neu zählen</button></div>`
      + `<label class="lb-check"><input type="checkbox" data-phweg ${s?.weg ? 'checked' : ''}> Welcher Weg? Detektor an den Spalten</label>`
      + `<label class="lb-check"><input type="checkbox" data-phi ${WM.ph.zeigeI ? 'checked' : ''}> Vorhersage |E|² dazu zeichnen</label>`
      + `<p class="lb-tipp lb-wm-modell"><b>Modell:</b> Die Welle rechnet der Kern mit den Maxwell-Gleichungen. Der Ort jedes Treffers wird zufällig gezogen, mit einer Wahrscheinlichkeit proportional zu |E|² am Schirm (Born-Regel). Welcher Weg: ein idealer Detektor, der nur markiert und sonst nichts stört; gerechnet als Summe der beiden Einzelspalt-Intensitäten, je auf einem eigenen Gitter mit nur einem offenen Spalt. <b>Darstellungstrick:</b> Die Querlage der Punkte auf dem Schirm ist zufällig (das Gitter rechnet den Schirm als Linie). Ein echter 1-mW-Laser schickt bei ${de(nm, 1)} nm rund ${de(1e-3 / (ev * 1.602176634e-19) / 1e15, 1)}·10¹⁵ Photonen pro Sekunde.</p>`;
  }
  return '';
}
function wmExtraBinden(p) {
  p.querySelectorAll('[data-feld]').forEach(b => b.onclick = () => { WM.feld = b.dataset.feld; panel(); });
  const r = p.querySelector('[data-phr]'); if (r) r.oninput = () => { WM.ph.rate = Math.round(Math.pow(10, +r.value / 25)); p.querySelector('[data-phrate]').textContent = de(WM.ph.rate); };
  const a = p.querySelector('[data-ph1000]'); if (a) a.onclick = () => { if (WM.ruhe >= WM.ph.bereit) phTreffer(1000); };
  const z = p.querySelector('[data-ph0]'); if (z) z.onclick = () => { phLeeren(); phPanel(); };
  const w = p.querySelector('[data-phweg]'); if (w) w.onchange = () => { const s = L.el.find(x => x.typ === 'spalt'); if (s) { merke(); s.weg = w.checked; neuRechnen(); } };
  const i = p.querySelector('[data-phi]'); if (i) i.onchange = () => { WM.ph.zeigeI = i.checked; };
}
// nur zum Testen
export const pruefung = { L, bild: t => { if (L.show) { const tt = (t - L.show.t0) / 1000; SHOWS[L.show.nr].anim(L.el, tt); L.rechnen = true; } if (L.rechnen) rechne(); bild(t); }, showStart: () => showStart(), showNaechste: () => showNaechste(), showStop: () => showStop(), neu: () => neuRechnen(), rechne: () => rechne(), waehle: id => waehle(id), raetsel: i => ladeRaetsel(i) };
// Wellenmodus fuer Tests: an/aus, Vorlage, Schritte, Bild, Kennzahlen
pruefung.wellen = {
  an: b => setzeAnsicht(b), vorlage: i => ladeWellenVorlage(i), takt: () => wmTakt(), schritt: n => { if (L.rechnen) wmAufbau(); wmKern().wellenSchritt(n); }, bild: t => wmBild(t ?? performance.now()), knopf: w => wmKnopf(w),
  info: () => { const k = wmKern(), F = k.wellenFelder(); let me = 0, mi = 0; for (let i = 0; i < F.ez.length; i++) { me = Math.max(me, Math.abs(F.ez[i])); mi = Math.max(mi, F.iq[i]); }
    return { ...k.wellenInfo(), nx: F.nx, ny: F.ny, rand: F.rand, maxEz: me, maxIq: mi, verworfen: WM.verworfen, an: WM.an, schirme: k.wellenSchirme().map(s => ({ id: s.id, werte: Array.from(s.werte) })) }; },
  canvas: () => cv, WM,
  // Dipol und Photonen
  feld: f => { WM.feld = f; panel(); }, photonen: n => phTreffer(n), ph: () => WM.ph && { n: WM.ph.n, rate: WM.ph.rate, bereit: WM.ph.bereit, ruhe: WM.ruhe, hist: Array.from(WM.ph.hist) },
  phSetze: o => Object.assign(WM.ph, o), kenn: () => WM.kenn, te: () => !!wmKern()?.wellenTE?.(),
};
