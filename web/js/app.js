// Atomwerk: Oberflaeche. Die Physik rechnet der Rust-Kern (kern.js); hier wird nur gezeigt und bedient.
import { ladeKern } from './kern.js';
import { F, SYMBOLE, hoch, kernName, hintergrund, schein, kernBild, kernRadius, stilVon, zeichneTeilchen, vorschau, kugel, photon } from './zeichnen.js';
import { oeffneTafel, schliesseTafel } from './tafeln.js';
import { erklaere, erklaereThema } from './erklaerung.js';
import { explosion, meilenstein } from './knall.js';
import { jagdEreignisse } from './jagd.js';
import { rgb, photonFarbe, Spektrometer, nmAusEv, evAusNm, farbe, bereich, nmText, linienName } from './licht.js';
const spektro = new Spektrometer();
const MEILEN = {
  '²H': ['Erstes Deuterium!', 'Zwei Protonen sind verschmolzen, und eines wurde dabei zum Neutron (schwache Wechselwirkung). Das ist der langsamste Schritt der pp-Kette.', 'In der Sonne wartet ein Proton im Schnitt rund 10 Milliarden Jahre auf diesen Schritt. Deshalb brennt sie so lange.', '#ffd23f'],
  He: ['Dein Stern brennt!', 'Aus vier Protonen ist ein Heliumkern geworden. Dabei wurden 26,7 MeV frei, das sind 0,7 % der Masse.', 'Die Sonne macht so in jeder Sekunde rund 600 Millionen Tonnen Wasserstoff zu Helium und verliert dabei gut 4 Millionen Tonnen Masse als Licht.', '#ffb347'],
  C: ['Kohlenstoff!', 'Drei Heliumkerne sind zu Kohlenstoff verschmolzen (Drei-Alpha-Prozess). Das klappt erst ab rund 100 Millionen Kelvin.', 'Fast aller Kohlenstoff in deinem Körper ist so in alten Sternen entstanden. Möglich macht das ein passender angeregter Zustand des ¹²C bei 7,65 MeV (Hoyle-Zustand).', '#ff7a59'],
  O: ['Sauerstoff!', 'Ein weiterer Heliumkern hat sich an den Kohlenstoff angelagert.', 'Sauerstoff ist nach Wasserstoff und Helium das häufigste Element im Universum. Auch er stammt aus Sternen.', '#7fd6ff'],
  Ne: ['Neon!', 'Dein Stern verschmilzt jetzt Kohlenstoff und Sauerstoff weiter. Echte Sterne brennen Kohlenstoff erst ab rund 600 Millionen Kelvin.', 'Das schaffen nur Sterne ab etwa acht Sonnenmassen. Unsere Sonne endet vorher als Weißer Zwerg aus Kohlenstoff und Sauerstoff.', '#ff8fd0'],
  Si: ['Silizium!', 'Jetzt baut dein Stern schon die Elemente, aus denen Gestein besteht.', 'Silizium entsteht vor allem beim Sauerstoffbrennen in sehr schweren Sternen, nur Monate bis Jahre vor ihrem Ende.', '#c9a2ff'],
  Fe: ['Endstation Eisen', 'Um Eisen und Nickel ist die Bindungsenergie pro Nukleon am größten. Fusion darüber hinaus liefert keine Energie mehr, sie kostet welche.', 'Hat ein schwerer Stern einen Eisenkern, bricht der in weniger als einer Sekunde zusammen: eine Supernova. Die schwereren Elemente entstehen etwa zur Hälfte langsam in alten Riesensternen (s-Prozess), zur anderen Hälfte schnell bei Neutronenstern-Kollisionen und wohl auch bei manchen solchen Explosionen (r-Prozess).', '#ff5a5f'],
};
const ELEMENT = n => n.replace(/[⁰¹²³⁴⁵⁶⁷⁸⁹*]/g, ''), FE_GRUPPE = ['Fe', 'Co', 'Ni', 'Cu', 'Zn'];
function meilenKey(name) { const el = ELEMENT(name); return name === '²H' ? '²H' : FE_GRUPPE.includes(el) ? 'Fe' : el === 'H' ? null : el; }

const $ = id => document.getElementById(id);
const cv = $('buehne'), g = cv.getContext('2d');
const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
const de = (x, n = 2) => x.toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n });

// ---------- Zustand ----------
const A = {
  k: null, kat: [], katKey: new Map(), szenen: [], szene: null, zustand: null,
  laeuft: true, tempo: 4, werkzeug: null, auswahl: null, genau: false,
  erzeugt: new Set(JSON.parse(localStorage.getItem('atomwerk.erzeugt') || '[]')),
  energieFrei: 0, spiel: null, massen: new Map(),
};
let W = 0, H = 0, dpr = 1, kam = { ox: 0, oy: 0, ms: 1 };
const ketten = new Map();
let koerper = [], spuren = new Map(), effekte = [], zug = null, bild = 0, letzteAuswahlZeit = 0;

// ---------- Texte ----------
const UML = [['fuer', 'für'], ['Fuer', 'Für'], ['ueber', 'über'], ['Ueber', 'Über'], ['zerfaell', 'zerfäll'], ['Zerfaell', 'Zerfäll'], ['muessen', 'müssen'], ['laeuft', 'läuft'], ['faengt', 'fängt'], ['naechst', 'nächst'], ['kruemm', 'krümm'], ['staerk', 'stärk'], ['schwaech', 'schwäch'], ['moeglich', 'möglich'], ['Naeherung', 'Näherung'], ['anael', 'anäl'], ['hoeher', 'höher'], ['spaeter', 'später'], ['zurueck', 'zurück'], ['Huelle', 'Hülle'], ['huelle', 'hülle'], ['aenge', 'änge'], ['loest', 'löst'], ['haelt', 'hält'], ['wuerfel', 'würfel'], ['Abstossung', 'Abstoßung'], ['eisses', 'eißes'], ['heiss', 'heiß'], ['Heiss', 'Heiß'], ['reisst', 'reißt'], ['gross', 'groß'], ['stoss', 'stoß'], ['Ueberschuss', 'Überschuss'], ['gefuehrt', 'geführt'], ['erklaer', 'erklär'], ['ausgeloest', 'ausgelöst'], ['waehrend', 'während'], ['koennen', 'können'], ['Koerper', 'Körper'], ['traeg', 'träg'], ['aehnlich', 'ähnlich'], ['hoech', 'höch'], ['Stoesse', 'Stöße'], ['schliesslich', 'schließlich'], ['bloss', 'bloß'], ['faellt', 'fällt'], ['zaehl', 'zähl'], ['Zaehl', 'Zähl'], ['waere', 'wäre'], ['ungefaehr', 'ungefähr'], ['Saeule', 'Säule'], ['verlaesst', 'verlässt'], ['laesst', 'lässt'], ['Kraefte', 'Kräfte'], ['veraender', 'veränder'], ['enthaelt', 'enthält'], ['erhaelt', 'erhält'], ['Wuerfel', 'Würfel'], ['Rueck', 'Rück'], ['rueck', 'rück'], ['Fluess', 'Flüss'], ['fluess', 'flüss'], ['Massenueber', 'Massenüber'], ['Waerme', 'Wärme'], ['duenn', 'dünn'], ['aeusser', 'äußer']];
export const uml = s => { for (const [a, b] of UML) s = s.split(a).join(b); return s; };
const esc = s => s.replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
const HOCHZ = '⁰¹²³⁴⁵⁶⁷⁸⁹';
const ausHoch = s => +s.split('').map(c => HOCHZ.indexOf(c)).join('');
export const nukHtml = (a, z, sym) => `<span class="nuk"><i>${a}</i><i>${z}</i><b>${sym}</b></span>`;
export function glHtml(gl) {
  let s = esc(gl);
  s = s.replace(/([⁰¹²³⁴⁵⁶⁷⁸⁹]+)([A-Z][a-z]?)(\*?)/g, (_, a, sy, st) => { const z = SYMBOLE.indexOf(sy); return nukHtml(ausHoch(a), z < 0 ? '' : z, sy + st); });
  s = s.replace(/(^|[\s(])n(?=[\s)]|$)/g, '$1' + nukHtml(1, 0, 'n')).replace(/(^|[\s(])p(?=[\s)]|$)/g, '$1' + nukHtml(1, 1, 'p'));
  s = s.replace(/\+ (\d+,\d+ MeV)$/, '+ <span class="mev">$1</span>').replace(/\((-\d+,\d+ MeV)\)$/, '<span class="mev minus">$1</span>');
  return s;
}
export function zeitText(s) {
  if (!isFinite(s) || s > 1e300) return 'stabil';
  if (s <= 0) return 'unbekannt';
  const E = [[3.156e7 * 1e9, 'Mrd. Jahre'], [3.156e7 * 1e6, 'Mio. Jahre'], [3.156e7, 'Jahre'], [86400, 'Tage'], [3600, 'Stunden'], [60, 'Minuten'], [1, 's'], [1e-3, 'ms'], [1e-6, 'µs'], [1e-9, 'ns'], [1e-12, 'ps'], [1e-15, 'fs']];
  for (const [f, n] of E) if (s >= f) return de(s / f, s / f < 10 ? 2 : s / f < 100 ? 1 : 0) + ' ' + n;
  return s.toExponential(1).replace('.', ',').replace('e', ' · 10^') + ' s';
}
export const massenText = m => m === 0 ? '0' : m >= 1000 ? de(m / 1000, 2) + ' GeV' : m >= 0.01 ? de(m, 3) + ' MeV' : de(m * 1e6, 1) + ' eV';
const herk = h => h ? `<span class="herk ${h.art === 'Gemessen' ? 'g' : h.art === 'Gesetz' ? 's' : 'm'}" title="${h.art}${h.name ? ': ' + esc(h.name) : ''}"></span>` : '';
let hinweisUhr = 0;
export function hinweis(text, ms = 2600) { const h = $('hinweis'); h.textContent = text; h.hidden = false; clearTimeout(hinweisUhr); hinweisUhr = setTimeout(() => h.hidden = true, ms); }

// ---------- Kamera ----------
function einsaetze() { const schmal = W < 760; return schmal ? { l: 8, r: 8, o: 110, u: 250 } : { l: 110, r: W < 1000 ? 250 : 296, o: 70, u: 168 }; }
function einpassen() {
  const z = A.zustand || { breite: 400, hoehe: 400 }, e = einsaetze(), bw = Math.max(80, W - e.l - e.r), bh = Math.max(80, H - e.o - e.u);
  kam.ms = Math.min(bw / z.breite, bh / z.hoehe) * .94;
  kam.ox = e.l + (bw - z.breite * kam.ms) / 2; kam.oy = e.o + (bh - z.hoehe * kam.ms) / 2;
}
const zuSchirm = (x, y) => [kam.ox + x * kam.ms, kam.oy + y * kam.ms];
const zuWelt = (sx, sy) => [(sx - kam.ox) / kam.ms, (sy - kam.oy) / kam.ms];
function mass() { dpr = Math.min(devicePixelRatio || 1, 2); W = innerWidth; H = innerHeight; cv.width = W * dpr; cv.height = H * dpr; einpassen(); }
addEventListener('resize', mass);

