// EM Spectrum: alle elektromagnetischen Wellen von Radio bis Gamma auf einem Regler.
// Zahlen echt (lambda, f = c/lambda, E = h*c/lambda); die kleinen Animationen sind Schemata (nicht massstaeblich).
import { farbe } from './licht.js';
import { F, kugel, schein, kernBild } from './zeichnen.js';

const C = 299792458, HC = 1.23984198e-6;          // m/s, eV*m
const LMAX = 1e3, LMIN = 1e-14;                    // 1 km ... 10 fm
const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
const lg = Math.log10;
const BAENDER = [
  { id: 'radio', name: 'Radiowellen', bis: 1, farbe: '#ff8a5b', ionisierend: false,
    kurz: 'Länger als ein Meter. Sie gehen durch Wände, Wolken und deinen Körper.',
    woher: 'Elektronen, die in einer Antenne hin und her schwingen. Im All: Pulsare, Gaswolken, Blitze auf Jupiter.',
    materie: 'Sie bringen freie Elektronen in Metallen zum Mitschwingen: In einer Antenne entsteht so ein winziger Wechselstrom. Für Atome sind ihre Portionen viel zu klein, sie gehen einfach durch.',
    nutzen: 'Radio, Fernsehen, Funk. Im MRT kippen Radiowellen (64 MHz bei 1,5 Tesla) die Kernspins der Protonen in deinem Körper.',
    echt: 'Seit 1895 sind Radiowellen von der Erde unterwegs: Die ersten Sendungen sind heute über 100 Lichtjahre weit gekommen.' },
  { id: 'mikro', name: 'Mikrowellen', bis: 1e-3, farbe: '#ffb347', ionisierend: false,
    kurz: 'Zwischen einem Millimeter und einem Meter.',
    woher: 'Magnetrons im Mikrowellenherd, Handys, WLAN, Radar. Und das ganze Weltall: die kosmische Hintergrundstrahlung, das Nachglühen des Urknalls (2,7 K).',
    materie: 'Wassermoleküle sind kleine Dipole. Im Wechselfeld werden sie hin und her gedreht, stoßen und reiben aneinander, und das Essen wird warm. Das ist keine Resonanz, sondern Reibung.',
    nutzen: 'Kochen (2,45 GHz), WLAN, Handy, GPS, Radar, Wettersatelliten.',
    echt: 'Wasserstoffatome im All senden eine Mikrowellenlinie bei 21 cm aus, wenn der Spin des Elektrons umklappt. Damit wurde die Spiralform der Milchstraße entdeckt.' },
  { id: 'ir', name: 'Infrarot', bis: 780e-9, farbe: '#ff5a5f', ionisierend: false,
    kurz: 'Wärmestrahlung, knapp unter dem Rot.',
    woher: 'Alles, was warm ist. Du selbst leuchtest am stärksten bei 9,3 µm (Wien: 2898 µm·K / 310 K). Die Sonne schickt etwa die Hälfte ihrer Energie als Infrarot.',
    materie: 'Moleküle beginnen zu schwingen: Ihre Atome federn gegeneinander. CO₂ schluckt so bei 15 µm und 4,3 µm. Das hält Wärme in der Atmosphäre fest: der Treibhauseffekt.',
    nutzen: 'Wärmebildkameras, Fernbedienungen (940 nm), Glasfaser-Internet (1550 nm), Nachtsicht.',
    echt: 'Wilhelm Herschel entdeckte Infrarot 1800 mit einem Thermometer hinter dem roten Ende eines Prismen-Spektrums.' },
  { id: 'sichtbar', name: 'Sichtbares Licht', bis: 380e-9, farbe: '#ffffff', ionisierend: false,
    kurz: 'Das winzige Fenster von 380 bis 780 nm, für das wir Augen haben.',
    woher: 'Die Sonne (am hellsten um 500 nm), Lampen, Flammen, und Atome, deren Elektronen zwischen Stufen springen.',
    materie: 'Elektronen in der Atomhülle springen auf eine höhere Stufe, aber nur bei genau passender Farbe. In deinem Auge knickt dabei das Molekül Retinal um: So siehst du.',
    nutzen: 'Sehen, Fotosynthese, Kameras, Laser, Spektroskopie (welche Elemente stecken in einem Stern?).',
    echt: 'Die Sonne leuchtet am hellsten genau dort, wo unsere Atmosphäre durchsichtig ist. Kein Zufall: Unsere Augen haben sich daran angepasst.' },
  { id: 'uv', name: 'Ultraviolett', bis: 10e-9, farbe: '#b98cff', ionisierend: true,
    kurz: 'Jenseits von Violett. Ab etwa 10 eV reißt es Elektronen aus Atomen.',
    woher: 'Die Sonne, Schwarzlicht, Quecksilberdampflampen (254 nm), sehr heiße Sterne.',
    materie: 'UV-A regt Moleküle an (Fluoreszenz). UV-B verbindet benachbarte Bausteine der DNA falsch: Sonnenbrand. Kurzwelliges UV ionisiert Atome direkt: Photoeffekt.',
    nutzen: 'Desinfektion mit UV-C, Schwarzlicht, Vitamin D in der Haut (UV-B), Chipherstellung (13,5 nm).',
    echt: 'Die Ozonschicht in 20 bis 30 km Höhe schluckt fast das ganze UV-C und den Großteil des UV-B.' },
  { id: 'roentgen', name: 'Röntgenstrahlung', bis: 10e-12, farbe: '#7fd6ff', ionisierend: true,
    kurz: 'Tausende eV pro Photon. Geht durch Haut, aber kaum durch Knochen.',
    woher: 'Röntgenröhren: Elektronen werden abgebremst (Bremsstrahlung) oder schlagen innere Elektronen heraus (Kα-Linien). Im All: Millionen Grad heißes Gas um Schwarze Löcher.',
    materie: 'Sie reißen Elektronen aus den inneren Schalen. Schwere Atome wie Calcium in Knochen schlucken viel mehr als leichte wie Wasserstoff und Kohlenstoff: Darum werfen Knochen Schatten.',
    nutzen: 'Röntgenbild, CT, Gepäckkontrolle, Kristallstrukturen (Beugung am Kristallgitter).',
    echt: 'Ein Röntgen-Beugungsbild („Photo 51“, Rosalind Franklin) verriet 1953 die Doppelhelix der DNA.' },
  { id: 'gamma', name: 'Gammastrahlung', bis: LMIN, farbe: '#e8ff6b', ionisierend: true,
    kurz: 'Die energiereichsten Photonen. Sie kommen aus Atomkernen.',
    woher: 'Radioaktive Kerne (Co-60: 1,17 und 1,33 MeV), Teilchen und Antiteilchen, die zerstrahlen (511 keV), Gammablitze aus explodierenden Sternen.',
    materie: 'Sie stoßen Elektronen weg (Compton), werden ab 1,022 MeV im Feld eines Kerns zu Elektron und Positron (Paarbildung) und können Kerne anregen oder zerlegen (Riesenresonanz bei 10 bis 25 MeV).',
    nutzen: 'Strahlentherapie gegen Tumore, Sterilisieren von Lebensmitteln und Spritzen, PET-Scans (511 keV).',
    echt: 'Ein einziger Gammablitz aus dem All setzt in Sekunden mehr Energie frei als die Sonne in ihrem ganzen Leben.' },
];
const MARKEN = [
  [300, 'Mittelwelle'], [4.69, 'MRT 64 MHz'], [3, 'UKW 100 MHz'], [0.211, 'H-Linie 21 cm'], [0.122, 'Mikrowellenherd'], [1.9e-3, 'Urknall-Echo'],
  [15e-6, 'CO₂'], [9.4e-6, 'du'], [940e-9, 'Fernbedienung'], [656.3e-9, 'H-α'], [589e-9, 'Natrium'], [486.1e-9, 'H-β'], [405e-9, 'Violett'],
  [254e-9, 'UV-C'], [121.6e-9, 'Lyman-α'], [91.2e-9, 'H ionisiert'], [13.5e-9, 'Chip-UV'], [1.54e-10, 'Cu-Kα'], [2.43e-12, '511 keV'], [9.3e-13, 'Co-60'], [6.2e-14, '20 MeV'],
];
const VERGLEICH = [[1000, 'ein Dorf'], [100, 'ein Fußballfeld'], [10, 'ein Haus'], [1, 'ein Mensch'], [.1, 'ein Handy'], [.01, 'ein Fingernagel'], [1e-3, 'eine Ameise'], [1e-4, 'die Dicke eines Haares'],
  [1e-5, 'ein rotes Blutkörperchen'], [1e-6, 'ein Bakterium'], [1e-7, 'ein Virus'], [1e-8, 'ein Eiweißmolekül'], [1e-9, 'ein Zuckermolekül'], [1e-10, 'ein Atom'], [1e-11, 'ein Zehntel Atom'], [1e-12, 'ein Hundertstel Atom'], [1e-13, 'ein Tausendstel Atom'], [1e-14, 'ein Atomkern']];