// ---------- Kern-Daten ----------
function artVon(b) { return b.kern ? [b.z, b.n] : A.kat[b.tid].key; }
function nameVon(b) { return b.kern ? kernName(b.z, b.n) : A.kat[b.tid].symbol; }
function masseGs(name) {
  const n = name.replace('*', ''); if (A.massen.has(n)) return A.massen.get(n);
  let m = null; const t = n.match(/^([⁰¹²³⁴⁵⁶⁷⁸⁹]+)([A-Z][a-z]?)$/);
  if (n === 'n') m = A.k.nuklid(0, 1).kernmasse; else if (n === 'p') m = A.k.nuklid(1, 0).kernmasse;
  else if (t) { const z = SYMBOLE.indexOf(t[2]); if (z >= 0) m = A.k.nuklid(z, ausHoch(t[1]) - z).kernmasse; }
  else { const k = A.kat.find(x => x.symbol === n); if (k) m = k.masse; }
  A.massen.set(n, m); return m;
}
function qGrund(e) { // Energie aus den Grundzustandsmassen: Massendefekt mal c^2
  let q = 0; for (const x of e.eingaenge) { const m = masseGs(x.name); if (m == null) return null; q += m; }
  for (const x of e.ausgaenge) { const m = masseGs(x.name); if (m == null) return null; q -= m; }
  return q;
}
function lesen() {
  const ex = A.k.exportiere(), I = ex.ints, Fl = ex.floats, n = ex.anzahl, liste = new Array(n);
  for (let i = 0; i < n; i++) {
    const a = i * 8;
    liste[i] = { id: I[a], kern: I[a + 1] === 1, z: I[a + 2], n: I[a + 3], tid: I[a + 4], ladung: I[a + 5] / 3, el: I[a + 6], virt: I[a + 7] & 1, angeregt: I[a + 7] & 2, an: (I[a + 7] >> 8) & 255,
      x: Fl[a], y: Fl[a + 1], vx: Fl[a + 2], vy: Fl[a + 3], r: Fl[a + 4], anr: Fl[a + 5], m: Fl[a + 6], e: Fl[a + 7] };
  }
  koerper = liste;
}

// ---------- Erzaehlung ----------
function satzFuer(e) {
  const aus = e.ausgaenge.map(x => x.name), art = e.art;
  if (e.prozess === 'fusion') return art.includes('schwach')
    ? 'Seltener Glücksfall: Beim Stoß wandelt sich ein Proton in ein Neutron um (<em>schwache Wechselwirkung</em>). Es entstehen Deuterium, ein Positron und ein Neutrino.'
    : `Zwei Kerne haben den <em>Coulombwall</em> überwunden und sind zu ${esc(aus[0] || '')} verschmolzen.` + (aus[0] && aus[0].endsWith('*') ? ' Der neue Kern ist noch angeregt.' : '');
  if (e.prozess === 'abregung') {
    if (art.includes('Spaltung')) return 'Der Kern ist zu stark angeregt: Er schnürt sich ein und zerreißt in zwei Bruchstücke (<em>Kernspaltung</em>).';
    if (art.includes('Gamma')) return 'Der Kern gibt seine überschüssige Energie als <em>Gammaquant</em> ab.';
    if (art.includes('Neutron')) return 'Der angeregte Kern stößt ein <em>Neutron</em> aus.';
    if (art.includes('Proton')) return 'Der angeregte Kern stößt ein <em>Proton</em> aus.';
    if (art.includes('Alpha')) return 'Der angeregte Kern stößt einen <em>Heliumkern</em> (Alphateilchen) aus.';
    return 'Der angeregte Kern gibt Energie ab.';
  }
  if (e.prozess === 'kernzerfall') {
    if ((e.austausch || '').includes('W⁻')) return '<em>Beta-minus-Zerfall</em>: Ein Neutron im Kern wird zum Proton. Ein Elektron und ein Antineutrino fliegen davon.';
    if ((e.austausch || '').includes('W⁺')) return aus.some(n => n === 'e⁺') ? '<em>Beta-plus-Zerfall</em>: Ein Proton im Kern wird zum Neutron. Ein Positron und ein Neutrino entstehen.' : '<em>Elektroneneinfang</em>: Der Kern schluckt ein Elektron seiner Hülle, ein Proton wird zum Neutron.';
    if (aus.includes('⁴He')) return '<em>Alpha-Zerfall</em>: Ein Heliumkern tunnelt aus dem Kern heraus.';
    return 'Der instabile Kern zerfällt.';
  }
  if (e.prozess === 'paarbildung') return 'Aus Licht wird Materie: Ein Photon wird im Feld des Kerns zu einem Elektron und einem Positron (<em>Paarbildung</em>).';
  if (e.prozess === 'breit_wheeler') return 'Licht stößt mit Licht: Zwei Photonen des heißen Bads werden zu einem Elektron und einem Positron (<em>Breit-Wheeler-Paarbildung</em>).';
  if (e.prozess === 'annihilation' && e.art === 'Vernichtung im Bad') return 'Ein Positron findet ein Elektron und zerstrahlt ins Wärmebad. Bildung und Vernichtung halten sich bei hoher Temperatur die Waage.';
  if (e.prozess === 'annihilation') return 'Teilchen trifft Antiteilchen: Beide <em>zerstrahlen</em>, ihre Masse wird vollständig zu Energie.';
  if (e.prozess === 'rekombination') return 'Der Kern fängt ein langsames Elektron in seine <em>Atomhülle</em> ein. So werden aus nackten Kernen Atome. Schnelle Elektronen fliegen dagegen meist einfach vorbei.';
  if (e.prozess === 'emission') { const nm = nmAusEv(Math.abs(e.q) * 1e6), ln = linienName(nm); return `Ein Elektron springt auf eine tiefere Bahn. Die Energiedifferenz fliegt als Photon davon: <em>${nmText(nm)}</em>, ${bereich(nm)}${ln ? ` (Linie ${ln})` : ''}. Jedes Atom hat seine eigenen Farben.`; }
  if (e.prozess === 'absorption') return 'Das Atom verschluckt ein Photon, weil dessen Energie <em>genau</em> zu einem Sprung in seiner Hülle passt. Ein Elektron sitzt jetzt weiter außen.';
  if (e.prozess === 'stossionisation') return `Ein schnelles Elektron schlägt ein zweites Elektron aus dem Atom (<em>Stoßionisation</em>, ${de(Math.abs(e.q) * 1e6, 2)} eV). So vermehren sich die Ladungsträger in der Röhre.`;
  if (e.prozess === 'penning') return 'Ein angeregtes Atom gibt seine gespeicherte Energie an ein anderes Atom weiter und reißt dabei dessen Elektron heraus (<em>Penning-Ionisation</em>). Das hält die Neon-Argon-Röhre mit wenig Spannung am Laufen.';
  if (e.prozess === 'stossuebertrag') return `Ein Heliumatom hat lange Energie gespeichert und gibt sie beim Stoß an ein Neonatom ab, dessen Stufe fast genau gleich hoch liegt (<em>Energieübertrag</em>, Lücke ${de(Math.abs(e.q) * 1e6, 3)} eV${e.q < 0 ? ', aus der Wärmebewegung bezahlt' : ', wird Bewegungsenergie'}). So pumpt Helium im Helium-Neon-Laser das Neon nach oben. ${e.q < 0 ? 'Von dieser Stufe (3s₂) kommt unter anderem die rote Laserlinie 632,8 nm.' : 'Von dieser Stufe (2s₂) kommt Infrarot, zum Beispiel 1152 nm, danach die roten Neonlinien.'}`;
  if (e.prozess === 'stossabregung') return 'Ein langsames Elektron holt sich die gespeicherte Energie eines angeregten Atoms ab, ohne dass Licht entsteht (<em>Stoßabregung</em>).';
  if (e.prozess === 'stossanregung') return `Ein Elektron stößt das Atom an und gibt dabei genau <em>${de(Math.abs(e.q) * 1e6, 2)} eV</em> ab. Weniger geht nicht: Atome nehmen Energie nur in festen Portionen auf (Franck-Hertz).`;
  if (e.prozess === 'photoeffekt') return 'Ein Photon schlägt ein Elektron aus der Atomhülle heraus (<em>Photoeffekt</em>).';
  if (e.prozess === 'compton') return 'Ein Photon stößt ein Elektron an und gibt ihm Energie ab (<em>Compton-Effekt</em>).';
  if (e.prozess === 'photodesintegration') return 'Ein Kern verschluckt ein Photon und ist jetzt angeregt.';
  if (e.prozess === 'teilchenzerfall') return art.includes('virtuell') ? 'Das <em>virtuelle W-Boson</em> (Austauschteilchen der schwachen Wechselwirkung, nur als Bild gezeigt) zerfällt sofort in ein Elektron bzw. Positron und ein Neutrino.' : 'Ein instabiles Teilchen zerfällt.';
  return esc(art);
}
function verarbeite(evs) {
  const proto = $('protokoll');
  if (evs.length) jagdEreignisse(evs, { szene: $('szenenname').textContent, oeffne: () => oeffneTafel('jagd', ctx), karte: () => A.karteDaten || (A.karteDaten = A.k.karte()) }); // Elemente-Jagd: nur echt entstandene Kerne
  for (const e of evs) {
    if (e.prozess === 'elastisch' || (e.prozess === 'compton' && Math.abs(e.q) < 1e-6)) continue; // Streuung von Licht an freien Elektronen (Thomson) nicht einzeln erzaehlen
    const atomar = ATOMAR.has(e.prozess), q = atomar ? 0 : qGrund(e), [sx, sy] = [e.x, e.y]; // Huellenvorgaenge: eV statt MeV, im MeV-Zaehler 0
    if (atomar) e.gleichung = e.gleichung.replace(/ \+ -?[\d.,]+ MeV$| \(-?[\d.,]+ MeV\)$/, '') + (Math.abs(e.q) > 1e-9 ? ` ${e.q > 0 ? '+' : '−'} ${de(Math.abs(e.q) * 1e6, 2)} eV` : '');
    // Zwischenkern: Verschmelzen und sofortiges Abregen gehoeren fuer die Erzaehlung zusammen
    const vor = e.eingaenge.length === 1 ? ketten.get(e.eingaenge[0].id) : null, angeregtAus = e.ausgaenge.find(x => x.name.endsWith('*'));
    const kette = vor ? { ein: vor.ein, q: vor.q + (q || 0), teile: [...vor.teile, ...e.ausgaenge.filter(x => x !== angeregtAus).map(x => x.name)] }
      : (e.prozess === 'fusion' || e.prozess === 'photodesintegration') && angeregtAus ? { ein: e.eingaenge.map(x => x.name), q: q || 0, teile: [] } : null;
    if (vor) ketten.delete(e.eingaenge[0].id);
    if (kette && angeregtAus) ketten.set(angeregtAus.id, kette);
    if (ketten.size > 200) ketten.clear();
    const fertig = kette && !angeregtAus, qZeig = fertig ? kette.q : (kette ? 0 : q || 0);
    // Meilensteine: erstes selbst erbruetetes Element. Zerfaellt ein schwererer Kern (z. B. ⁸Be) wieder in Helium, zaehlt das nicht.
    if (A.spielEreignis) A.spielEreignis(e); // Spielwiese Supernova/Radiokarbon (nova.js)
    if (A.spiel === 'stern' && e.prozess !== 'photodesintegration') for (const x of e.ausgaenge) {
      const n = meilenKey(x.name), m = MEILEN[n]; // Element zaehlt, sobald es neu gebaut wurde (auch angeregt)
      if (!m || A.meilen.has(n) || e.eingaenge.some(y => meilenKey(y.name) === n || (n === 'He' && (/⁸Be/.test(y.name) || /[CNOFSPK]|Ne|Na|Mg|Al|Si|Ar/.test(ELEMENT(y.name)))))) continue;
      A.meilen.add(n); meilenstein({ titel: m[0], text: m[1], echt: m[2], farbe: m[3] });
    }
    if (e.prozess === 'emission' && e.q) { spektro.zaehle(Math.abs(e.q), 'aus'); if (A.spiel === 'roehre') glimme(1239.84 / (Math.abs(e.q) * 1e6)); }
    if (e.art.includes('Spaltung')) A.spaltungen = (A.spaltungen || 0) + 1;
    effekte.push({ x: sx, y: sy, t: performance.now(), q: qZeig, gross: e.art.includes('Spaltung') || e.prozess === 'annihilation' });
    const li = document.createElement('li'); if (THEMA_PROZ.has(e.prozess)) { li.dataset.thema = e.prozess; li.className = 'ek-li'; li.tabIndex = 0; li.title = 'Antippen: Erklärung'; } li.textContent = e.gleichung.replace(/ ([+−]) ([\d.,]+ eV)$/, '   $1$2').replace(/ \+ (-?[\d.,]+ MeV)$/, '   +$1').replace(/ \((-[\d.,]+ MeV)\)$/, '   $1'); proto.prepend(li);
    while (proto.children.length > 40) proto.lastChild.remove();
    let satz = satzFuer(e), gl = e.gleichung, qs = q;
    if (kette && vor) { // ganze Reaktion in einer Zeile
      qs = kette.q; const rest = angeregtAus ? [angeregtAus.name] : e.ausgaenge.filter(x => !kette.teile.includes(x.name)).map(x => x.name);
      const alle = [...new Set([...rest, ...kette.teile])].length < kette.teile.length + rest.length ? [...rest, ...kette.teile] : [...kette.teile.filter(n => !e.ausgaenge.some(x => x.name === n)), ...e.ausgaenge.map(x => x.name)];
      gl = kette.ein.join(' + ') + ' → ' + alle.join(' + ') + (fertig && Math.abs(qs) >= .005 ? (qs > 0 ? ' + ' + de(qs) + ' MeV' : ' (' + de(qs) + ' MeV)') : '');
      if (fertig && [...alle].sort().join() === [...kette.ein].sort().join()) satz = 'Die beiden sind kurz verschmolzen und gleich wieder auseinandergeflogen. Es ist nichts Neues entstanden (Streuung).';
      else if (fertig && e.prozess === 'abregung' && !e.art.includes('Spaltung')) satz = 'Die Kerne sind verschmolzen, und der neue Kern hat sich sofort wieder beruhigt: ' + satz.replace('Der angeregte Kern', 'Er').replace('Der Kern', 'Er');
    }
    if (kette && !fertig && !vor) satz += ' Gleich gibt er die überschüssige Energie wieder ab.';
    else if (qs != null && qs > .01) satz += ` ${kette && vor ? 'Insgesamt wurden' : 'Dabei werden'} ${de(qs)} MeV frei (<em>Massendefekt</em>).`;
    else if (qs != null && qs < -.01) satz += ` Das kostet ${de(-qs)} MeV Bewegungsenergie.`;
    $('satz').innerHTML = satz; $('gleichung').innerHTML = glHtml(gl);
  }
  if (effekte.length > 60) effekte.splice(0, effekte.length - 60);
  // Zaehler aus dem Zustand des Kerns: Grundzustands-Ruhemasse vorher minus jetzt (Massendefekt), ohne Waermebad
  let bad = 0; if (evs.length) { const b = A.k.bilanz(); if (b.kernenergie_frei_mev != null) { A.energieFrei = b.kernenergie_frei_mev; bad = b.waermebad_mev || 0; } }
  if (evs.length && (Math.abs(A.energieFrei) > 1e-6 || evs.some(e => !ATOMAR.has(e.prozess) && e.prozess !== 'elastisch' && !(e.prozess === 'compton' && Math.abs(e.q) < 1e-6)))) {
    const f = Math.abs(A.energieFrei) < .005 ? 0 : A.energieFrei, ein = $('zaehler').querySelector('.ein');
    $('zaehler').hidden = false; $('mev').textContent = de(Math.abs(f));
    if (ein) { ein.textContent = (f < 0 ? 'MeV in Masse verwandelt' : 'MeV frei geworden') + (Math.abs(bad) >= .005 ? ` · Wärmebad ${bad > 0 ? '+' : '−'}${de(Math.abs(bad))} MeV` : ''); ein.title = 'Massendefekt: Ruhemasse aller Teilchen vorher minus jetzt. Die Energie, die das Wärmebad (Temperatur) zuführt, zählt nicht dazu.'; }
  }
}
function entdecken() {
  let neu = false;
  for (const b of koerper) if (b.kern && b.z > 0) {
    const key = b.z + '_' + b.n;
    if (!A.erzeugt.has(key)) {
      const elementNeu = ![...A.erzeugt].some(k => k.startsWith(b.z + '_'));
      A.erzeugt.add(key); neu = true;
    }
  }
  if (neu) localStorage.setItem('atomwerk.erzeugt', JSON.stringify([...A.erzeugt]));
}

// ---------- Zeichnen ----------
function zeichne(jetzt) {
  const t = jetzt / 1000; g.setTransform(dpr, 0, 0, dpr, 0, 0);
  hintergrund(g, W, H, ruhig ? 0 : t, kam.ox);
  const z = A.zustand;
  if (z) { // Kammer
    const [x0, y0] = zuSchirm(0, 0), bw = z.breite * kam.ms, bh = z.hoehe * kam.ms;
    g.globalAlpha = .28; g.fillStyle = '#0a0b28'; g.beginPath(); g.roundRect(x0, y0, bw, bh, 26); g.fill(); g.globalAlpha = 1;
    if (z.reflektor && !z.wand && !z.thermisch) { g.strokeStyle = F.neutron[0]; g.globalAlpha = .7; g.lineWidth = 7; g.setLineDash([14, 8]); g.beginPath(); g.roundRect(x0, y0, bw, bh, 26); g.stroke(); g.setLineDash([]); g.globalAlpha = 1; }
    if (z.thermisch || z.wand) { g.strokeStyle = !z.thermisch ? F.bedien : z.temperatur_kev < 1e-4 ? '#8fdcff' : F.wall; g.globalAlpha = .35 + .1 * Math.sin(t * 2); g.lineWidth = 5; g.beginPath(); g.roundRect(x0, y0, bw, bh, 26); g.stroke(); g.globalAlpha = 1; }
    if (A.spiel === 'roehre') { // Glasrohr: leuchtet in der Mischfarbe des ausgesandten Lichts, Elektroden links (−) und rechts (+)
      GLUT.r *= .998; GLUT.g *= .998; GLUT.b *= .998; GLUT.w *= .998;
      if (GLUT.w > .01) { const k = Math.min(.6, GLUT.w * .2), c = `rgba(${Math.round(GLUT.r / GLUT.w)},${Math.round(GLUT.g / GLUT.w)},${Math.round(GLUT.b / GLUT.w)},`;
        const gr = g.createLinearGradient(0, y0, 0, y0 + bh); gr.addColorStop(0, c + k * .55 + ')'); gr.addColorStop(.5, c + k + ')'); gr.addColorStop(1, c + k * .55 + ')');
        g.globalCompositeOperation = 'lighter'; g.fillStyle = gr; g.shadowColor = c + Math.min(1, k * 1.4) + ')'; g.shadowBlur = 50; g.beginPath(); g.roundRect(x0, y0, bw, bh, 26); g.fill(); g.shadowBlur = 0; g.globalCompositeOperation = 'source-over'; } // Glas leuchtet, Schein folgt der Roehrenform
      g.strokeStyle = 'rgba(220,235,255,.5)'; g.lineWidth = 2; g.beginPath(); g.roundRect(x0 - 6, y0 - 6, bw + 12, bh + 12, 32); g.stroke();
      g.strokeStyle = 'rgba(255,255,255,.35)'; g.lineWidth = 3; g.beginPath(); g.moveTo(x0 + 30, y0 + 6); g.lineTo(x0 + bw - 30, y0 + 6); g.stroke();
      for (const [xe, zeichen] of [[x0 - 2, '−'], [x0 + bw + 2, '+']]) { g.fillStyle = '#8b90c8'; g.fillRect(xe - 4, y0 + bh * .2, 8, bh * .6); g.fillStyle = F.creme; g.font = '700 18px Bahnschrift,sans-serif'; g.textAlign = 'center'; g.fillText(zeichen, xe, y0 + bh * .2 - 8); }
      if (bild % 15 === 0 && A.roehreZeig) { A.zustand = A.k.zustand(); A.roehreZeig(); }
    }
    g.fillStyle = F.leise; g.font = '11px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'left';
    const stab = [1, 2, 5, 10, 20, 50, 100, 200].find(s => s * kam.ms > 46) || 500;
    g.fillRect(x0 + 16, y0 + bh - 16, stab * kam.ms, 2); g.fillText(stab + ' fm', x0 + 16, y0 + bh - 22);
  }
  // Spuren
  const gesehen = new Set();
  for (const b of koerper) {
    gesehen.add(b.id);
    const schnell = b.vx * b.vx + b.vy * b.vy > .0004;
    if (!schnell || (b.kern && b.z + b.n > 4)) continue;
    let s = spuren.get(b.id); if (!s) spuren.set(b.id, s = []);
    if (A.laeuft) { s.push(b.x, b.y); if (s.length > 28) s.splice(0, 2); }
  }
  for (const id of spuren.keys()) if (!gesehen.has(id)) spuren.delete(id);
  // Koerper
  const viele = koerper.length > 70;
  for (const b of koerper) {
    const [x, y] = zuSchirm(b.x, b.y);
    if (x < -80 || y < -80 || x > W + 80 || y > H + 80) continue;
    const s = spuren.get(b.id);
    if (b.kern) {
      const Aa = b.z + b.n, R = Math.max(b.r * kam.ms * 1.1, kernRadius(Aa, b.r, kam.ms) * Math.min(1, W / 900, Math.max(.35, kam.ms / 1.6))) * (b.el > 0 && (LICHT_SZ.has(A.szene?.id) || A.spiel === 'roehre') ? 0 : 1) || Math.min(7 + Math.cbrt(Aa), 12); b.R = R; // in Lichtversuchen: Kern im Atom winzig, die Huelle zaehlt
      if (s && !ruhig) for (let i = 0; i < s.length; i += 2) { const [px, py] = zuSchirm(s[i], s[i + 1]); g.globalAlpha = .22 * i / s.length; g.fillStyle = b.z ? F.proton[0] : F.neutron[0]; g.beginPath(); g.arc(px, py, R * (.3 + .6 * i / s.length), 0, 7); g.fill(); }
      g.globalAlpha = 1;
      if (b.angeregt) schein(g, x, y, R * 2.1, '#ffd23f', .1 + .05 * Math.sin(t * 9 + b.id));
      const im = kernBild(b.z, b.n, R), w = ruhig ? 1 : 1 + (b.angeregt ? .06 : .025) * Math.sin(t * (b.angeregt ? 14 : 3.2) + b.id * 1.7), h2 = im.halb;
      g.drawImage(im, x - h2 * w, y - h2 / w, h2 * 2 * w, h2 * 2 / w);
      if (b.el > 0) { // Atomhuelle: schematische Schalen mit Elektronen (nicht massstaeblich)
        const schalen = b.el <= 2 ? [b.el] : b.el <= 10 ? [2, b.el - 2] : [2, 8, Math.min(b.el - 10, 8)];
        const auf = b.an > 0 ? 1 + .3 * Math.min(b.an, 6) : 1; // angeregtes Atom: aeusseres Elektron weiter draussen (Bohr: r ~ n²)
        if (b.an > 0) schein(g, x, y, (R * 1.25 + 9 + (schalen.length - 1) * 8) * auf * 1.6, '#fff4b8', .1 + .05 * Math.sin(t * 7 + b.id));
        schalen.forEach((anz, si) => { const rr = (R * 1.25 + 9 + si * 8) * (si === schalen.length - 1 ? auf : 1); g.strokeStyle = F.elektron[0]; g.globalAlpha = .28; g.lineWidth = 1.2; g.beginPath(); g.arc(x, y, rr, 0, 7); g.stroke(); g.globalAlpha = 1; g.fillStyle = F.elektron[0];
          for (let j = 0; j < anz; j++) { const w2 = (ruhig ? 0 : t * (1.5 - si * .35) * (si % 2 ? -1 : 1)) + b.id + j * 2 * Math.PI / anz; g.beginPath(); g.arc(x + Math.cos(w2) * rr, y + Math.sin(w2) * rr, 2.6, 0, 7); g.fill(); } });
      }
      if (Aa > 1 && !viele) { g.fillStyle = F.creme; g.font = `600 ${Math.max(11, Math.min(15, R * .5))}px "Segoe UI",Bahnschrift,sans-serif`; g.textAlign = 'center'; g.fillText(kernName(b.z, b.n) + (b.angeregt ? '*' : '') + (b.an > 0 ? (b.el === 1 ? ` n=${b.an}` : ' angeregt') : ''), x, y + R + 15 + (b.el > 0 ? (b.el <= 2 ? 10 : b.el <= 10 ? 18 : 26) * (b.an > 0 ? 1 + .3 * Math.min(b.an, 6) : 1) : 0)); }
    } else {
      const kt = A.kat[b.tid], st = kt.stil || (kt.stil = stilVon(kt)), R = st.r * Math.max(1, Math.min(1.8, kam.ms / 3)); b.R = R;
      if (s && st.spur && !ruhig) for (let i = 0; i < s.length; i += 2) { const [px, py] = zuSchirm(s[i], s[i + 1]); g.globalAlpha = .3 * i / s.length; g.fillStyle = st.spur; g.beginPath(); g.arc(px, py, R * (.25 + .6 * i / s.length), 0, 7); g.fill(); }
      g.globalAlpha = 1;
      const pf = st.form === 'photon' ? photonFarbe(b.e) : null;
      if (pf) photon(g, x, y, b.vx || 1, b.vy || 0, R, 1, pf, Math.max(5, Math.min(11, 7 + 1.6 * Math.log10(b.e * 1e6)))); else zeichneTeilchen(g, st, x, y, R, b.vx, b.vy, t, b.virt);
    }
    if (A.auswahl === b.id) { g.strokeStyle = F.bedien; g.lineWidth = 3; g.setLineDash([7, 6]); g.lineDashOffset = -t * 20; g.beginPath(); g.arc(x, y, (b.R || 10) + 8, 0, 7); g.stroke(); g.setLineDash([]); }
  }
  // Effekte
  for (let i = effekte.length - 1; i >= 0; i--) {
    const e = effekte[i], d = Math.max(0, (jetzt - e.t) / 1000); if (d > 1.6) { effekte.splice(i, 1); continue; }
    const [x, y] = zuSchirm(e.x, e.y), gr = e.gross ? 2 : 1;
    if (d < .5 && !ruhig) { g.globalCompositeOperation = 'lighter'; g.globalAlpha = (1 - d / .5) * .3; g.fillStyle = F.energie; g.beginPath(); g.arc(x, y, (10 + d * 90) * gr, 0, 7); g.fill(); g.globalCompositeOperation = 'source-over'; }
    if (Math.abs(e.q) > .05) { g.globalAlpha = Math.min(1, (1.6 - d) * 1.4); g.fillStyle = e.q > 0 ? F.energie : F.wall; g.font = '700 17px Bahnschrift,sans-serif'; g.textAlign = 'center'; g.fillText((e.q > 0 ? '+' : '−') + de(Math.abs(e.q)) + ' MeV', x, y - 26 - d * 30); }
    g.globalAlpha = 1;
  }
  // Schusspfeil
  if (zug && zug.art && zug.weit) {
    const dx = zug.x - zug.x0, dy = zug.y - zug.y0; g.strokeStyle = F.bedien; g.lineWidth = 4; g.lineCap = 'round'; g.beginPath(); g.moveTo(zug.x0, zug.y0); g.lineTo(zug.x, zug.y); g.stroke();
    const w = Math.atan2(dy, dx); g.fillStyle = F.bedien; g.beginPath(); g.moveTo(zug.x + Math.cos(w) * 12, zug.y + Math.sin(w) * 12); g.lineTo(zug.x + Math.cos(w + 2.5) * 10, zug.y + Math.sin(w + 2.5) * 10); g.lineTo(zug.x + Math.cos(w - 2.5) * 10, zug.y + Math.sin(w - 2.5) * 10); g.fill();
    g.font = '700 15px Bahnschrift,sans-serif'; g.textAlign = 'center'; g.fillText(energieText(schussEnergie(Math.hypot(dx, dy))), zug.x, zug.y - 18);
  }
}
const schussEnergie = len => Math.min(200, .01 * Math.pow(10, len / 90));
const energieText = e => e < 1 ? de(e * 1000, 0) + ' keV' : de(e, 1) + ' MeV';