const de = (v, n) => v.toLocaleString('de-DE', { maximumSignificantDigits: n || 3 });
function mitEinheit(v, einheiten) { for (const [f, e] of einheiten) if (v >= f * .9995) return de(v / f) + ' ' + e; const [f, e] = einheiten.at(-1); return de(v / f) + ' ' + e; }
const lambdaText = l => mitEinheit(l, [[1e3, 'km'], [1, 'm'], [1e-2, 'cm'], [1e-3, 'mm'], [1e-6, 'µm'], [1e-9, 'nm'], [1e-12, 'pm'], [1e-15, 'fm']]);
const fText = f => mitEinheit(f, [[1e18, 'EHz'], [1e15, 'PHz'], [1e12, 'THz'], [1e9, 'GHz'], [1e6, 'MHz'], [1e3, 'kHz'], [1, 'Hz']]);
const eText = e => mitEinheit(e, [[1e6, 'MeV'], [1e3, 'keV'], [1, 'eV'], [1e-3, 'meV'], [1e-6, 'µeV'], [1e-9, 'neV']]);
const bandVon = l => BAENDER.find(b => l >= b.bis) || BAENDER.at(-1);
// Durchlaessigkeit der Atmosphaere bis zum Boden (grobe Naeherung fuer die Anzeige)
function luft(l) {
  if (l > 30) return .08; if (l > .01) return 1; if (l > 1e-3) return .45; if (l > 30e-6) return .05;
  if (l > 8e-6 && l < 14e-6) return .8; if (l >= 5e-6) return .05; if (l > 3e-6 && l < 5e-6) return .55; if (l > 1e-6) return .45; if (l > 300e-9) return 1; return 0;
}
const posVon = l => (lg(LMAX) - lg(l)) / (lg(LMAX) - lg(LMIN)), lVon = p => Math.pow(10, lg(LMAX) - p * (lg(LMAX) - lg(LMIN)));
function wellenFarbe(l, a = 1) { const nm = l * 1e9; return nm >= 380 && nm <= 780 ? farbe(nm, a) : (b => { const h = b.farbe; const r = parseInt(h.slice(1, 3), 16), g = parseInt(h.slice(3, 5), 16), bb = parseInt(h.slice(5, 7), 16); return `rgba(${r},${g},${bb},${a})`; })(bandVon(l)); }

const S = { l: 500e-9, root: null, cw: null, cm: null, cr: null, lauf: false, ctx: null, band: null };
export function oeffneSpektrum(ctx) {
  S.ctx = ctx; if (!S.root) bauen();
  S.root.hidden = false; document.body.classList.add('im-spektrum'); setze(S.l, true);
  if (!S.lauf) { S.lauf = true; requestAnimationFrame(takt); }
}
export function schliesseSpektrum() { if (S.root) S.root.hidden = true; document.body.classList.remove('im-spektrum'); S.lauf = false; }

function bauen() {
  const r = S.root = document.createElement('section'); r.className = 'spektrum'; r.setAttribute('aria-label', 'Elektromagnetisches Spektrum');
  r.innerHTML = `<div class="sp-kopf"><small class="sp-nr"></small><h1 class="sp-name"></h1><p class="sp-kurz"></p>
      <dl class="sp-werte"><div><dt>Wellenlänge</dt><dd data-w="l"></dd></div><div><dt>Frequenz</dt><dd data-w="f"></dd></div><div><dt>Energie je Photon</dt><dd data-w="e"></dd></div></dl></div>
    <div class="sp-welle"><canvas></canvas><p class="sp-vergleich"></p></div>
    <aside class="sp-karte"><div class="sp-tag"></div><h3>Was macht es mit Materie?</h3><canvas class="sp-anim"></canvas><small class="sp-schema">Schema, nicht maßstäblich</small><p data-t="materie"></p>
      <h4>Woher kommt es?</h4><p data-t="woher"></p><h4>Wofür nutzen wir es?</h4><p data-t="nutzen"></p><p class="sp-echt"><b>In echt:</b> <span data-t="echt"></span></p><div class="sp-knoepfe"></div></aside>
    ${PLANCK_HTML}
    <div class="sp-leiste"><canvas class="sp-regler" tabindex="0" role="slider" aria-label="Wellenlänge"></canvas><div class="sp-chips"></div></div>`;
  document.body.append(r);
  S.cw = r.querySelector('.sp-welle canvas'); S.cm = r.querySelector('.sp-anim'); S.cr = r.querySelector('.sp-regler');
  const chips = r.querySelector('.sp-chips');
  BAENDER.forEach((b, i) => { const k = document.createElement('button'); k.textContent = b.name; k.style.setProperty('--c', b.farbe); k.onclick = () => gleite(Math.sqrt(b.bis * (i ? BAENDER[i - 1].bis : LMAX)) * (b.id === 'sichtbar' ? 1.03 : 1)); chips.append(k); });
  planckBauen(r, chips);
  // Regler ziehen
  let zieh = false;
  const nimm = e => { const rr = S.cr.getBoundingClientRect(); setze(lVon(Math.min(1, Math.max(0, (e.clientX - rr.left - 14) / (rr.width - 28))))); };
  S.cr.addEventListener('pointerdown', e => { zieh = true; S.cr.setPointerCapture(e.pointerId); const m = markeBei(e); if (m) gleite(m[0]); else nimm(e); });
  S.cr.addEventListener('pointermove', e => { if (zieh) nimm(e); });
  S.cr.addEventListener('pointerup', () => zieh = false);
  S.cr.addEventListener('keydown', e => { const p = posVon(S.l), d = e.shiftKey ? .002 : .01; if (e.key === 'ArrowRight') setze(lVon(Math.min(1, p + d))); if (e.key === 'ArrowLeft') setze(lVon(Math.max(0, p - d))); });
  addEventListener('resize', () => { if (!r.hidden) setze(S.l, true); });
}
function markeBei(e) { const rr = S.cr.getBoundingClientRect(), x = e.clientX - rr.left, y = e.clientY - rr.top; if (y > 26) return null; return MARKEN.find(m => Math.abs(14 + posVon(m[0]) * (rr.width - 28) - x) < 6); }
let gleitZiel = null;
function gleite(l) { if (ruhig) return setze(l); gleitZiel = { von: posVon(S.l), nach: posVon(l), t0: performance.now() }; }