// ---------- Takt ----------
let fehlerZahl = 0;
function takt(jetzt) {
  try { einBild(jetzt); fehlerZahl = 0; }
  catch (err) { // ein Fehler darf die Bildschleife nie anhalten
    console.error(err); fehlerZahl++;
    if (err instanceof WebAssembly.RuntimeError || fehlerZahl > 30) {
      A.laeuft = false; fehlerZahl = 0; $('pause').textContent = 'Weiter';
      try { A.k.leeren(); A.k.ereignisse(); zuruecksetzen(); } catch (e2) { console.error(e2); }
      hinweis('Der Rechenkern ist gestolpert. Die Kammer wurde geleert, du kannst weitermachen.', 6000);
    }
  }
  requestAnimationFrame(takt);
}
// ---------- Licht: Lampe, Detektor, Spektrometer ----------
const L = { an: false, art: 'farbe', nm: 656, modus: 'aus', takt: 0 };
const nmVonRegler = v => 90 * Math.pow(2000 / 90, v / 1000), reglerVonNm = nm => Math.log(nm / 90) / Math.log(2000 / 90) * 1000;
function lichtSchritt() {
  const z = A.zustand;
  const zahl = !L.an || !z ? 0 : L.art === 'weiss' ? 6 : ++L.takt % 3 === 0 ? 1 : 0; // Scan: jede Farbe mit 6 Photonen nacheinander
  const sc = zahl && L.art === 'weiss' ? spektro.scanNaechste() : null;
  for (let i = 0; i < zahl; i++) {
    const e = sc ? sc.e : evAusNm(L.nm) * 1e-6;
    try { A.k.schiesse('gamma', 1, z.hoehe * (.15 + .7 * Math.random()), 0, e, 0); if (sc) spektro.scanGesendet(sc.i); } catch (err) { console.error(err); break; }
  }
  // Spektrometer schaut in Strahlrichtung: nur Licht, das geradeaus hinten herauskommt (Streulicht und Leuchten des Gases gehen in alle Richtungen)
  for (const d of A.k.detektor()) if (d.e && Math.abs(d.richtung ?? 0) < .05) spektro.scanDurch(d.e);
  if (spektro.neu && !$('licht').hidden && bild % 4 === 0) { spektro.neu = false; lichtZeigen(); }
}
function lichtZeigen() {
  spektro.zeichne($('spektrum'), L.modus);
  const nm = L.nm, ev = evAusNm(nm);
  $('l-wert').innerHTML = L.art === 'weiss' ? 'Die Lampe fährt alle Farben von 90 nm bis 2 µm nacheinander durch, wie der Monochromator in einem echten Spektroskop.' : `<i style="background:${farbe(nm)}"></i><b>${nmText(nm)}</b> · ${de(ev, 2)} eV · ${bereich(nm)}${linienName(nm) ? ' · ' + linienName(nm) : ''}`;
  $('l-info').textContent = L.modus === 'aus' ? `${spektro.zahl} Photonen vom Gas ausgesandt` : 'Anteil des Lampenlichts, der geradeaus durchkommt. Einbrüche = verschluckte Farben';
}
function lichtBauen() {
  $('licht-knopf').onclick = () => { const el = $('licht'); el.hidden = !el.hidden; $('licht-knopf').classList.toggle('an', !el.hidden); if (!el.hidden) lichtZeigen(); };
  $('l-an').onchange = e => { L.an = e.target.checked; if (L.an && !A.laeuft) $('pause').click(); };
  $('l-art').onchange = e => { L.art = e.target.value; $('l-nm').disabled = L.art === 'weiss'; if (L.art === 'weiss') { L.modus = 'durch'; tabs(); } lichtZeigen(); };
  $('l-nm').value = reglerVonNm(L.nm); $('l-nm').oninput = e => { L.nm = nmVonRegler(+e.target.value); const ln = LINIEN_EINRAST.find(w => Math.abs(w - L.nm) / w < .012); if (ln) L.nm = ln; lichtZeigen(); };
  const tabs = () => document.querySelectorAll('#licht [data-m]').forEach(b => b.classList.toggle('an', b.dataset.m === L.modus));
  document.querySelectorAll('#licht [data-m]').forEach(b => b.onclick = () => { L.modus = b.dataset.m; tabs(); lichtZeigen(); });
  $('l-leer').onclick = () => { spektro.leeren(); lichtZeigen(); };
  lichtZeigen();
}
function lichtAuf(id) { // Licht-Versuche: Spektrometer oeffnen und passend einstellen
  $('licht').hidden = false; $('licht-knopf').classList.add('an'); A.tempo = 40; reglerAngleichen();
  const weiss = id === 'absorption_h'; L.modus = weiss ? 'durch' : 'aus'; L.art = weiss ? 'weiss' : 'farbe'; L.an = weiss;
  $('l-an').checked = L.an; $('l-art').value = L.art; $('l-nm').disabled = weiss;
  if (id === 'natrium') { L.nm = 589.3; $('l-nm').value = reglerVonNm(L.nm); }
  document.querySelectorAll('#licht [data-m]').forEach(b => b.classList.toggle('an', b.dataset.m === L.modus)); spektro.leeren(); lichtZeigen();
  if (id === 'franck_hertz') fhZeigen();
}
function fhZeigen() { // Franck-Hertz: Elektronen mit einstellbarer Beschleunigungsspannung durch Quecksilberdampf
  const el = $('fuehrung'); el.hidden = false; let U = 6;
  el.innerHTML = `<h4>Franck-Hertz-Versuch ${EK_Q('franck_hertz')}</h4><p>Unter 4,9 V fliegen die Elektronen durch. Darüber regen sie Hg-Atome an und verlieren <b>genau 4,9 eV</b>.</p><div class="fh"><input type="range" id="fh-u" min="0" max="15" step="0.5" value="${U}" aria-label="Beschleunigungsspannung"><b id="fh-w"></b></div><div class="nav"><button class="klein akz" id="fh-los">5 Elektronen schießen</button></div>`;
  const zeig = () => $('fh-w').textContent = de(U, 1) + ' V → ' + de(U, 1) + ' eV';
  $('fh-u').oninput = e => { U = +e.target.value; zeig(); }; zeig();
  $('fh-los').onclick = () => { const z = A.zustand; if (!A.laeuft) $('pause').click(); for (let i = 0; i < 5; i++) try { A.k.schiesse('e-', 1, z.hoehe * (.15 + .7 * Math.random()), 0, Math.max(.05, U) * 1e-6, 0); } catch (err) { console.error(err); } };
}
const LICHT_SZ = new Set(['h_spektrum', 'absorption_h', 'natrium', 'franck_hertz']);
const THEMA_PROZ = new Set(['penning', 'stossanregung', 'stossuebertrag', 'stossabregung', 'stossionisation', 'photoeffekt']); // Protokollzeilen mit Themen-Erklaerung
const ATOMAR = new Set(['rekombination', 'absorption', 'emission', 'stossanregung', 'photoeffekt', 'stossionisation', 'stossabregung', 'penning', 'stossuebertrag']);
const LINIEN_EINRAST = [121.57, 102.57, 656.47, 486.27, 434.17, 410.29, 589.3, 253.73, 184.95]; // Regler rastet auf echten Linien ein
function einBild(jetzt) {
  if (A.laeuft) { // hoechstens rund 20 ms rechnen, damit das Bild nie einfriert
    const t0 = performance.now(); let rest = A.tempo, evs = [];
    while (rest > 0) { const n = Math.min(rest, 2); A.k.schritt(n); rest -= n; const e = A.k.ereignisse(); if (e.length) evs = evs.concat(e); if (performance.now() - t0 > 20) break; }
    A.gebremst = rest > 0; verarbeite(evs);
    lichtSchritt();
  }
  lesen(); zeichne(jetzt); bild++;
  if (bild % 15 === 0 && !A.knall && A.spaltungen >= 10) { // Kettenreaktion ausser Kontrolle?
    const kr = A.k.kettenreaktion();
    const gg = kr.geburten_je_generation, waechst = gg.some((n, i) => i >= 2 && n >= 6 && n >= gg[i - 1]); // eine spaete Generation ist mindestens so gross wie die davor: k >= 1
    if (kr.k_gesamt > 1 || waechst) {
      A.knall = true; A.laeuft = false; $('pause').textContent = 'Weiter'; const er = $('erklaer'); if (er) er.hidden = true;
      explosion({ spaltungen: A.spaltungen, mev: A.energieFrei, k: Math.max(kr.k_gesamt, ...gg.map((n, i) => i >= 2 && gg[i - 1] ? n / gg[i - 1] : 0)), nochmal: () => ladeSzene('kettenreaktion_u235', 'reaktor'), schliessen: () => $('leeren').click() });
    }
  }
  if (bild % 15 === 0) { entdecken(); bilanzZeigen(); ketteZeigen(); if (A.auswahl != null) steckbriefZeigen(false); }
}
window.atomwerkPruefung = { A, spektro, zeigeThema, bilder: n => { for (let i = 0; i < n; i++) einBild(performance.now()); return koerper.map(b => nameVon(b) + (b.angeregt ? '*' : '')).join(' '); } }; // nur zum Testen
function bilanzZeigen() {
  const b = A.k.bilanz(), ok = (x) => x.ist === x.soll, c = v => v ? 'ok' : 'falsch';
  const lep = ok(b.leptonenzahl.e) && ok(b.leptonenzahl.mu) && ok(b.leptonenzahl.tau);
  $('bilanz').innerHTML = `<span class="${c(ok(b.ladung))}">Ladung ${b.ladung.ist > 0 ? '+' : ''}${b.ladung.ist}</span><span class="${c(ok(b.baryonenzahl))}">Baryonen ${b.baryonenzahl.ist}</span><span class="${c(lep)}">Leptonen ${b.leptonenzahl.e.ist}</span><span class="nur-genau">ΔE ${b.energie_mev.abweichung.toExponential(1).replace('.', ',')} MeV</span>`;
}
function ketteZeigen() {
  const el = $('kette');
  if (A.spiel === 'stern') {
    const zahl = new Map(); for (const b of koerper) if (b.kern && b.z > 0) { const n = kernName(b.z, b.n); zahl.set(n, (zahl.get(n) || 0) + 1); }
    el.hidden = false; el.innerHTML = '<span>Im Stern:</span>' + [...zahl].sort((a, b) => b[1] - a[1]).slice(0, 7).map(([n, c]) => `<span><b>${c}</b> ${glHtml(n)}</span>`).join('');
    return;
  }
  const kr = A.k.kettenreaktion(), summe = kr.geburten_je_generation.reduce((a, b) => a + b, 0);
  if (summe < 2) { el.hidden = true; return; }
  const kl = kr.bewertung.startsWith('ueber') ? 'ueber' : kr.bewertung.startsWith('unter') ? 'unter' : 'krit';
  el.hidden = false; el.innerHTML = `<span>Vermehrungsfaktor</span><b>k = ${de(kr.k_gesamt)}</b><span class="${kl}">${uml(kr.bewertung)}</span><span>${kr.freie_neutronen} freie Neutronen</span>`;
}

// ---------- Steckbrief ----------
function steckbriefZeigen(neu) {
  const el = $('steckbrief'), b = koerper.find(x => x.id === A.auswahl);
  if (!b) { el.hidden = true; A.auswahl = null; return; }
  if (!neu && performance.now() - letzteAuswahlZeit < 400) return; letzteAuswahlZeit = performance.now();
  const ekin = Math.max(0, b.e - b.m), zeile = (a, w, h) => `<dt>${a}</dt><dd>${w}${herk(h)}</dd>`;
  let h = '';
  if (b.kern) {
    const n = A.k.nuklid(b.z, b.n), Aa = b.z + b.n;
    h = `<h3>${esc(b.z === 0 ? 'Neutron' : Aa === 1 ? 'Proton' : (n.element || n.symbol) + '-' + Aa)}</h3><div class="unter">${nukHtml(Aa, b.z, n.symbol)} &nbsp; ${b.z} Protonen · ${b.n} Neutronen</div><dl>`
      + zeile('Bindung je Nukleon', de(n.bindung_je_nukleon, 3) + ' MeV', n.masse_herkunft) + zeile('Halbwertszeit', zeitText(n.halbwertszeit), n.halbwertszeit_herkunft)
      + (n.zerfaelle && n.zerfaelle.length ? zeile('Zerfall', esc(String(n.zerfaelle[0].art ?? n.zerfaelle[0].name ?? ''))) : '')
      + zeile('Bewegungsenergie', energieText(ekin)) + (b.anr > 1e-6 ? zeile('Anregung', de(b.anr) + ' MeV') : '') + zeile('Kernradius', de(b.r, 2) + ' fm', n.radius_herkunft)
      + `</dl><div class="knoepfe"><button class="klein akz" data-tat="baustein">Als Baustein</button>${Aa === 1 ? '<button class="klein" data-tat="quark">Hineinzoomen</button>' : b.z > 0 ? '<button class="klein" data-tat="huelle">Hülle ansehen</button>' : ''}<button class="klein" data-tat="erklaer">Erklär mir das</button><button class="klein" data-tat="weg">Entfernen</button></div>`;
  } else {
    const kt = A.kat[b.tid];
    h = `<h3>${esc(kt.name)}</h3><div class="unter">${esc(kt.symbol)} · ${kt.klasse === 'hadron' ? (Math.abs(kt.baryonenzahl) > .5 ? 'Baryon' : 'Meson') : kt.klasse === 'boson' ? 'Austauschteilchen' : kt.klasse === 'lepton' ? 'Lepton' : 'Quark'}</div><dl>`
      + zeile('Masse', massenText(kt.masse), kt.herkunft) + zeile('Ladung', (kt.ladung > 0 ? '+' : '') + de(kt.ladung, kt.ladung % 1 ? 2 : 0) + ' e') + zeile('Spin', kt.spin === .5 ? '½' : String(kt.spin))
      + zeile('Lebensdauer', zeitText(kt.lebensdauer)) + (kt.quarks ? zeile('Quarks', esc(kt.quarks)) : '') + zeile('Energie', energieText(kt.masse === 0 ? b.e : ekin))
      + `</dl><div class="knoepfe"><button class="klein akz" data-tat="baustein">Als Baustein</button>${kt.quarks ? '<button class="klein" data-tat="quark">Hineinzoomen</button>' : ''}<button class="klein" data-tat="erklaer">Erklär mir das</button><button class="klein" data-tat="weg">Entfernen</button></div>`;
  }
  el.innerHTML = h; el.hidden = false;
  el.onclick = ev => {
    const tat = ev.target.dataset.tat; if (!tat) return;
    if (tat === 'weg') { A.k.entferne(b.id); A.auswahl = null; el.hidden = true; }
    if (tat === 'baustein') setzeWerkzeug(artVon(b), nameVon(b));
    if (tat === 'erklaer') zeigeErklaerung(artVon(b));
    if (tat === 'quark') oeffneTafel('quark', ctx, b.kern ? (b.z ? 'p' : 'n') : A.kat[b.tid].key);
    if (tat === 'huelle') oeffneTafel('huelle', ctx, [b.z, b.n]);
  };
}