function setze(l, erzwingen) {
  S.l = Math.min(LMAX, Math.max(LMIN, l)); const b = bandVon(S.l), r = S.root, e = HC / S.l;
  S.cr.setAttribute('aria-valuenow', Math.round(posVon(S.l) * 1000) / 10); S.cr.setAttribute('aria-valuemin', 0); S.cr.setAttribute('aria-valuemax', 100); S.cr.setAttribute('aria-valuetext', lambdaText(S.l) + ', ' + b.name);
  r.querySelector('[data-w="l"]').textContent = lambdaText(S.l); r.querySelector('[data-w="f"]').textContent = fText(C / S.l); r.querySelector('[data-w="e"]').textContent = eText(e);
  const vg = VERGLEICH.reduce((a, v) => Math.abs(lg(v[0]) - lg(S.l)) < Math.abs(lg(a[0]) - lg(S.l)) ? v : a);
  r.querySelector('.sp-vergleich').innerHTML = `Eine Welle ist ungefähr so lang wie <b>${vg[1]}</b>.`;
  r.style.setProperty('--band', b.id === 'sichtbar' ? farbe(Math.min(750, Math.max(390, S.l * 1e9))) : b.farbe);
  if (b !== S.band || erzwingen) {
    S.band = b; const i = BAENDER.indexOf(b);
    r.querySelector('.sp-nr').textContent = String(i + 1).padStart(2, '0') + ' / 07';
    const n = r.querySelector('.sp-name'); n.textContent = b.name; n.classList.remove('neu'); void n.offsetWidth; n.classList.add('neu');
    r.querySelector('.sp-kurz').textContent = b.kurz;
    for (const k of ['materie', 'woher', 'nutzen', 'echt']) r.querySelector(`[data-t="${k}"]`).textContent = b[k];
    S.root.querySelectorAll('.sp-chips button:not(.sp-pl-chip)').forEach((k, j) => k.classList.toggle('an', j === i));
  }
  const ion = b.ionisierend && e >= 10; // erst ab etwa 10 eV (unter ca. 124 nm) werden Atome ionisiert
  if (r.dataset.ion !== String(ion)) { r.dataset.ion = ion; r.querySelector('.sp-tag').innerHTML = ion ? '<span class="warn">ionisierend</span> kann Atome zerlegen und Erbgut schädigen' : '<span>nicht ionisierend</span> zu schwach, um Elektronen aus Atomen zu reißen'; }
  knoepfe(); if (P.offen) planckZeichnen();
}
function knoepfe() {
  const k = S.root.querySelector('.sp-knoepfe'), e = HC / S.l, nm = S.l * 1e9, c = S.ctx, liste = [];
  if (e < 1e5) liste.push(['Auf ein Wasserstoffatom schießen', () => c.photonVersuch(e * 1e-6, 'h')]);
  if (e >= 1e5) liste.push(['Auf Kohlenstoffkerne schießen', () => c.photonVersuch(e * 1e-6, 'c')]);
  if (nm >= 250 && nm <= 1000) liste.push(['Im Light Lab auf eine Fotozelle', () => c.laborLaser(nm)]);
  const sig = liste.map(x => x[0]).join('|'); if (k.dataset.sig === sig) { k.querySelectorAll('button').forEach((b, i) => b.onclick = liste[i][1]); return; }
  k.dataset.sig = sig; k.innerHTML = ''; for (const [t, f] of liste) { const b = document.createElement('button'); b.className = 'klein akz'; b.textContent = t + ' →'; b.onclick = f; k.append(b); }
}