// ---------- Baukasten ----------
const STEINE = [[[1, 0], 'Proton'], [[0, 1], 'Neutron'], ['e-', 'Elektron'], ['e+', 'Positron'], ['gamma', 'Photon'], [[1, 1], 'Deuterium'], [[1, 2], 'Tritium'], [[2, 2], 'Helium-4'], [[6, 6], 'C-12'], [[92, 143], 'U-235']];
export function artBild(canvas, art) {
  vorschau(canvas, (gg, x, y, r) => {
    if (Array.isArray(art)) { const R = Math.min(r - 3, 6 + 5 * Math.pow(art[0] + art[1], .28)); const im = kernBild(art[0], art[1], R); gg.drawImage(im, x - im.halb, y - im.halb, im.halb * 2, im.halb * 2); }
    else { const kt = A.katKey.get(art), st = kt.stil || (kt.stil = stilVon(kt)); zeichneTeilchen(gg, st, x, y, Math.min(r - 5, st.r * 1.5), 1, -.4, 0, false); }
  });
}
function kastenBauen(extra) {
  const el = $('kasten'); el.innerHTML = '';
  for (const [art, name] of extra ? [extra, ...STEINE] : STEINE) {
    const b = document.createElement('button'); b.className = 'stein'; b.title = name + ' – anklicken, dann in die Kammer klicken oder ziehen';
    b.innerHTML = `<canvas></canvas><small>${esc(name)}</small>`; b.art = art; el.append(b); artBild(b.firstChild, art);
    if (A.werkzeug && JSON.stringify(A.werkzeug) === JSON.stringify(art)) b.classList.add('an');
    b.addEventListener('pointerdown', ev => { b.setPointerCapture(ev.pointerId); b.x0 = ev.clientX; b.y0 = ev.clientY; });
    b.addEventListener('pointerup', ev => {
      if (Math.hypot(ev.clientX - b.x0, ev.clientY - b.y0) > 30) { setzeWerkzeug(art, name, true); setzen(art, ev.clientX, ev.clientY); }
      else setzeWerkzeug(A.werkzeug && JSON.stringify(A.werkzeug) === JSON.stringify(art) ? null : art, name, true);
    });
    // Tastatur: Enter/Leertaste lösen click mit detail 0 aus (Maus/Touch: detail >= 1, schon oben behandelt)
    b.addEventListener('click', ev => {
      if (ev.detail !== 0) return;
      setzeWerkzeug(A.werkzeug && JSON.stringify(A.werkzeug) === JSON.stringify(art) ? null : art, name, true);
      // kastenBauen() baut die Knöpfe neu: Fokus auf denselben Baustein zurückholen
      for (const nb of el.children) if (JSON.stringify(nb.art) === JSON.stringify(art)) nb.focus();
    });
  }
}
// ---------- Erklaerfenster ----------
function zeigeErklaerung(art) {
  let el = $('erklaer'); if (!el) { el = document.createElement('aside'); el.id = 'erklaer'; el.className = 'erklaer'; el.setAttribute('aria-label', 'Erklärung'); document.body.append(el); }
  const kern = Array.isArray(art), kat = kern ? null : A.katKey.get(art); let nuk = null;
  if (kern) { try { nuk = A.k.nuklid(art[0], art[1]); nuk = { ...nuk, stabil: zeitText(nuk.halbwertszeit) === 'stabil' }; } catch (e) { nuk = null; } }
  const e = erklaere(art, kat, nuk), auto = localStorage.getItem('aw-erklaer') !== 'aus';
  const block = (nr, kl, titel, text) => `<div class="e-b"><i class="${kl}">${nr}</i><div><b>${titel}</b><p>${esc(text)}</p></div></div>`;
  el.innerHTML = `<button class="e-x" aria-label="Erklärung schließen">×</button><div class="e-kopf"><canvas></canvas><div><small>Was ist das?</small><h3>${esc(e.name)}</h3></div></div>`
    + block('1', 'i1', 'Woher kommt es?', e.woher) + block('2', 'i2', 'Was macht es?', e.macht) + block('3', 'i3', 'So benutzt du es', e.nutzen)
    + `<div class="e-echt"><b>Echtes Beispiel</b><p>${esc(e.beispiel)}</p></div>`
    + (e.versuch ? `<button class="klein akz e-los">Ausprobieren: ${esc(e.versuch[0])}</button>` : '')
    + `<label class="e-auto"><input type="checkbox" ${auto ? 'checked' : ''}> beim Auswählen automatisch zeigen</label>`;
  el.hidden = false; artBild(el.querySelector('canvas'), art);
  el.querySelector('.e-x').onclick = () => el.hidden = true;
  el.querySelector('.e-auto input').onchange = ev => localStorage.setItem('aw-erklaer', ev.target.checked ? 'an' : 'aus');
  const los = el.querySelector('.e-los'); if (los) los.onclick = () => { el.hidden = true; ladeSzene(e.versuch[1], e.versuch[2]); };
}
const EK_Q = id => `<button class="ek-q" data-thema="${id}" aria-label="Erklärung zum Thema">?</button>`;
function zeigeThema(id) { // Themen-Erklaerung (Licht): gleiche Optik wie zeigeErklaerung, aber ohne Teilchenbild
  const e = erklaereThema(id); if (!e) return;
  let el = $('erklaer'); if (!el) { el = document.createElement('aside'); el.id = 'erklaer'; el.className = 'erklaer'; el.setAttribute('aria-label', 'Erklärung'); document.body.append(el); }
  const block = (nr, kl, titel, text) => `<div class="e-b"><i class="${kl}">${nr}</i><div><b>${titel}</b><p>${esc(text)}</p></div></div>`;
  el.innerHTML = `<button class="e-x" aria-label="Erklärung schließen">×</button><div class="e-kopf"><span class="ek-sym" aria-hidden="true">hν</span><div><small>Was passiert hier?</small><h3>${esc(e.name)}</h3></div></div>`
    + block('1', 'i1', 'Woher kommt es?', e.woher) + block('2', 'i2', 'Was passiert?', e.macht) + block('3', 'i3', 'So probierst du es aus', e.nutzen)
    + `<div class="e-echt"><b>Echtes Beispiel</b><p>${esc(e.beispiel)}</p></div>`
    + (e.versuch && e.versuch[1] !== A.szene?.id ? `<button class="klein akz e-los">Ausprobieren: ${esc(e.versuch[0])}</button>` : '');
  el.hidden = false; el.scrollTop = 0;
  el.querySelector('.e-x').onclick = () => el.hidden = true;
  const los = el.querySelector('.e-los'); if (los) los.onclick = () => { el.hidden = true; ladeSzene(e.versuch[1], e.versuch[2]); };
}
export function setzeWerkzeug(art, name, ausKasten) {
  A.werkzeug = art;
  if (art && localStorage.getItem('aw-erklaer') !== 'aus') zeigeErklaerung(art);
  const bekannt = !art || STEINE.some(s => JSON.stringify(s[0]) === JSON.stringify(art));
  kastenBauen(bekannt ? (A.extra || null) : (A.extra = [art, name || '']));
  if (art && !ausKasten) hinweis((name || 'Baustein') + ' gewählt: in die Kammer klicken zum Setzen, ziehen zum Schießen.');
}
function setzen(art, sx, sy, winkel, ekin) {
  const [x, y] = zuWelt(sx, sy); let id;
  try { id = ekin ? A.k.schiesse(art, x, y, winkel, ekin, 0) : (art === 'gamma' || (typeof art === 'string' && art.startsWith('nu_'))) ? A.k.schiesse(art, x, y, 0, 1, 0) : A.k.hinzu(art, x, y, {}); }
  catch (e) { hinweis('Das Teilchen lässt sich hier nicht einsetzen.'); return; }
  if (!A.zustand.thermisch && !ekin) { /* ruht */ }
  A.auswahl = id; lesen(); steckbriefZeigen(true);
  if (!A.szene && !$('protokoll').children.length) $('satz').textContent = ekin ? 'Abgeschossen. Trifft es einen anderen Kern, entscheidet die Physik, was passiert.' : 'Gesetzt. Wähl einen zweiten Baustein und zieh in der Kammer, um ihn darauf zu schießen.';
}

// ---------- Zeiger ----------
function treffer(sx, sy) { let best = null, bd = 1e9; for (const b of koerper) { const [x, y] = zuSchirm(b.x, b.y), d = Math.hypot(x - sx, y - sy) - (b.R || 8); if (d < 8 && d < bd) { bd = d; best = b; } } return best; }
cv.addEventListener('pointerdown', ev => {
  cv.setPointerCapture(ev.pointerId); const b = treffer(ev.clientX, ev.clientY);
  if (A.werkzeug && !b) zug = { art: A.werkzeug, x0: ev.clientX, y0: ev.clientY, x: ev.clientX, y: ev.clientY, weit: false };
  else if (b) { A.auswahl = b.id; steckbriefZeigen(true); zug = { id: b.id, x0: ev.clientX, y0: ev.clientY }; }
  else { A.auswahl = null; $('steckbrief').hidden = true; zug = { schwenk: true, x0: ev.clientX, y0: ev.clientY, ox: kam.ox, oy: kam.oy }; }
});
cv.addEventListener('pointermove', ev => {
  if (!zug) { cv.style.cursor = treffer(ev.clientX, ev.clientY) ? 'grab' : A.werkzeug ? 'crosshair' : 'default'; return; }
  if (zug.art) { zug.x = ev.clientX; zug.y = ev.clientY; zug.weit = Math.hypot(zug.x - zug.x0, zug.y - zug.y0) > 10; }
  else if (zug.id != null) { const [x, y] = zuWelt(ev.clientX, ev.clientY); A.k.bewege(zug.id, x, y); }
  else if (zug.schwenk) { kam.ox = zug.ox + ev.clientX - zug.x0; kam.oy = zug.oy + ev.clientY - zug.y0; }
});
cv.addEventListener('pointerup', () => {
  if (zug && zug.art) { const dx = zug.x - zug.x0, dy = zug.y - zug.y0, len = Math.hypot(dx, dy); len > 10 ? setzen(zug.art, zug.x0, zug.y0, Math.atan2(dy, dx), schussEnergie(len)) : setzen(zug.art, zug.x0, zug.y0); }
  zug = null;
});
cv.addEventListener('wheel', ev => { ev.preventDefault(); const f = Math.exp(-ev.deltaY * .0012), [wx, wy] = zuWelt(ev.clientX, ev.clientY); kam.ms = Math.max(.2, Math.min(80, kam.ms * f)); kam.ox = ev.clientX - wx * kam.ms; kam.oy = ev.clientY - wy * kam.ms; }, { passive: false });
addEventListener('keydown', ev => {
  if (ev.target.closest?.('input,select,textarea') || document.body.classList.contains('im-labor') || document.body.classList.contains('im-spektrum')) return;
  if (ev.key === 'Escape') { if (!$('tafel').hidden) schliesseTafel(); else setzeWerkzeug(null); }
  if ((ev.key === 'Delete' || ev.key === 'Backspace') && A.auswahl != null) { A.k.entferne(A.auswahl); A.auswahl = null; $('steckbrief').hidden = true; }
  // Leertaste auf einem Knopf drueckt den Knopf (Browser-Verhalten), statt zu pausieren
  if (ev.key === ' ' && !ev.target.closest?.('button')) { ev.preventDefault(); pause(); }
});