// ---------- Zeichnen ----------
function leinwand(c) { const d = Math.min(devicePixelRatio || 1, 2), w = c.clientWidth, h = c.clientHeight; if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) { c.width = Math.round(w * d); c.height = Math.round(h * d); } const g = c.getContext('2d'); g.setTransform(d, 0, 0, d, 0, 0); g.clearRect(0, 0, w, h); return [g, w, h]; }
function takt(t) {
  if (!S.lauf) return;
  try {
    if (gleitZiel) { const k = Math.min(1, (t - gleitZiel.t0) / 700), e = 1 - Math.pow(1 - k, 3); setze(lVon(gleitZiel.von + (gleitZiel.nach - gleitZiel.von) * e)); if (k >= 1) gleitZiel = null; }
    if (P.gleit) { const k = Math.min(1, (t - P.gleit.t0) / 650), e = 1 - Math.pow(1 - k, 3); setzeT(Math.pow(10, P.gleit.von + (P.gleit.nach - P.gleit.von) * e)); if (k >= 1) P.gleit = null; }
    welle(t); regler(); materie(ruhig ? 1600 : t);
  } catch (err) { console.error(err); }
  requestAnimationFrame(takt);
}
function welle(t) {
  const [g, w, h] = leinwand(S.cw), p = posVon(S.l), zyklen = 1.15 * Math.pow(10, p * 2.05), amp = h * .32, ph = ruhig ? 0 : t * .0018;
  const col = wellenFarbe(S.l), sicht = S.l >= 380e-9 && S.l <= 780e-9;
  g.globalCompositeOperation = 'lighter';
  for (const [lw, a] of [[14, .08], [6, .18], [2.2, 1]]) {
    g.strokeStyle = wellenFarbe(S.l, a); g.lineWidth = lw; g.lineJoin = 'round'; g.beginPath();
    const schritt = Math.max(.5, Math.min(3, w / zyklen / 14));
    for (let x = 0; x <= w; x += schritt) { const y = h / 2 + amp * Math.sin((x / w * zyklen - ph) * 2 * Math.PI) * Math.min(1, x / 60, (w - x) / 60); x ? g.lineTo(x, y) : g.moveTo(x, y); }
    g.stroke();
  }
  g.globalCompositeOperation = 'source-over';
  if (zyklen < 40) { // eine Wellenlaenge markieren
    const lpx = w / zyklen, x0 = w * .5 - lpx / 2 + ((ph % 1) * lpx), y = h / 2 + amp + 16;
    g.strokeStyle = 'rgba(246,241,231,.6)'; g.lineWidth = 1.2; g.beginPath(); g.moveTo(x0, y - 5); g.lineTo(x0, y + 5); g.moveTo(x0, y); g.lineTo(x0 + lpx, y); g.moveTo(x0 + lpx, y - 5); g.lineTo(x0 + lpx, y + 5); g.stroke();
    g.fillStyle = 'rgba(246,241,231,.75)'; g.font = '600 12px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'center'; g.fillText('λ = ' + lambdaText(S.l), x0 + lpx / 2, y + 18);
  }
  if (!sicht) { g.fillStyle = 'rgba(169,168,214,.7)'; g.font = '12px "Segoe UI",sans-serif'; g.textAlign = 'right'; g.fillText('unsichtbar: Farbe nur zur Darstellung', w - 4, h - 6); }
}
function regler() {
  const [g, w, h] = leinwand(S.cr), x0 = 14, bw = w - 28, yb = 34, bh = 22;
  // Baender
  let von = 0;
  for (const b of BAENDER) {
    const bis = Math.min(1, posVon(b.bis)), xa = x0 + von * bw, xe = x0 + bis * bw;
    if (b.id === 'sichtbar') { const gr = g.createLinearGradient(xa, 0, xe, 0); for (let k = 0; k <= 10; k++) gr.addColorStop(k / 10, farbe(780 - k * 40)); g.fillStyle = gr; }
    else { g.fillStyle = b.farbe; g.globalAlpha = .55; }
    g.fillRect(xa, yb, Math.max(2, xe - xa), bh); g.globalAlpha = 1;
    if (xe - xa > 50) { g.fillStyle = '#0b0c26'; g.font = '700 11px "Bahnschrift","Segoe UI",sans-serif'; g.textAlign = 'center'; g.fillText(b.name, (xa + xe) / 2, yb + 15); }
    von = bis;
  }
  // Luft-Fenster
  for (let x = 0; x < bw; x += 2) { const a = luft(lVon(x / bw)); g.fillStyle = `rgba(62,230,193,${.12 + .7 * a})`; g.fillRect(x0 + x, yb + bh + 5, 2, 4 * a + 1); }
  g.fillStyle = '#5d5f9a'; g.font = '10px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'left'; g.fillText('↑ türkis: kommt durch die Luft bis zum Boden', x0, yb + bh + 24);
  // Zehnerpotenzen
  g.textAlign = 'center'; g.fillStyle = '#5d5f9a';
  for (let e = 3; e >= -14; e -= 1) { const x = x0 + posVon(Math.pow(10, e)) * bw; g.fillRect(x, yb + bh, 1, 4); if (e % 3 === 0) g.fillText(lambdaText(Math.pow(10, e)), x, yb + bh + 38); }
  // Marken
  for (const [l, n] of MARKEN) { const x = x0 + posVon(l) * bw; g.fillStyle = 'rgba(246,241,231,.55)'; g.beginPath(); g.arc(x, 20, 2.4, 0, 7); g.fill(); }
  const nah = MARKEN.find(m => Math.abs(lg(m[0]) - lg(S.l)) < .03); if (nah) { const x = x0 + posVon(nah[0]) * bw; g.fillStyle = '#fff4b8'; g.font = '600 11px "Segoe UI",sans-serif'; g.fillText(nah[1], Math.min(w - 40, Math.max(40, x)), 12); }
  // Griff
  const xg = x0 + posVon(S.l) * bw; g.fillStyle = '#f6f1e7'; g.fillRect(xg - 1.5, yb - 8, 3, bh + 16); g.beginPath(); g.arc(xg, yb - 8, 6, 0, 7); g.fill();
  g.strokeStyle = wellenFarbe(S.l); g.lineWidth = 3; g.beginPath(); g.arc(xg, yb - 8, 9, 0, 7); g.stroke();
}
// ---------- Wirkung auf Materie (Schema) ----------
function materie(t) {
  const [g, w, h] = leinwand(S.cm), id = S.band.id, z = (t / 3200) % 1, cx = w * .58, cy = h * .52, col = wellenFarbe(S.l);
  const paket = (x, y, a = 1) => { g.strokeStyle = wellenFarbe(S.l, a); g.lineWidth = 2.2; g.beginPath(); for (let i = -14; i <= 14; i++) { const u = i / 14, px = x + u * 22, py = y + Math.sin(u * 10) * 7 * Math.exp(-u * u * 3); i === -14 ? g.moveTo(px, py) : g.lineTo(px, py); } g.stroke(); schein(g, x, y, 16, col, .12 * a); };
  const atom = (x, y, rk, schalen, el, aussen) => { kugel(g, x, y, rk, F.proton[0], F.proton[1]); schalen.forEach((r, i) => { g.strokeStyle = 'rgba(255,210,63,.3)'; g.lineWidth = 1.2; g.beginPath(); g.arc(x, y, r, 0, 7); g.stroke(); }); return el; };
  const elek = (x, y) => kugel(g, x, y, 4.5, F.elektron[0], F.elektron[1]);
  if (id === 'radio') { // Antenne: Elektronen schwappen im Takt der Welle
    const s = Math.sin(t * .004); g.fillStyle = '#8b90c8'; g.fillRect(cx - 3, cy - 70, 6, 140);
    for (let i = 0; i < 9; i++) elek(cx, cy - 60 + i * 15 + s * 9);
    g.strokeStyle = col; g.lineWidth = 2; for (let k = 0; k < 3; k++) { const r = ((t * .05 + k * 40) % 120) + 10; g.globalAlpha = 1 - r / 130; g.beginPath(); g.arc(cx - 160, cy, r, -.5, .5); g.stroke(); } g.globalAlpha = 1;
    pfeilText(g, cx + 40, cy - 40, 'Elektronen schwingen mit → Wechselstrom');
  } else if (id === 'mikro') { // Wassermolekuele drehen hin und her
    const s = Math.sin(t * .006) * .9;
    for (const [x, y, p] of [[cx - 80, cy - 30, 0], [cx, cy + 25, 1.3], [cx + 80, cy - 20, 2.1], [cx - 30, cy - 75, .6], [cx + 60, cy + 70, 2.8]]) {
      g.save(); g.translate(x, y); g.rotate(s + p * .2); kugel(g, 0, 0, 12, '#ff6b6b', '#c93b3b', 'O'); kugel(g, -11, 10, 7, '#f6f1e7', '#b9b4c8'); kugel(g, 11, 10, 7, '#f6f1e7', '#b9b4c8'); g.restore();
    }
    pfeilText(g, cx - 140, cy + 92, 'Dipole drehen sich im Feld → Reibung → Wärme');
  } else if (id === 'ir') { // CO2 schwingt
    const s = Math.sin(t * .012), b = Math.sin(t * .008);
    schein(g, cx, cy, 90, '#ff5a5f', .12 + .05 * s);
    kugel(g, cx, cy + b * 6, 13, '#4b4f6e', '#2a2d45', 'C'); kugel(g, cx - 36 - s * 6, cy - b * 4, 12, '#ff6b6b', '#c93b3b', 'O'); kugel(g, cx + 36 + s * 6, cy - b * 4, 12, '#ff6b6b', '#c93b3b', 'O');
    paket(cx - 120 + (z * 90), cy - 40, 1 - z);
    pfeilText(g, cx - 130, cy + 70, 'CO₂ federt und biegt sich: Wärme wird festgehalten');
  } else if (id === 'sichtbar' || id === 'uv') { // Elektron springt hoch (oder fliegt weg)
    atom(cx, cy, 10, [30, 58], 1);
    const ion = id === 'uv' && HC / S.l > 13.6;
    if (z < .35) { elek(cx + 30 * Math.cos(t * .004), cy + 30 * Math.sin(t * .004)); paket(cx - 150 + z / .35 * 120, cy, 1); }
    else if (ion) { const k = (z - .35) / .65; elek(cx + 30 + k * 150, cy - k * 90); g.fillStyle = '#fff'; g.font = '700 14px Bahnschrift,sans-serif'; g.fillText('+', cx - 4, cy + 5); pfeilText(g, cx - 140, cy + 92, 'Photoeffekt: Das Elektron wird herausgerissen (Ion)'); }
    else if (z < .7) { const a = t * .003; elek(cx + 58 * Math.cos(a), cy + 58 * Math.sin(a)); schein(g, cx, cy, 70, col, .1); pfeilText(g, cx - 140, cy + 92, 'Elektron springt auf eine höhere Stufe'); }
    else { const k = (z - .7) / .3; elek(cx + 30 * Math.cos(t * .004), cy + 30 * Math.sin(t * .004)); paket(cx + 40 + k * 130, cy - 20 - k * 40, 1 - k * .5); pfeilText(g, cx - 140, cy + 92, 'und fällt zurück: Licht derselben Farbe'); }
  } else if (id === 'roentgen') { // inneres Elektron wird herausgeschlagen
    atom(cx, cy, 13, [24, 44, 64], 1);
    for (let i = 0; i < 6; i++) elek(cx + 64 * Math.cos(i + t * .001), cy + 64 * Math.sin(i + t * .001));
    if (z < .3) { elek(cx + 24, cy); paket(cx - 150 + z / .3 * 140, cy, 1); }
    else { const k = (z - .3) / .7; elek(cx + 24 + k * 160, cy + k * 60); if (k > .3) { const q = (k - .3) / .7; elek(cx + 64 - q * 40, cy); paket(cx + 30 + q * 120, cy - 30 - q * 50, 1 - q * .4); } }
    pfeilText(g, cx - 140, cy + 92, 'Innere Schale getroffen; ein äußeres Elektron rückt nach');
  } else { // Gamma: Paarbildung am Kern
    const im = kernBild(6, 6, 22); g.drawImage(im, cx - im.halb, cy - im.halb);
    if (z < .35) paket(cx - 150 + z / .35 * 130, cy + 30, 1);
    else { const k = (z - .35) / .65; elek(cx + 10 + k * 150, cy + 30 + k * 70); kugel(g, cx + 10 + k * 150, cy + 30 - k * 70, 4.5, F.elektron[0], F.elektron[1], '+', '#d6293a'); schein(g, cx, cy + 30, 40, '#fff4b8', .3 * (1 - k)); pfeilText(g, cx - 140, cy + 92, 'Photon wird zu Elektron und Positron (ab 1,022 MeV)'); }
  }
}
function pfeilText(g, x, y, t) { g.fillStyle = 'rgba(246,241,231,.85)'; g.font = '600 12px "Segoe UI",sans-serif'; g.textAlign = 'left'; g.fillText(t, Math.max(6, x), y); }