// ---------- Regler ----------
const REGLER = [
  { id: 'tempo', name: 'Tempo', hilfe: 'Rechenschritte pro Bild', von: v => Math.max(1, Math.round(Math.pow(10, v / 100 * 2.6))), zu: w => Math.log10(Math.max(1, w)) / 2.6 * 100, text: w => w + ' ×', setze: w => A.tempo = w, lies: () => A.tempo },
  { id: 'temp', name: 'Temperatur', hilfe: 'links fast 0 Kelvin (alles steht still), rechts 2·10¹⁰ K: heißer als jeder brennende Stern, so heiß wie das Universum in seiner ersten Sekunde (Teilchen stoßen von selbst zusammen)', von: v => v < 1 ? 0 : Math.pow(10, v <= 30 ? -10 + (v - 1) / 29 * 9 : -1 + (v - 30) / 70 * 4.3), zu: w => w <= 0 ? 0 : w <= .1 ? Math.max(1, 1 + (Math.log10(w) + 10) / 9 * 29) : 30 + (Math.log10(w) + 1) / 4.3 * 70, text: w => w <= 0 ? 'aus' : (w < 1e-3 ? '' : (w < 1 ? de(w * 1000, 0) + ' eV' : de(w, 0) + ' keV') + ' · ') + kelvin(w), setze: w => { A.k.temperatur(w); A.zustand = A.k.zustand(); if (w > 0 && w < 1e-6) hinweis('Fast am absoluten Nullpunkt: Die Teilchen stehen beinahe still. Ohne Bewegung gibt es keine Stöße und keine Fusion.', 4200); else if (w > 300) hinweis('Über 3 Mrd. K: Hier entstehen Elektron-Positron-Paare, und die Wand füllt die Kammer mit Wärmestrahlung (Planck-Spektrum). Ab etwa 10 Mrd. K zerlegt dieses Lichtbad die Kerne in Protonen, Neutronen und Heliumkerne. Darstellungstricks: Das Zerlegen läuft im Zeitraffer, es sind höchstens 120 Lichtteilchen zu sehen, und ab 300 Teilchen lässt die Wand leichte Teilchen hinaus (Überdruckventil, sie bleiben in der Bilanz). Die Energie aus Temperatur und Lichtbad zählt nicht als „frei geworden“.', 7500); }, lies: () => A.zustand.thermisch ? A.zustand.temperatur_kev : 0 },
  { id: 'zeit', name: 'Zeitraffer für Zerfälle', hilfe: 'so viel Zeit vergeht für die Zerfallsuhr pro Schritt (Darstellungstrick)', von: v => v < 1 ? 0 : Math.pow(10, -22 + v / 100 * 39), zu: w => w <= 0 ? 0 : (Math.log10(w) + 22) / 39 * 100, text: w => w <= 0 ? 'aus' : zeitText(w), setze: w => { A.k.zeitfaktoren(A.zustand.dt_fm, w); A.zustand.zerfall_s_pro_schritt = w; }, lies: () => A.zustand.zerfall_s_pro_schritt },
  { id: 'mag', genau: true, name: 'Magnetfeld', hilfe: 'krümmt die Bahnen geladener Teilchen (Lorentzkraft)', min: -100, von: v => v / 100 * .2, zu: w => w / .2 * 100, text: w => w === 0 ? 'aus' : de(w / 3e-13 / 1e11, 1) + ' · 10¹¹ T', setze: w => { A.k.magnetfeld(w); A.zustand.b_feld = w; }, lies: () => A.zustand.b_feld },
  { id: 'glueck', genau: true, name: 'Reaktions-Verstärkung', hilfe: 'macht seltene Reaktionen häufiger (Darstellungstrick, 1 = echt)', von: v => Math.pow(10, Math.round(v / 5)), zu: w => Math.log10(Math.max(1, w)) * 5, text: w => w === 1 ? 'echt (× 1)' : '× 10^' + Math.round(Math.log10(w)), setze: w => { A.k.verstaerkung(w); A.zustand.verstaerkung = w; }, lies: () => A.zustand.verstaerkung },
];
const kelvin = kev => { const K = kev * 1.16e7; return K < 1 ? de(K * 1000, K < .01 ? 1 : 0) + ' mK' : K < 1e3 ? de(K, K < 10 ? 1 : 0) + ' K' : K < 1e6 ? de(K / 1e3, K < 1e4 ? 1 : 0) + ' Tsd. K' : K >= 1e9 ? de(K / 1e9, 1) + ' Mrd. K' : de(K / 1e6, K < 1e7 ? 1 : 0) + ' Mio. K'; };
function reglerBauen() {
  const el = $('regler'); el.innerHTML = '';
  for (const r of REGLER) {
    const d = document.createElement('div'); d.className = 'reg' + (r.genau ? ' nur-genau' : '');
    d.innerHTML = `<label for="r-${r.id}">${r.name}<output id="o-${r.id}"></output></label><input type="range" id="r-${r.id}" min="${r.min || 0}" max="100" step="1"><small>${r.hilfe}</small>`;
    el.append(d); d.querySelector('input').addEventListener('input', ev => { const w = r.von(+ev.target.value); r.setze(w); $('o-' + r.id).textContent = r.text(w); });
  }
  const sw = document.createElement('div'); sw.innerHTML = `<label class="schalter"><input type="checkbox" id="s-wand"> Kammer geschlossen</label><small>an: Teilchen prallen an der Wand ab · aus: sie fliegen hinaus. Licht und Neutrinos entkommen immer.</small>`; el.append(sw);
  const s = document.createElement('div'); s.className = 'nur-genau';
  s.innerHTML = `<label class="schalter"><input type="checkbox" id="s-w"> W-Boson sichtbar</label><label class="schalter"><input type="checkbox" id="s-k"> Coulombkraft</label>`;
  el.append(s);
  $('s-wand').addEventListener('change', ev => { A.k.wand(ev.target.checked); A.zustand = A.k.zustand(); hinweis(ev.target.checked ? 'Kammer geschlossen: Teilchen bleiben drin.' : 'Kammer offen: Teilchen können hinausfliegen.', 2600); });
  $('s-w').addEventListener('change', ev => A.k.wSichtbar(ev.target.checked)); $('s-k').addEventListener('change', ev => A.k.kraefte(ev.target.checked));
}
function reglerAngleichen() {
  for (const r of REGLER) { const w = r.lies(); $('r-' + r.id).value = r.zu(w); $('o-' + r.id).textContent = r.text(w); }
  $('s-wand').checked = !!A.zustand.wand; $('s-w').checked = A.zustand.w_sichtbar; $('s-k').checked = A.zustand.kraefte;
}

// ---------- Szenen ----------
function zuruecksetzen() { spektro.leeren(); L.an = false; $('l-an').checked = false; A.meilen = new Set(); A.spaltungen = 0; A.knall = false; ketten.clear(); spuren.clear(); effekte = []; A.auswahl = null; A.energieFrei = 0; A.massen.clear(); $('steckbrief').hidden = true; $('zaehler').hidden = true; $('kette').hidden = true; $('protokoll').innerHTML = ''; $('gleichung').innerHTML = ''; const tk = $('thema-knopf'); if (tk) tk.hidden = true; }
export function ladeSzene(id, spiel) {
  const s = A.szenen.find(x => x.id === id); if (!s) return;
  if (s.typ === 'quark') { oeffneTafel('quark', ctx, 'p'); return; }
  if (A.novaZu) A.novaZu(); // Spielwiese Supernova/Radiokarbon schliessen
  A.k.neu(Math.floor(Math.random() * 1e9) + 1); A.k.ladeSzene(id); A.k.ereignisse(); A.szene = s; A.spiel = spiel || null; A.zustand = A.k.zustand();
  zuruecksetzen(); A.tempo = A.zustand.thermisch ? 2 : A.zustand.dt_fm < 1 ? 8 : 3; einpassen(); reglerAngleichen();
  if (spiel === 'roehre') { GLUT.r = GLUT.g = GLUT.b = GLUT.w = 0; lichtAuf(id); } // Elektronenzahl kommt aus der Szene (elektronen_soll), der Schieber liest sie in roehreZeigen
  const tk = $('thema-knopf'); if (tk) { tk.hidden = !erklaereThema(id); tk.dataset.thema = id; }
  $('szenenname').textContent = spiel === 'roehre' ? 'Leuchtröhre · ' + (GASE.find(g => g[0] === id)?.[1] || '') : spiel === 'stern' ? 'Spielwiese · Stern füttern' : spiel === 'reaktor' ? 'Spielwiese · Kritische Masse' : spiel === 'nova' ? 'Spielwiese · Supernova' : spiel === 'c14' ? 'Spielwiese · Radiokarbon' : s.name;
  $('satz').innerHTML = esc(uml(spiel === 'roehre' ? 'Elektronen fliegen durch das Gas. Schau rechts ins Spektrometer: Jedes Gas leuchtet nur in seinen eigenen Linien.' : spiel === 'stern' ? 'Dein Stern brennt bei 100 keV. Leg Wasserstoff nach und dreh die Temperatur hoch: Ab etwa 300 keV zündet das Heliumbrennen.' : spiel === 'nova' ? 'Eisenkerne im Neutronensturm. Oben siehst du die Nuklidkarte: Zünde den r-Prozess und sieh zu, wie die Kerne nach rechts ins Neutronenreiche wandern.' : spiel === 'c14' ? 'Neutronen aus der kosmischen Strahlung treffen Stickstoff der Luft. Manchmal wird daraus ¹⁴C: der Stoff, mit dem man Holz und Knochen datiert.' : spiel === 'reaktor' ? 'Ein Neutron trifft Uran-235. Leg mehr Uran dazu: Je dichter es liegt, desto mehr Neutronen treffen wieder einen Kern. Ab k = 1 trägt sich die Kettenreaktion selbst.' : s.beschreibung));
  fuehrungZeigen(s.gefuehrt && !spiel ? A.k.fuehrung(id) : null); spielZeigen(); A.laeuft = true; $('pause').textContent = 'Pause';
}
let fStand = 0;
function fuehrungZeigen(f) {
  const el = $('fuehrung'); if (!f || f.fehler) { el.hidden = true; return; }
  const seiten = [{ titel: f.titel, erklaerung: f.einleitung }, ...f.schritte]; fStand = 0;
  const zeig = () => { const s = seiten[fStand]; el.innerHTML = `<h4>${esc(uml(s.titel))}</h4><p>${esc(uml(s.erklaerung))}${s.reaktion ? '<br><span class="gl" style="margin-top:6px">' + glHtml(s.reaktion) + '</span>' : ''}</p><div class="nav"><button class="klein" data-d="-1">Zurück</button><span>${fStand + 1} / ${seiten.length}</span><button class="klein akz" data-d="1">Weiter</button></div>`; };
  el.onclick = ev => { const d = +ev.target.dataset.d; if (d) { fStand = Math.max(0, Math.min(seiten.length - 1, fStand + d)); zeig(); } };
  zeig(); el.hidden = false;
}
// ---------- Leuchtroehre ----------
const GASE = [['roehre_ne', 'Neon'], ['roehre_he', 'Helium'], ['roehre_ar', 'Argon'], ['roehre_h', 'Wasserstoff'], ['roehre_na', 'Natrium'], ['roehre_hg', 'Quecksilber'], ['leuchtstoff', 'Leuchtstoffröhre'], ['roehre_mix', 'Neon + Argon'], ['roehre_hene', 'Helium+Neon']];
const GLUT = { r: 0, g: 0, b: 0, w: 0 };
const PHOSPHOR = [[611, .45], [544, .35], [450, .2]]; // Dreibanden-Leuchtstoff (Eu³⁺ rot, Tb³⁺ gruen, Eu²⁺ blau)
function glimme(nm) {
  const dazu = (l, gw) => { const [r, g, b] = rgb(l); GLUT.r += r * gw; GLUT.g += g * gw; GLUT.b += b * gw; GLUT.w += gw; };
  if (nm >= 380 && nm <= 780) dazu(nm, 1);
  else if (A.szene?.id === 'leuchtstoff' && nm > 200 && nm < 300) for (const [l, gw] of PHOSPHOR) { dazu(l, gw * 1.6); spektro.zaehle(1239.84e-6 / l, 'aus'); } // UV trifft die Beschichtung: Darstellung des umgewandelten Lichts
}
function roehreZeigen() {
  const el = $('fuehrung'), z = A.zustand, id = A.szene?.id;
  el.innerHTML = `<h4>Leuchtröhre ${EK_Q(id)}</h4><p>Die Spannung beschleunigt Elektronen von links (Kathode) nach rechts (Anode). Stoßen sie ein Atom hart genug an, leuchtet es in seiner eigenen Farbe.</p><div class="lb-chips gaschips">${GASE.map(([s, n]) => `<button data-gas="${s}" class="${s === id ? 'an' : ''}">${n}</button>`).join('')}</div>
    <div class="fh"><input type="range" id="rh-u" min="0" max="150" step="1" value="${Math.round(z.spannung || 0)}" aria-label="Spannung"><b id="rh-w"></b></div><div class="fh"><input type="range" id="rh-n" min="6" max="60" step="1" value="${A.zustand.elektronen_soll || 12}" aria-label="Elektronen"><b id="rh-nw"></b></div>`;
  const zeig = () => $('rh-w').textContent = `${Math.round(A.zustand.spannung || 0)} V · Strom ${A.zustand.strom || 0}`;
  $('rh-u').oninput = ev => { A.k.feld(+ev.target.value); A.zustand = A.k.zustand(); zeig(); };
  const nz = () => $('rh-nw').textContent = `${$('rh-n').value} Elektronen`; nz();
  $('rh-n').oninput = ev => { A.k.roehreElektronen(+ev.target.value); A.zustand = A.k.zustand(); nz(); };
  el.querySelectorAll('[data-gas]').forEach(b => b.onclick = () => ladeSzene(b.dataset.gas, 'roehre'));
  zeig(); A.roehreZeig = zeig; el.onclick = null; el.hidden = false;
}
function spielZeigen() {
  const el = $('fuehrung'); if (!A.spiel) return;
  if (A.spiel === 'roehre') return roehreZeigen();
  if (A.spiel === 'nova' || A.spiel === 'c14') { import('./nova.js').then(m => m.spielwiese(ctx, A.spiel)); return; }
  const z = A.zustand, zufall = () => [z.breite * (.15 + .7 * Math.random()), z.hoehe * (.15 + .7 * Math.random())];
  const knoepfe = A.spiel === 'stern' ? [['+ Wasserstoff', () => { for (let i = 0; i < 6; i++) A.k.hinzu([1, 0], ...zufall(), {}); A.k.temperatur(A.zustand.temperatur_kev); }], ['+ Helium', () => { for (let i = 0; i < 4; i++) A.k.hinzu([2, 2], ...zufall(), {}); A.k.temperatur(A.zustand.temperatur_kev); }]]
    : [['+ Uran-235', () => { for (let i = 0; i < 6; i++) A.k.hinzu([92, 143], z.breite * (.3 + .4 * Math.random()), z.hoehe * (.3 + .4 * Math.random()), { elektronen: 92 }); }], ['Neutron einschießen', () => A.k.schiesse([0, 1], 2, z.hoehe / 2 + (Math.random() - .5) * 30, 0, 1, 0)], ['Reflektor an/aus', () => { const an = !A.zustand.reflektor; A.k.reflektor(an); A.zustand = A.k.zustand(); hinweis(an ? 'Reflektor an: Die Wand wirft Neutronen zurück. So reicht weniger Uran.' : 'Reflektor aus: Neutronen können entkommen.', 3600); }]];
  el.innerHTML = `<h4>${A.spiel === 'stern' ? 'Stern füttern' : 'Kritische Masse'}</h4><p>${A.spiel === 'stern' ? 'Leg Brennstoff nach und dreh an der Temperatur. Oben siehst du, welche Kerne dein Stern enthält. Schaffst du alle Meilensteine bis zum Eisen? Tipp: Für Kohlenstoff musst du richtig heiß drehen.' : 'Leg Uran nach und schieß Neutronen hinein. Oben steht der Vermehrungsfaktor k. Steigt er über 1, gerät die Kettenreaktion außer Kontrolle. Ein Reflektor hilft.'}</p><div class="nav"></div>`;
  knoepfe.forEach(([n, f], i) => { const b = document.createElement('button'); b.className = 'klein' + (i ? '' : ' akz'); b.textContent = n; b.onclick = f; el.lastChild.append(b); });
  el.onclick = null; el.hidden = false;
}
function freieKammer() { A.k.kammer(400, 400); A.k.temperatur(0); A.k.magnetfeld(0); A.k.verstaerkung(1); A.k.wSichtbar(false); A.k.reflektor(false); A.k.wand(true); A.k.zeitfaktoren(2, 0); A.zustand = A.k.zustand(); A.tempo = 40; }
function pause() { A.laeuft = !A.laeuft; $('pause').textContent = A.laeuft ? 'Pause' : 'Weiter'; }

// ---------- Start ----------
const ctx = { A, lichtAuf, uml, glHtml, nukHtml, zeitText, massenText, setzeWerkzeug, ladeSzene, hinweis, artBild, de, esc };
async function start() {
  A.k = await ladeKern(); A.k.neu(Date.now() % 1e9);
  A.kat = A.k.katalog(); for (const t of A.kat) A.katKey.set(t.key, t);
  A.szenen = A.k.szenen(); freieKammer();
  mass(); reglerBauen(); reglerAngleichen(); kastenBauen(); lichtBauen();
  document.querySelectorAll('[data-tafel]').forEach(b => b.addEventListener('click', () => oeffneTafel(b.dataset.tafel, ctx)));
  // Light Lab: eigener Spielplatz fuer Licht; die Kammer pausiert solange
  let warLaeuft = false, labor = null;
  const laborZu = () => { if (!document.body.classList.contains('im-labor')) return; labor.schliesseLabor(); $('nav-labor').textContent = 'Light Lab'; $('nav-labor').classList.remove('an'); A.laeuft = warLaeuft; $('pause').textContent = A.laeuft ? 'Pause' : 'Weiter'; };
  $('nav-labor').addEventListener('click', async () => {
    if (document.body.classList.contains('im-labor')) { laborZu(); return; }
    if (document.body.classList.contains('im-spektrum')) spektrumZu();
    labor = labor || await import('./labor.js'); warLaeuft = A.laeuft; A.laeuft = false; schliesseTafel();
    labor.oeffneLabor(ctx); $('nav-labor').textContent = innerWidth < 760 ? 'Kammer' : '← Kammer'; $('nav-labor').classList.add('an');
  });
  ctx.laborZu = () => { laborZu(); spektrumZu(); };
  // EM Spectrum: alle elektromagnetischen Wellen
  let spek = null;
  const spektrumZu = () => { if (!document.body.classList.contains('im-spektrum')) return; spek.schliesseSpektrum(); $('nav-spektrum').classList.remove('an'); $('nav-spektrum').textContent = 'EM Spectrum'; if (!document.body.classList.contains('im-labor')) { A.laeuft = warLaeuft; $('pause').textContent = A.laeuft ? 'Pause' : 'Weiter'; } };
  $('nav-spektrum').addEventListener('click', async () => {
    if (document.body.classList.contains('im-spektrum')) { spektrumZu(); return; }
    if (document.body.classList.contains('im-labor')) laborZu();
    spek = spek || await import('./spektrum.js'); warLaeuft = A.laeuft; A.laeuft = false; schliesseTafel();
    spek.oeffneSpektrum(ctx); $('nav-spektrum').classList.add('an'); $('nav-spektrum').textContent = innerWidth < 760 ? 'Kammer' : '← Kammer';
  });
  ctx.photonVersuch = (eMeV, ziel) => { // ein Photon dieser Energie auf ein Wasserstoffatom bzw. Kohlenstoffkerne
    spektrumZu(); laborZu(); $('leeren').click(); A.k.zeitfaktoren(2, 2e-11); A.zustand = A.k.zustand(); const z = A.zustand;
    if (ziel === 'c') for (const f of [.45, .6, .75]) A.k.hinzu([6, 6], z.breite * f, z.hoehe / 2, {}); else A.k.hinzu([1, 0], z.breite * .6, z.hoehe / 2, { elektronen: 1 });
    A.k.schiesse('gamma', 6, z.hoehe / 2, 0, eMeV, 0); reglerAngleichen(); A.laeuft = true; $('pause').textContent = 'Pause';
    const ev = eMeV * 1e6, txt = ev < 10.19 ? 'Diese Portion ist viel zu klein für jeden Sprung im Wasserstoffatom. Erwartung: Das Photon fliegt einfach hindurch.'
      : ev < 10.21 ? 'Genau 10,2 eV: Das passt zum Sprung von n = 1 auf n = 2. Erwartung: Das Atom schluckt das Photon und sendet es kurz danach wieder aus.'
      : ev < 13.6 ? 'Diese Energie passt zu keinem Sprung genau (die nächsten liegen bei 12,09 und 12,75 eV). Erwartung: Das Photon fliegt hindurch.'
      : ev < 1e4 ? 'Mehr als 13,6 eV: genug, um das Elektron herauszureißen. Erwartung: Photoeffekt, das Atom wird zum Ion.'
      : ziel === 'c' ? (eMeV < 1.022 ? 'Unter 1,022 MeV reicht es nicht für ein Elektron-Positron-Paar. Erwartung: kaum etwas, Gamma durchdringt einzelne Kerne meist.' : 'Über 1,022 MeV kann das Photon im Feld eines Kerns zu Elektron und Positron werden; um 20 MeV regt es den Kern so stark an, dass er zerfällt.')
      : 'Röntgen- und Gammaphotonen gehen durch ein einzelnes leichtes Atom fast immer einfach hindurch. Darum sieht man Weichteile im Röntgenbild kaum.';
    $('satz').innerHTML = esc(txt); $('szenenname').textContent = 'Photon mit ' + (ev >= 1e6 ? de(eMeV, 2) + ' MeV' : ev >= 1e3 ? de(ev / 1e3, 2) + ' keV' : ev >= .01 ? de(ev, 2) + ' eV' : 'winziger Energie');
  };
  ctx.laborLaser = async nm => { spektrumZu(); labor = labor || await import('./labor.js'); if (!document.body.classList.contains('im-labor')) $('nav-labor').click(); setTimeout(() => labor.laserVersuch(nm), 60); };
  document.addEventListener('click', ev => { const t = ev.target.closest?.('[data-thema]'); if (t) zeigeThema(t.dataset.thema); });
  $('protokoll').addEventListener('keydown', ev => { const t = ev.target.closest?.('[data-thema]'); if (t && (ev.key === 'Enter' || ev.key === ' ')) { ev.preventDefault(); zeigeThema(t.dataset.thema); } });
  $('tafel-zu').addEventListener('click', schliesseTafel);
  $('pause').addEventListener('click', pause);
  $('leeren').addEventListener('click', () => { if (A.novaZu) A.novaZu(); A.k.neu(Math.floor(Math.random() * 1e9) + 1); A.k.ereignisse(); A.szene = null; A.spiel = null; freieKammer(); einpassen(); reglerAngleichen(); zuruecksetzen(); $('fuehrung').hidden = true; $('szenenname').textContent = 'freie Kammer'; $('satz').textContent = 'Die Kammer ist leer. Zieh ein Teilchen aus dem Baukasten hinein.'; });
  const stufe = genau => { A.genau = genau; document.body.classList.toggle('einfach', !genau); $('stufe-genau').classList.toggle('an', genau); $('stufe-einfach').classList.toggle('an', !genau); };
  $('stufe-einfach').addEventListener('click', () => stufe(false)); $('stufe-genau').addEventListener('click', () => stufe(true));
  // Lebenszeichen nur fuer den lokalen Starter (Atomwerk.exe); auf GitHub Pages gibt es /lebt nicht.
  if (location.hostname === '127.0.0.1' || location.hostname === 'localhost') setInterval(() => fetch('/lebt').catch(() => { }), 5000);
  requestAnimationFrame(takt);
  oeffneTafel('versuche', ctx);
  direktLink();
  addEventListener('hashchange', direktLink);
}

// Direktlinks wie index.html#radar oeffnen gleich eine Ansicht (fuer README und Demo-Links).
function direktLink() {
  const ziel = decodeURIComponent(location.hash.slice(1)).toLowerCase();
  if (!ziel) return;
  const knoepfe = { labor: 'nav-labor', licht: 'nav-labor', spektrum: 'nav-spektrum', wanne: 'nav-wanne', radar: 'nav-radar', collider: 'nav-collider', beschleuniger: 'nav-collider' };
  const tafeln = ['versuche', 'karte', 'jagd', 'kurve', 'modell'];
  setTimeout(() => {
    if (knoepfe[ziel]) $(knoepfe[ziel])?.click();
    else if (tafeln.includes(ziel)) document.querySelector(`nav.haupt [data-tafel="${ziel}"]`)?.click();
  }, 400);
}
start().catch(e => { $('satz').textContent = 'Der Physik-Kern konnte nicht geladen werden: ' + e.message; console.error(e); });