// ---------- Alles leuchtet: Waermestrahlung (Schwarzer Strahler) ----------
// Planck: B_lambda(T) = 2hc^2/lambda^5 / (exp(hc/(lambda k T)) - 1)   [W/(m^2 sr m)]
// Konstanten: h, k exakt seit SI 2019 (CODATA 2018, NIST); Wien-b und sigma: CODATA 2018 (NIST).
const H = 6.62607015e-34, KB = 1.380649e-23;  // J s, J/K
const WIEN_B = 2.897771955e-3;                 // m K, Wiensche Verschiebungskonstante
const SIGMA = 5.670374419e-8;                  // W/(m^2 K^4), Stefan-Boltzmann-Konstante
const TMIN = 2.7, TMAX = 30000, XL0 = 3e-2, XL1 = 1e-8; // Temperaturbereich; Kurven-Achse 3 cm ... 10 nm (lange Wellen links wie beim Regler)
const T_MARKEN = [
  [2.725, 'Urknall-Echo', 'kosmische Hintergrundstrahlung'],   // 2,72548 K (Fixsen 2009, COBE/FIRAS)
  [310, 'Mensch', 'Körper, 37 °C'],                              // Koerperkerntemperatur 310 K
  [2700, 'Glühbirne', 'Glühwendel aus Wolfram'],                 // typische Wendeltemperatur ~2700 K (Herstellerangaben, ca.)
  [5772, 'Sonne', 'Sonnenoberfläche'],                           // effektive Temperatur 5772 K (IAU 2015, Resolution B3)
  [12000, 'Rigel', 'heißer blauer Überriese'],                   // 12 000 ± 200 K (Przybilla et al. 2006, A&A 445, 1099)
];
const P = { T: 5772, offen: false, log: false, root: null, ck: null, cr: null, gleit: null, spur: null, peak: null, hover: false, cache: new Map() };
const PLANCK_HTML = `<section class="sp-planck" hidden aria-label="Wärmestrahlung: der Schwarze Strahler">
      <header class="sp-pl-kopf"><small class="sp-nr">Wärmestrahlung · Schwarzer Strahler</small><h2>Alles <em>leuchtet.</em></h2>
        <p>Jeder Körper sendet Strahlung aus, nur weil er warm ist. Welche Wellenlängen, bestimmt allein seine Temperatur.</p>
        <button class="sp-pl-zu" aria-label="Wärmestrahlung schließen">×</button></header>
      <div class="sp-pl-glut"><div class="sp-pl-scheibe" aria-hidden="true"><i></i></div><div><b class="sp-pl-t"></b><small class="sp-pl-c"></small></div>
        <p class="sp-pl-satz" aria-live="polite"></p><small class="sp-pl-modell">Modell: Glühfarbe aus der Kurve über die CIE-1931-Farbabgleichsfunktionen (Näherung nach Wyman/Sloan/Shirley 2013), umgerechnet in sRGB; Helligkeit stark gestaucht.</small></div>
      <div class="sp-pl-bild"><canvas class="sp-pl-kurve" role="img"></canvas>
        <div class="sp-pl-tasten"><button class="sp-pl-log" aria-pressed="false">y-Achse: linear</button><button class="sp-pl-hin">λ<sub>max</sub> auf den Regler ↓</button></div></div>
      <dl class="sp-pl-werte"><div><dt>Maximum (Wien)</dt><dd data-p="l"></dd><small>λ<sub>max</sub> = b / T</small></div><div><dt>Gesamtleistung je m²</dt><dd data-p="m"></dd><small>M = σ · T⁴ (Stefan-Boltzmann)</small></div><div><dt>davon sichtbar</dt><dd data-p="s"></dd><small>Anteil 380–780 nm</small></div></dl>
      <div class="sp-pl-regel"><canvas class="sp-pl-regler" tabindex="0" role="slider" aria-label="Temperatur des Strahlers"></canvas><div class="sp-pl-marken"></div></div>
    </section>`;

function planck(l, T) { const x = H * C / (l * KB * T); if (x > 700) return 0; return 2 * H * C * C / Math.pow(l, 5) / Math.expm1(x); }
const lambdaMax = T => WIEN_B / T;
// CIE 1931 2°-Farbabgleichsfunktionen, analytische Naeherung (Wyman, Sloan, Shirley 2013, JCGT 2(2)), lambda in nm
function cmf(nm) {
  const g = (x, m, a, b) => { const t = (x - m) / (x < m ? a : b); return Math.exp(-.5 * t * t); };
  return [1.056 * g(nm, 599.8, 37.9, 31) + .362 * g(nm, 442, 16, 26.7) - .065 * g(nm, 501.1, 20.4, 26.2),
    .821 * g(nm, 568.8, 46.9, 40.5) + .286 * g(nm, 530.9, 16.3, 31.1),
    1.217 * g(nm, 437, 11.8, 36) + .681 * g(nm, 459, 26, 13.8)];
}
// Glühfarbe (Modell): Spektrum -> XYZ -> lineares sRGB (IEC 61966-2-1) -> auf hellsten Kanal normiert -> Gamma
function glut(T) {
  const k = Math.round(T * 10); if (P.cache.has(k)) return P.cache.get(k);
  let X = 0, Y = 0, Z = 0;
  for (let nm = 360; nm <= 830; nm += 2) { const b = planck(nm * 1e-9, T), [x, y, z] = cmf(nm); X += b * x; Y += b * y; Z += b * z; }
  const lin = [3.2406 * X - 1.5372 * Y - .4986 * Z, -.9689 * X + 1.8758 * Y + .0415 * Z, .0557 * X - .204 * Y + 1.057 * Z].map(v => Math.max(0, v));
  const m = Math.max(...lin) || 1, rgb = lin.map(v => { v /= m; return Math.round(255 * (v <= .0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - .055)); });
  // Helligkeit (Darstellungstrick): log der Leuchtdichte, 0 bei ~700 K (noch dunkel), 1 ab ~1900 K
  const r = { rgb, Y, hell: Math.min(1, Math.max(0, (lg(Math.max(Y, 1e-300)) - P.y0) / (P.y1 - P.y0))) };
  if (P.cache.size > 4000) P.cache.clear(); P.cache.set(k, r); return r;
}
function sichtbarAnteil(T) { let s = 0; for (let nm = 380; nm < 780; nm += 2) s += planck((nm + 1) * 1e-9, T) * 2e-9; return Math.PI * s / (SIGMA * T ** 4); }
const hoch = e => String(e).replace(/[-0-9]/g, c => '⁻⁰¹²³⁴⁵⁶⁷⁸⁹'['-0123456789'.indexOf(c)]);
function sci(v, n = 2) { if (!v) return '0'; let e = Math.floor(lg(v)); if (e >= -2 && e < 4) return de(v, n + 1); let m = +(v / Math.pow(10, e)).toPrecision(n); if (m >= 10) { m /= 10; e++; } return de(m, n) + ' · 10' + hoch(e); }
const mText = v => mitEinheit(v, [[1e9, 'GW/m²'], [1e6, 'MW/m²'], [1e3, 'kW/m²'], [1, 'W/m²'], [1e-3, 'mW/m²'], [1e-6, 'µW/m²']]);
const tPos = T => (lg(T) - lg(TMIN)) / (lg(TMAX) - lg(TMIN)), tVon = p => Math.pow(10, lg(TMIN) + p * (lg(TMAX) - lg(TMIN)));
const markeT = T => T_MARKEN.find(m => Math.abs(lg(m[0]) - lg(T)) < .012);

function planckBauen(r, chips) {
  P.y0 = 0; P.y1 = 1; P.y0 = lg(glut(700).Y); P.y1 = lg(glut(1900).Y); P.cache.clear();
  P.root = r.querySelector('.sp-planck'); P.ck = P.root.querySelector('.sp-pl-kurve'); P.cr = P.root.querySelector('.sp-pl-regler');
  const auf = document.createElement('button'); auf.className = 'sp-pl-chip'; auf.textContent = 'Wärmestrahlung'; auf.setAttribute('aria-expanded', 'false'); auf.style.setProperty('--c', '#ff8a3d');
  auf.onclick = () => planckOffen(!P.offen); chips.append(auf); P.auf = auf;
  P.root.querySelector('.sp-pl-zu').onclick = () => { planckOffen(false); auf.focus(); };
  P.root.addEventListener('keydown', e => { if (e.key === 'Escape') { e.stopPropagation(); planckOffen(false); auf.focus(); } });
  const lb = P.root.querySelector('.sp-pl-log'); lb.onclick = () => { P.log = !P.log; lb.setAttribute('aria-pressed', P.log); lb.textContent = 'y-Achse: ' + (P.log ? 'logarithmisch' : 'linear'); planckZeichnen(); };
  P.root.querySelector('.sp-pl-hin').onclick = () => zuRegler(lambdaMax(P.T));
  const mk = P.root.querySelector('.sp-pl-marken');
  for (const [T, n] of T_MARKEN) { const b = document.createElement('button'); b.innerHTML = `${n} <span>${de(T, 4)} K</span>`; b.onclick = () => gleiteT(T); mk.append(b); }
  // Temperatur-Regler
  let zieh = false;
  const nimm = e => { const rr = P.cr.getBoundingClientRect(); setzeT(tVon(Math.min(1, Math.max(0, (e.clientX - rr.left - 16) / (rr.width - 32))))); };
  const markeAn = e => { const rr = P.cr.getBoundingClientRect(), x = e.clientX - rr.left; return T_MARKEN.find(m => Math.abs(16 + tPos(m[0]) * (rr.width - 32) - x) < 7 && Math.abs(16 + tPos(P.T) * (rr.width - 32) - x) > 10); };
  P.cr.addEventListener('pointerdown', e => { zieh = true; P.cr.setPointerCapture(e.pointerId); const m = markeAn(e); if (m) gleiteT(m[0]); else nimm(e); });
  P.cr.addEventListener('pointermove', e => { if (zieh) nimm(e); });
  P.cr.addEventListener('pointerup', () => zieh = false); P.cr.addEventListener('pointercancel', () => zieh = false);
  P.cr.addEventListener('keydown', e => {
    const p = tPos(P.T), d = { ArrowRight: .01, ArrowUp: .01, ArrowLeft: -.01, ArrowDown: -.01, PageUp: .1, PageDown: -.1 }[e.key];
    if (d !== undefined) { e.preventDefault(); setzeT(tVon(Math.min(1, Math.max(0, p + d * (e.shiftKey ? .2 : 1))))); }
    if (e.key === 'Home') { e.preventDefault(); setzeT(TMIN); } if (e.key === 'End') { e.preventDefault(); setzeT(TMAX); }
  });
  // Klick auf das Maximum setzt den Wellenlaengen-Regler
  const amPeak = e => { if (!P.peak) return false; const rr = P.ck.getBoundingClientRect(), x = e.clientX - rr.left, y = e.clientY - rr.top; const k = P.wien && P.wien.hinweis ? P.wien.kasten : null; return Math.hypot(x - P.peak[0], y - P.peak[1]) < 24 || (Math.abs(x - P.peak[0]) < 12 && y > P.peak[1]) || (k && x > k[0] - 4 && x < k[2] + 4 && y > k[1] - 4 && y < k[3] + 4); }; // auch die Beschriftung mit Hinweis ist antippbar
  P.ck.addEventListener('pointermove', e => { const h = amPeak(e); if (h !== P.hover) { P.hover = h; P.ck.style.cursor = h ? 'pointer' : ''; planckKurve(); } });
  P.ck.addEventListener('pointerleave', () => { if (P.hover) { P.hover = false; planckKurve(); } });
  P.ck.addEventListener('click', e => { if (amPeak(e)) zuRegler(lambdaMax(P.T)); });
  // nur zum Testen (Pruefkriterium Wien/Stefan-Boltzmann)
  window.atomwerkPlanck = { setzeT, planck, glut, sichtbarAnteil, lambdaMax, maxNumerisch: T => { let a = lg(1e-9), b = lg(1); for (let i = 0; i < 200; i++) { const m1 = a + (b - a) * .382, m2 = a + (b - a) * .618; if (planck(10 ** m1, T) < planck(10 ** m2, T)) a = m1; else b = m2; } return 10 ** ((a + b) / 2); }, P };
}
function planckOffen(an) {
  P.offen = an; P.root.hidden = !an; P.auf.classList.toggle('an', an); P.auf.setAttribute('aria-expanded', an);
  S.root.classList.toggle('sp-mit-planck', an); if (an) { setzeT(P.T); P.cr.focus({ preventScroll: true }); }
}
// Gleiten braucht rAF; laeuft der nicht (Hintergrund-Tab), wird nach kurzer Zeit hart gesetzt
const zuRegler = l => { gleite(l); setTimeout(() => { if (gleitZiel && gleitZiel.nach === posVon(l)) { gleitZiel = null; setze(l); } }, 900); };
function gleiteT(T) { if (ruhig || !S.lauf) return setzeT(T); P.gleit = { von: lg(P.T), nach: lg(T), t0: performance.now() }; setTimeout(() => { if (P.gleit && P.gleit.nach === lg(T)) { P.gleit = null; setzeT(T); } }, 900); }
function setzeT(T) {
  P.T = Math.min(TMAX, Math.max(TMIN, T)); const T0 = P.T, gl = glut(T0), lm = lambdaMax(T0), m = markeT(T0), q = P.root;
  q.style.setProperty('--glut', `rgb(${gl.rgb})`); q.style.setProperty('--hell', gl.hell.toFixed(3));
  q.querySelector('.sp-pl-t').innerHTML = `${de(T0, T0 < 10 ? 3 : 4)}<span> K</span>`;
  q.querySelector('.sp-pl-c').textContent = (m ? m[1] + ' · ' + m[2] + ' · ' : '') + de(T0 - 273.15, 4) + '\u00a0°C';
  q.querySelector('[data-p="l"]').textContent = lambdaText(lm);
  q.querySelector('[data-p="m"]').textContent = mText(SIGMA * T0 ** 4);
  const s = sichtbarAnteil(T0) * 100; q.querySelector('[data-p="s"]').textContent = s >= .01 ? de(s, 3) + ' %' : s > 0 ? '≈ ' + sci(s) + ' %' : 'praktisch 0 %';
  // Grenzen aus Wien und den Bandgrenzen: Mikrowellen ab 1 mm (T < 2,9 K), sichtbar 780...380 nm (3715...7626 K)
  const satz = lm >= 1e-3 ? 'Maximum bei Mikrowellen. So schwach leuchtet das ganze Weltall: das Nachglühen des Urknalls.'
    : T0 < 100 ? 'Eiskalt: Das Maximum liegt im fernen Infrarot. Messen lässt sich das nur mit gekühlten Detektoren, etwa in Weltraumteleskopen.'
      : T0 < 600 ? 'Für unsere Augen dunkel. Es strahlt im Infrarot, das sieht nur eine Wärmebildkamera.'
        : T0 < 1000 ? 'Gerade eben sichtbar: dunkle Rotglut (ab etwa 800 K). Fast alles geht noch als Infrarot weg.'
          : lm > 780e-9 ? 'Glut von Rot bis Gelbweiß. Der größte Teil ist trotzdem unsichtbares Infrarot, darum wird eine Glühbirne so heiß.'
            : lm >= 380e-9 ? 'Das Maximum liegt im Sichtbaren. Weil alle Farben breit gemischt sind, wirkt das Licht weiß.'
            : 'Blauweiß: Das Maximum ist ins Ultraviolett gewandert.';
  const sz = q.querySelector('.sp-pl-satz'); if (sz.textContent !== satz) sz.textContent = satz;
  P.cr.setAttribute('aria-valuemin', TMIN); P.cr.setAttribute('aria-valuemax', TMAX); P.cr.setAttribute('aria-valuenow', Math.round(T0 * 100) / 100);
  P.cr.setAttribute('aria-valuetext', `${de(T0, 4)} Kelvin${m ? ', ' + m[1] : ''}, Maximum bei ${lambdaText(lm)}, ${mText(SIGMA * T0 ** 4)}`);
  planckZeichnen();
}
function planckZeichnen() { if (!P.offen) return; planckKurve(); tRegler(); }
const xVon = (l, x0, bw) => x0 + (lg(XL0) - lg(l)) / (lg(XL0) - lg(XL1)) * bw;
// Beschriftungen ohne Ueberlappung (Darstellungstrick, keine Physik): Kaesten [x0, y0, x1, y1] in CSS-Pixeln
const ueber = (a, b, p = 0) => a[0] - p < b[2] && b[0] - p < a[2] && a[1] - p < b[3] && b[1] - p < a[3];
const zeilenKasten = (g, t, x, y, align) => { const m = g.measureText(t), w = m.width, l = align === 'right' ? x - w : align === 'center' ? x - w / 2 : x; return [l, y - (m.actualBoundingBoxAscent || 9), l + w, y + (m.actualBoundingBoxDescent || 3)]; };
const WIEN_FONT = ['700 13px "Cascadia Mono",Consolas,monospace', '10.5px "Cascadia Mono",Consolas,monospace'], WIEN_AB = [0, 15, 29, 43]; // Zeilenabstand der Wien-Beschriftung (Grundlinien ab Kastenoberkante + 10 px)
function planckKurve() {
  const [g, w, h] = leinwand(P.ck), T = P.T, gl = glut(T), lm = lambdaMax(T), x0 = 12, bw = w - 24, top = 34, unten = h - 40, ch = unten - top;
  const proNm = b => b * 1e-9, bmax = proNm(planck(lm, T)), YL0 = -16, YL1 = 9; // log-Achse 10^-16 ... 10^9 W/(m^2 sr nm)
  const yVon = b => P.log ? unten - (Math.max(YL0, lg(Math.max(b, 1e-300))) - YL0) / (YL1 - YL0) * ch : unten - b / (bmax * 1.12) * ch;
  const kurve = (TT, n = 300) => { const pts = []; for (let i = 0; i <= n; i++) { const l = Math.pow(10, lg(XL0) + (lg(XL1) - lg(XL0)) * i / n); pts.push([x0 + i / n * bw, yVon(proNm(planck(l, TT)))]); } return pts; };
  const pfad = pts => { g.beginPath(); pts.forEach(([x, y], i) => i ? g.lineTo(x, y) : g.moveTo(x, y)); };
  const pts = kurve(T), N = pts.length - 1, dx = bw / N;
  // Trifft ein Kasten die aktuelle Kurve (Leuchtlinie, Abstand p)? Punkte sind nach x sortiert -> nur die betroffenen Strecken pruefen
  const trifft = (k, p = 4) => {
    const X0 = k[0] - p, X1 = k[2] + p, Y0 = k[1] - p, Y1 = k[3] + p;
    for (let i = Math.max(0, Math.floor((X0 - x0) / dx)); i < N && pts[i][0] <= X1; i++) {
      const [ax, ay] = pts[i], [bx, by] = pts[i + 1]; if (bx < X0) continue;
      const u0 = Math.max(0, (X0 - ax) / (bx - ax)), u1 = Math.min(1, (X1 - ax) / (bx - ax)), ya = ay + (by - ay) * u0, yb = ay + (by - ay) * u1;
      if (Math.max(ya, yb) >= Y0 && Math.min(ya, yb) <= Y1) return true;
    }
    return false;
  };
  const yAuf = x => { const i = Math.min(N - 1, Math.max(0, Math.floor((x - x0) / dx))), u = (x - pts[i][0]) / dx; return pts[i][1] + (pts[i + 1][1] - pts[i][1]) * u; };
  const rand = [2, 19, w - 2, unten - 3], drin = k => k[0] >= rand[0] && k[1] >= rand[1] && k[2] <= rand[2] && k[3] <= rand[3];
  const belegt = [], frei = (k, p = 3) => !belegt.some(b => ueber(k, b, p));
  // Kopfzeile; die HTML-Knoepfe liegen am Desktop ueber der Leinwand (oben rechts) und sind ebenfalls belegt
  const cr = P.ck.getBoundingClientRect(), tb = P.root.querySelector('.sp-pl-tasten').getBoundingClientRect();
  if (tb.bottom > cr.top && tb.top < cr.bottom && tb.right > cr.left && tb.left < cr.right) belegt.push([tb.left - cr.left, tb.top - cr.top, tb.right - cr.left, tb.bottom - cr.top]);
  g.font = '10px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'left';
  let kopf = P.log ? 'Spektrale Strahldichte Bλ in W/(m²·sr·nm), log: je Strich ×1000' : 'Spektrale Strahldichte Bλ (linear, auf die Kurve skaliert)';
  if (w < 480 || !frei(zeilenKasten(g, kopf, x0, 14, 'left'), 2)) kopf = P.log ? 'Bλ in W/(m²·sr·nm), log' : 'Bλ linear, auf die Kurve skaliert';
  belegt.push(zeilenKasten(g, kopf, x0, 14, 'left'));
  // Wien-Maximum: Beschriftung suchen (Kandidaten im Raster, Kosten = Abstand + Strafen; bei Platzmangel kuerzer)
  const xp = xVon(lm, x0, bw), yp = yVon(bmax), sichtbarPeak = xp >= x0 && xp <= x0 + bw; P.peak = [xp, yp];
  const xr = S.l < XL0 && S.l > XL1 ? xVon(S.l, x0, bw) : null;
  let wien = null;
  if (sichtbarPeak) {
    belegt.push([xp - 17, yp - 17, xp + 17, yp + 17]); // Punkt mit Ring und Schein
    const maus = matchMedia('(hover: hover)').matches, tun = maus ? 'anklicken' : 'antippen';
    // Zeilen als [Text, Rolle]: l = lambda_max, b = B_lambda, h = Hinweis. Ist die B-Zeile zu breit (kleine Werte, schmales Handy), steht die Einheit in einer eigenen Zeile.
    const L0 = ['λmax = ' + lambdaText(lm), 'l'], bw1 = 'Bλ = ' + sci(bmax), B1 = [bw1 + ' W/(m²·sr·nm)', 'b'], B2 = [[bw1, 'b'], ['W/(m²·sr·nm)', 'b']];
    const H0 = [tun + ': Regler hierher', 'h'], H1 = [tun + ' → Regler', 'h'];
    const varianten = [[L0, B1, H0], [L0, B1, H1], [L0, ...B2, H0], [L0, ...B2, H1], [L0, B1], [L0, ...B2], [L0]], strafe = [0, 20, 25, 35, 45, 55, 80];
    const ab = WIEN_AB, hoeheOben = 10, hoeheUnten = 3;
    varianten.forEach((zl, v) => {
      const breite = Math.max(...zl.map(([t], i) => { g.font = WIEN_FONT[i ? 1 : 0]; return g.measureText(t).width; })), hoehe = hoeheOben + ab[zl.length - 1] + hoeheUnten;
      for (let by = rand[1]; by + hoehe <= rand[3]; by += 4) for (let bx = rand[0]; bx + breite <= rand[2]; bx += 6) {
        const k = [bx, by, bx + breite, by + hoehe];
        const ddx = Math.max(k[0] - xp, 0, xp - k[2]), ddy = Math.max(k[1] - yp, 0, yp - k[3]); let c = Math.hypot(ddx, ddy) + strafe[v];
        if (wien && c >= wien.c) continue;
        if (!frei(k) || trifft(k, 6)) continue;
        const unter = yAuf((k[0] + k[2]) / 2) < (k[1] + k[3]) / 2; if (unter) c += 30; // lieber ueber der Kurve als in der Flaeche
        if (k[0] < xp && xp < k[2] && k[1] > yp) c += 60;                        // nicht ueber die gestrichelte Lotlinie
        if (xr !== null && k[0] - 3 < xr && xr < k[2] + 3) c += 20;               // nicht ueber die Reglerlinie
        if (!wien || c < wien.c) wien = { c, k, zl, v, unter };
      }
    });
    if (wien) belegt.push(wien.k);
  }
  // "Regler"-Marke an der Linie des Wellenlaengen-Reglers
  let reglerText = null;
  if (xr !== null) {
    g.font = '600 10px "Segoe UI",sans-serif';
    for (const [y, a] of [[unten - 6, 'left'], [unten - 6, 'right'], [top + 10, 'left'], [top + 10, 'right']]) {
      const x = xr + (a === 'left' ? 5 : -5), k = zeilenKasten(g, 'Regler', x, y, a);
      if (drin(k) && frei(k, 2) && !trifft(k, 2)) { reglerText = [x, y, a]; belegt.push(k); break; }
    }
  }
  // Baender als Streifen unter der Achse (gleiche Farben wie der Regler)
  let von = xVon(XL0, x0, bw);
  for (const b of BAENDER) { const bis = Math.min(x0 + bw, Math.max(x0, xVon(b.bis, x0, bw))); if (bis > von) { if (b.id === 'sichtbar') { const gr = g.createLinearGradient(von, 0, bis, 0); for (let k = 0; k <= 8; k++) gr.addColorStop(k / 8, farbe(780 - k * 50)); g.fillStyle = gr; } else { g.fillStyle = b.farbe; g.globalAlpha = .45; } g.fillRect(von, unten + 3, bis - von, 4); g.globalAlpha = 1; } von = bis; }
  // Gitter, Achsenbeschriftung (Randbeschriftungen nach innen geschoben)
  g.font = '10px "Cascadia Mono",Consolas,monospace';
  for (let e = -2; e >= -8; e--) {
    const x = xVon(Math.pow(10, e), x0, bw), t = lambdaText(Math.pow(10, e)), hb = g.measureText(t).width / 2;
    g.fillStyle = 'rgba(169,168,214,.12)'; g.fillRect(x, top, 1, ch); g.fillStyle = '#7c7eb8'; g.textAlign = 'center'; g.fillText(t, Math.min(w - 2 - hb, Math.max(2 + hb, x)), unten + 20);
  }
  g.textAlign = 'left'; g.fillStyle = '#7c7eb8'; g.fillText('← länger        Wellenlänge (log)        kürzer →', x0, unten + 34);
  g.fillText(kopf, x0, 14);
  if (P.log) for (let e = YL0 + 1; e < YL1; e += 3) {
    const y = yVon(Math.pow(10, e)), t = '10' + hoch(e); g.fillStyle = 'rgba(169,168,214,.12)'; g.fillRect(x0, y, bw, 1);
    // Zahl links an die Linie, sonst rechts; schneidet sie an beiden Stellen die Kurve, entfaellt sie (Linienabstand steht im Kopf)
    for (const [x, a] of [[x0 + 2, 'left'], [x0 + bw - 2, 'right']]) { const k = zeilenKasten(g, t, x, y - 3, a); if (drin(k) && frei(k, 2) && !trifft(k, 2)) { g.fillStyle = '#5d5f9a'; g.textAlign = a; g.fillText(t, x, y - 3); belegt.push(k); break; } }
  }
  g.fillStyle = 'rgba(169,168,214,.35)'; g.fillRect(x0, unten, bw, 1);
  // Vergleichskurven der Marken (im linearen Modus nur die kleineren)
  g.save(); g.beginPath(); g.rect(x0, top - 20, bw, ch + 20); g.clip();
  g.setLineDash([3, 4]); g.lineWidth = 1;
  for (const [TT, n] of T_MARKEN) {
    if (Math.abs(lg(TT) - lg(T)) < .01 || (!P.log && planck(lambdaMax(TT), TT) > planck(lm, T))) continue;
    g.strokeStyle = 'rgba(246,241,231,.22)'; pfad(kurve(TT, 160)); g.stroke();
    const xm = xVon(lambdaMax(TT), x0, bw), ym = yVon(proNm(planck(lambdaMax(TT), TT)));
    if (ym > top + 6 && ym < unten - 10) {
      g.font = '10px "Cascadia Mono",Consolas,monospace';
      for (const [x, y, a] of [[xm, ym - 6, 'center'], [xm + 6, ym - 4, 'left'], [xm - 6, ym - 4, 'right'], [xm, ym + 13, 'center']]) {
        const k = zeilenKasten(g, n, x, y, a); if (drin(k) && frei(k, 2) && !trifft(k, 2)) { g.fillStyle = 'rgba(246,241,231,.45)'; g.textAlign = a; g.fillText(n, x, y); belegt.push(k); break; }
      }
    }
  }
  g.setLineDash([]);
  // aktuelle Kurve: Flaeche (unter dem sichtbaren Teil in echten Spektralfarben) + Leuchtlinie
  const col = gl.hell > .35 ? `rgb(${gl.rgb})` : '#ff7a59';
  const gr = g.createLinearGradient(xVon(XL0, x0, bw), 0, xVon(XL1, x0, bw), 0), st = l => Math.min(1, Math.max(0, (xVon(l, x0, bw) - x0) / bw));
  gr.addColorStop(0, 'rgba(120,30,60,.14)'); gr.addColorStop(st(800e-9), 'rgba(255,60,50,.32)');
  for (let nm = 780; nm >= 380; nm -= 25) gr.addColorStop(st(nm * 1e-9), farbe(nm, .75));
  gr.addColorStop(st(360e-9), 'rgba(150,90,255,.3)'); gr.addColorStop(1, 'rgba(110,80,220,.12)');
  pfad(pts); g.lineTo(x0 + bw, unten); g.lineTo(x0, unten); g.closePath(); g.fillStyle = gr; g.fill();
  g.globalCompositeOperation = 'lighter';
  for (const [lw, a] of [[10, .1], [4, .25], [2, 1]]) { g.globalAlpha = a; g.strokeStyle = col; g.lineWidth = lw; g.lineJoin = 'round'; pfad(pts); g.stroke(); }
  g.globalAlpha = 1; g.globalCompositeOperation = 'source-over'; g.restore();
  // Position des Wellenlaengen-Reglers
  if (xr !== null) { g.fillStyle = wellenFarbe(S.l, .8); g.fillRect(xr - .5, top, 1.5, ch); if (reglerText) { g.font = '600 10px "Segoe UI",sans-serif'; g.textAlign = reglerText[2]; g.fillText('Regler', reglerText[0], reglerText[1]); } }
  // Wien-Maximum
  P.wien = null;
  if (sichtbarPeak) {
    g.strokeStyle = 'rgba(255,244,184,.55)'; g.setLineDash([2, 4]); g.lineWidth = 1; g.beginPath(); g.moveTo(xp, yp + 8); g.lineTo(xp, unten); g.stroke(); g.setLineDash([]);
    schein(g, xp, yp, P.hover ? 30 : 22, '#fff4b8', P.hover ? .45 : .28);
    g.fillStyle = '#fff4b8'; g.beginPath(); g.arc(xp, yp, P.hover ? 6.5 : 5, 0, 7); g.fill();
    g.strokeStyle = '#fff4b8'; g.lineWidth = 1.5; g.beginPath(); g.arc(xp, yp, P.hover ? 11 : 9, 0, 7); g.stroke();
    if (wien) {
      const [k0, k1, k2, k3] = wien.k, links = (k0 + k2) / 2 < xp, tx = links ? k2 : k0;
      // weiter weg als ein paar Pixel: duenne Fuehrungslinie vom Ring zum Kasten
      const nx = Math.min(k2, Math.max(k0, xp)), ny = Math.min(k3, Math.max(k1, yp)), d = Math.hypot(nx - xp, ny - yp);
      if (d > 24) { g.strokeStyle = 'rgba(255,244,184,.35)'; g.lineWidth = 1; g.beginPath(); g.moveTo(xp + (nx - xp) / d * 12, yp + (ny - yp) / d * 12); g.lineTo(nx + (xp - nx) / d * 3, ny + (yp - ny) / d * 3); g.stroke(); }
      // in der farbigen Flaeche: dunkle Unterlage, damit der Text lesbar bleibt
      if (wien.unter) { g.fillStyle = 'rgba(6,7,26,.8)'; g.beginPath(); g.roundRect(k0 - 5, k1 - 3, k2 - k0 + 10, k3 - k1 + 6, 6); g.fill(); }
      g.textAlign = links ? 'right' : 'left';
      wien.zl.forEach(([t, r], i) => { g.font = WIEN_FONT[i ? 1 : 0]; g.fillStyle = r === 'l' ? '#fff4b8' : r === 'b' ? 'rgba(246,241,231,.6)' : P.hover ? '#3ee6c1' : 'rgba(62,230,193,.7)'; g.fillText(t, tx, k1 + 10 + WIEN_AB[i]); });
      P.wien = { kasten: wien.k, variante: wien.v, zeilen: wien.zl.length, hinweis: wien.zl.some(z => z[1] === 'h'), unterlage: wien.unter };
    }
  }
  P.ck.setAttribute('aria-label', `Planck-Kurve für ${de(T, 4)} K: Maximum bei ${lambdaText(lm)}, ${bandVon(lm).name}.`);
}
function tRegler() {
  const [g, w, h] = leinwand(P.cr), x0 = 16, bw = w - 32, yb = 24, bh = 10;
  if (!P.spur) P.spur = Array.from({ length: 49 }, (_, k) => { const q = glut(tVon(k / 48)), f = .16 + .84 * q.hell; return `rgb(${q.rgb.map(v => Math.round(v * f + 18 * (1 - f)))})`; });
  const gr = g.createLinearGradient(x0, 0, x0 + bw, 0); P.spur.forEach((c, k) => gr.addColorStop(k / 48, c));
  g.fillStyle = gr; g.beginPath(); g.roundRect(x0, yb, bw, bh, 5); g.fill();
  g.font = '10px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'center';
  for (let e = 1; e <= 4; e++) { const x = x0 + tPos(Math.pow(10, e)) * bw; g.fillStyle = '#5d5f9a'; g.fillRect(x, yb - 5, 1, 4); g.fillText(de(Math.pow(10, e)) + ' K', x, yb - 9); }
  T_MARKEN.forEach(([T, n], i) => {
    const x = x0 + tPos(T) * bw; g.fillStyle = 'rgba(246,241,231,.75)'; g.beginPath(); g.arc(x, yb + bh / 2, 2.6, 0, 7); g.fill();
    if (w > 560) { g.fillStyle = Math.abs(lg(T) - lg(P.T)) < .012 ? '#fff4b8' : '#8d8fc4'; g.font = '600 10.5px "Segoe UI",sans-serif'; g.fillText(n, Math.min(w - 26, Math.max(26, x)), yb + bh + 15 + (i % 2) * 12); }
  });
  const xg = x0 + tPos(P.T) * bw;
  schein(g, xg, yb + bh / 2, 22, getComputedStyle(P.root).getPropertyValue('--glut') || '#fff', .25 + .4 * glut(P.T).hell);
  g.fillStyle = '#f6f1e7'; g.beginPath(); g.arc(xg, yb + bh / 2, 9, 0, 7); g.fill();
  g.fillStyle = `rgb(${glut(P.T).rgb})`; g.globalAlpha = .25 + .75 * glut(P.T).hell; g.beginPath(); g.arc(xg, yb + bh / 2, 5.5, 0, 7); g.fill(); g.globalAlpha = 1;
}
