// Collider (Spielwiese "neue Teilchen aus Stoßenergie"): e⁺e⁻, pp und pp̄, wahlweise fester Strahl gegen ruhendes Ziel.
// Die ganze Physik rechnet der Rust-Kern (kern/src/beschleuniger.rs, Block "// === Beschleuniger ===" in kern.js):
// Quelle nach Wirkungsquerschnitt, Endzustand nach PDG-Verzweigungen, Phasenraum mit exakter Energie- und Impulserhaltung,
// Zerfälle mit echter Lebensdauer, Bahnen im 2-T-Solenoid, Kalorimeter, Histogramme und R-Messung.
// Diese Datei zeichnet nur: Detektorquerschnitt (Ereignisanzeige), R(√s) bzw. σ(√s), Massenhistogramm, Zähler, Entdeckungen.
// Darstellungstricks (in der Oberfläche benannt): Radialmaßstab ab 1,2 m gestaucht, Anreicherung seltener Prozesse.
// Eigene WASM-Instanz wie Wellenwanne und Radar; bindet sich selbst in die Navigation ein (Knopf #nav-collider).
import { ladeKern } from './kern.js';

const $ = id => document.getElementById(id);
const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
const de = (v, n = 1) => (Number.isFinite(v) ? v : 0).toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n }).replace('-', '−');
const PINK = '#ff3d8b', CREME = '#f6f1e7', LEISE = '#a3a1c2', TINTE = '#07070d';
const FARBE = { e: '#ffd23f', mu: '#ff9a3c', tau: '#ff7a2a', gamma: '#fff4b8', nu: '#3ee6c1', p: '#ff5a5f', n: '#8fa3c8', had: '#e9e4f5', v0: '#c3b2ff', schwer: '#e9a8ff' };
const MASCHINEN = ['e⁺e⁻', 'pp', 'pp̄'];
const MASCHINE_LANG = ['Elektron gegen Positron', 'Proton gegen Proton', 'Proton gegen Antiproton'];
const E_MIN = 1e-3, E_MAX = 1.4e4;

// Voreinstellungen (Energien in GeV): echte Maschinen bzw. Schwellen
const PRESETS = [
  [['ρ/ω', 0.7797], ['φ', 1.019461], ['J/ψ', 3.0969], ['ψ(2S)', 3.6861], ['τ-Paare', 4.2], ['Υ(1S)', 9.4604], ['Υ(4S)', 10.5794], ['PETRA', 35], ['Z', 91.1876], ['W-Paare', 161.3], ['LEP2', 206.6], ['ZH', 250], ['tt̄', 500]],
  [['ISR', 63], ['Υ-Schwelle', 38.8], ['LHC 7 TeV', 7000], ['LHC 13,6 TeV', 13600], ['14 TeV', 14000]],
  [['SppS 540', 540], ['SppS 630', 630], ['Tevatron 1,8', 1800], ['Tevatron 1,96', 1960]],
];
// Entdeckungen (Bit wie im Kern: 0 J/ψ, 1 τ, 2 Υ, 3 Z, 4 W, 5 W-Paar, 6 Top, 7 Higgs)
const ENTD = [
  { k: 'jpsi', s: 'J/ψ', jahr: 1974, text: 'SLAC (SPEAR, Mark I, B. Richter) und Brookhaven (AGS, S. Ting) finden am selben Tag eine schmale Resonanz bei 3,1 GeV: ein viertes Quark, Charm. „Novemberrevolution“, Nobelpreis 1976.' },
  { k: 'tau', s: 'τ', jahr: 1975, text: 'SLAC (Mark I, M. Perl): Ereignisse e⁺e⁻ → e⁺ μ⁻ + nichts Sichtbares. Ein drittes geladenes Lepton, 1,78 GeV schwer. Nobelpreis 1995.' },
  { k: 'ups', s: 'Υ', jahr: 1977, text: 'Fermilab (E288, L. Lederman): Protonen auf Kerne, Myonpaare häufen sich bei 9,5 GeV. Das b-Quark. 1978 bei DESY (DORIS) in e⁺e⁻ bestätigt.' },
  { k: 'z', s: 'Z', jahr: 1983, text: 'CERN (SppS, UA1 und UA2): Elektron- und Myonpaare mit 91 GeV. Ab 1989 macht LEP Millionen Z; ihre Breite zeigt genau drei leichte Neutrinoarten.' },
  { k: 'w', s: 'W', jahr: 1983, text: 'CERN (SppS, UA1 und UA2) bei √s = 540 GeV: ein Elektron mit großem Querimpuls, gegenüber fehlender Impuls (das Neutrino). Nobelpreis 1984 (C. Rubbia, S. van der Meer).' },
  { k: 'ww', s: 'W⁺W⁻', jahr: 1996, text: 'CERN LEP2 (ALEPH, DELPHI, L3, OPAL): Bei 161 GeV reicht die Energie zum ersten Mal für zwei W. Ihr σ zeigt, dass das Z mit den W koppelt.' },
  { k: 'top', s: 't', jahr: 1995, text: 'Fermilab Tevatron (CDF und DØ), p p̄ bei 1,8 TeV. Das schwerste Elementarteilchen (173 GeV) zerfällt, bevor es Hadronen bilden kann: t → W b.' },
  { k: 'higgs', s: 'H', jahr: 2012, text: 'CERN LHC (ATLAS und CMS), verkündet am 4. Juli 2012: ein Boson bei 125 GeV, zerfallen in γγ und vier Leptonen. Nobelpreis 2013 (F. Englert, P. Higgs).' },
];
// Massen fuer die Markierungen im Histogramm (PDG)
const MARKEN = [[0.7827, 'ω'], [1.0195, 'φ'], [3.0969, 'J/ψ'], [3.6861, 'ψ′'], [9.4604, 'Υ'], [91.19, 'Z'], [125.25, 'H']];
const HIST_NAMEN = [['mumu', 'μ⁺μ⁻'], ['ee', 'e⁺e⁻'], ['gg', 'γγ'], ['4l', '4ℓ']];

const S = {
  k: null, root: null, lauf: false, takt0: 0, warLaeuft: false,
  maschine: 0, energie: 91.1876, fest: false, anreichern: false, w: 91.1876,
  dauer: false, tempo: 1, letzteAnzeige: 0, ansicht: 'quer', lupe: 0, hist: 0,
  ev: null, info: null, daten: null, namen: new Map(), stat: null, kanaele: null,
  anim: { t0: 0, laeuft: false, T: 99 }, schmutz: true, kurve: null, kurveKey: '', toast: null, zeiten: { stoss: [], bild: [] },
};

// ---------------------------------------------------------------- Formate
function fE(gev, n = 3) {
  const a = Math.abs(gev);
  const [f, u] = a >= 1e9 ? [1e-9, 'EeV'] : a >= 1e6 ? [1e-6, 'PeV'] : a >= 1e3 ? [1e-3, 'TeV'] : a >= 1 ? [1, 'GeV'] : a >= 1e-3 ? [1e3, 'MeV'] : [1e6, 'keV'];
  const v = gev * f, st = Math.max(0, n - 1 - Math.floor(Math.log10(Math.max(Math.abs(v), 1e-9))));
  return [de(v, Math.min(st, 4)), u];
}
const fEs = (g, n) => fE(g, n).join(' ');
function fSigma(nb) {
  if (!(nb > 0)) return '0';
  const [f, u] = nb >= 1e6 ? [1e-6, 'mb'] : nb >= 1e3 ? [1e-3, 'μb'] : nb >= 1 ? [1, 'nb'] : nb >= 1e-3 ? [1e3, 'pb'] : [1e6, 'fb'];
  const v = nb * f; return de(v, v >= 100 ? 0 : v >= 10 ? 1 : 2) + ' ' + u;
}
function fLumi(nbinv) {
  if (!(nbinv > 0)) return '0 nb⁻¹';
  const [f, u] = nbinv >= 1e6 ? [1e-6, 'fb⁻¹'] : nbinv >= 1e3 ? [1e-3, 'pb⁻¹'] : nbinv >= 1 ? [1, 'nb⁻¹'] : nbinv >= 1e-3 ? [1e3, 'μb⁻¹'] : [1e6, 'mb⁻¹'];
  const v = nbinv * f; return de(v, v >= 100 ? 0 : v >= 10 ? 1 : 2) + ' ' + u;
}
const pos = v => Math.log10(Math.max(v, 1e-30));

// ---------------------------------------------------------------- Einbindung in die Navigation
function einbinden() {
  const knopf = $('nav-collider'); if (!knopf) return;
  knopf.addEventListener('click', () => { if (document.body.classList.contains('im-collider')) schliessen(); else oeffnen(); });
  document.querySelector('.haupt')?.addEventListener('click', e => { const b = e.target.closest('button'); if (b && b !== knopf && document.body.classList.contains('im-collider')) schliessen(); }, true);
  addEventListener('keydown', e => {
    if (!document.body.classList.contains('im-collider') || e.target.closest?.('input,select,textarea')) return;
    e.stopImmediatePropagation();
    if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); stoss(1, true); }
    if (e.key === 'Escape') schliessen();
  }, true);
  addEventListener('resize', () => { if (S.root && !S.root.hidden) groesse(); });
}
async function oeffnen() {
  const b = document.body;
  for (const [kl, id] of [['im-labor', 'nav-labor'], ['im-spektrum', 'nav-spektrum'], ['im-wanne', 'nav-wanne'], ['im-radar', 'nav-radar']]) if (b.classList.contains(kl)) $(id)?.click();
  if ($('tafel') && !$('tafel').hidden) $('tafel-zu')?.click();
  const p = $('pause'); S.warLaeuft = !!p && p.textContent.trim() === 'Pause'; if (S.warLaeuft) p.click();
  b.classList.add('im-collider'); $('nav-collider').classList.add('an'); $('nav-collider').textContent = innerWidth < 760 ? 'Kammer' : '← Kammer';
  if (!S.root) bauen();
  S.root.hidden = false;
  if (!S.k) {
    try { S.k = await ladeKern(); } catch (err) { console.error(err); }
    if (!S.k?.colDa?.()) { S.root.querySelector('.co-zeile').textContent = 'Der Physik-Kern dieser Fassung kennt den Beschleuniger noch nicht (atomwerk.wasm neu bauen).'; S.k = null; return; }
    S.k.colStartwert(Date.now() % 4294967296);
    S.namen = new Map(S.k.colNamen().map(([c, s, k]) => [c, { s, k }]));
    einstellen();
    stoss(1, true);
  }
  groesse();
  if (!S.lauf) { S.lauf = true; S.takt0 = performance.now(); requestAnimationFrame(takt); }
}
function schliessen() {
  if (!document.body.classList.contains('im-collider')) return;
  document.body.classList.remove('im-collider'); if (S.root) S.root.hidden = true; S.lauf = false; S.dauer = false;
  $('nav-collider').classList.remove('an'); $('nav-collider').textContent = 'Collider';
  const p = $('pause'); if (S.warLaeuft && p && p.textContent.trim() !== 'Pause') p.click(); S.warLaeuft = false;
}

// ---------------------------------------------------------------- Aufbau
function bauen() {
  const r = S.root = document.createElement('section'); r.className = 'collider'; r.hidden = true; r.setAttribute('aria-label', 'Collider');
  r.innerHTML = `
    <div class="co-buehne">
      <canvas class="co-cv" aria-label="Detektor im Querschnitt mit dem letzten Ereignis"></canvas>
      <div class="co-kopf">
        <small class="co-nr"></small>
        <h1 class="co-titel"></h1>
        <p class="co-zeile"></p>
      </div>
      <div class="co-energie" aria-live="polite"><small>√s</small><b class="co-w">−</b><span class="co-einheit">GeV</span></div>
      <div class="co-ecke">
        <div class="co-wahl co-ansicht" role="group" aria-label="Ansicht"><button data-a="quer" class="an">Querschnitt</button><button data-a="laengs">Längsschnitt</button></div>
        <button class="co-k co-lupe" title="Vertex-Lupe: die ersten Zentimeter um den Stoßpunkt">Lupe aus</button>
      </div>
      <div class="co-legende" aria-hidden="true"></div>
      <div class="co-toast" hidden role="status"></div>
    </div>
    <div class="co-leiste">
      <div class="co-zeile1">
        <div class="co-wahl co-maschine" role="group" aria-label="Maschine">${MASCHINEN.map((m, i) => `<button data-m="${i}" title="${MASCHINE_LANG[i]}">${m}</button>`).join('')}</div>
        <label class="co-regler"><span class="co-rtext">Schwerpunktsenergie √s</span><b class="co-rwert"></b><input type="range" class="co-e" min="0" max="1000" step="1" aria-label="Energie (logarithmisch)"></label>
        <div class="co-knoepfe">
          <button class="co-k co-stoss co-haupt" title="Ein Stoß (Leertaste)">Stoß</button>
          <button class="co-k co-dauer" aria-pressed="false">Dauerlauf</button>
          <button class="co-k co-tempo" title="Dauerlauf: jedes Ereignis zeigen oder schnell sammeln">zeigen</button>
        </div>
      </div>
      <div class="co-zeile2">
        <div class="co-chips"></div>
        <div class="co-schalter">
          <button class="co-k co-fest" aria-pressed="false" title="Strahl auf ruhendes Ziel statt zwei Strahlen gegeneinander">fester Strahl</button>
          <button class="co-k co-anr" aria-pressed="false" title="Seltene Prozesse gleich oft erzeugen (Darstellungstrick, wie ein Trigger)">anreichern</button>
          <button class="co-k co-leeren">leeren</button>
        </div>
      </div>
    </div>
    <div class="co-seite">
    <div class="co-instr">
      <figure class="co-fig">
        <figcaption><b class="co-ktitel">R<em>(√s)</em></b><span class="co-kinfo"></span></figcaption>
        <canvas class="co-kurve" aria-label="R-Verhältnis bzw. Wirkungsquerschnitte über der Schwerpunktsenergie"></canvas>
        <p class="co-kfuss"></p>
      </figure>
      <figure class="co-fig">
        <figcaption><b>invariante <em>Masse</em></b><span class="co-hinfo"></span></figcaption>
        <div class="co-wahl co-htabs" role="group" aria-label="Paare">${HIST_NAMEN.map(([k, s], i) => `<button data-h="${i}"${i ? '' : ' class="an"'}>${s}</button>`).join('')}</div>
        <canvas class="co-hist" aria-label="Histogramm der invarianten Masse von Teilchenpaaren"></canvas>
      </figure>
    </div>
    <aside class="co-karte">
      <section class="co-entd"><h2>Ent<em>deckungen</em></h2><ol class="co-entd-liste"></ol><p class="co-entd-text">Erzeuge die Teilchen, mit denen die Physik das Standardmodell gefunden hat.</p></section>
      <section class="co-zahlen"><h2>Zähler</h2><dl class="co-kenn"></dl><ul class="co-end"></ul></section>
      <section class="co-vergleich"><h2>Warum <em>Collider?</em></h2><div class="co-balken"></div><p class="co-vtext"></p></section>
      <section class="co-kanal"><h2>Was bei <em>dieser</em> Energie passiert</h2><ul class="co-kliste"></ul></section>
      <div class="co-text">
        <p><b>Energie wird Masse.</b> Im Schwerpunktsystem steht die ganze Stoßenergie √s für neue Teilchen bereit. Liegt √s über 2mc², kann ein Teilchen-Antiteilchen-Paar entstehen; welches wie oft, legt der Wirkungsquerschnitt σ fest.</p>
        <p><b>Der Detektor.</b> Im Magnetfeld B = 2 T läuft eine geladene Spur auf einem Kreis mit r = p<sub>T</sub>/(0,3 · B) (r in m, p<sub>T</sub> in GeV/c): Ein Myon mit 1 GeV/c hat 1,67 m Radius. Elektronen und Photonen bleiben im ECAL stecken (gelb), Hadronen im HCAL (blaugrau), Myonen fliegen durch alles. Neutrinos verraten sich nur durch fehlenden Querimpuls (türkiser Pfeil).</p>
        <p><b>Lebensdauer.</b> Ein instabiles Teilchen fliegt im Mittel L = βγcτ weit: π⁰ 25 nm, B-Mesonen ein paar Zehntel Millimeter, K⁰<sub>S</sub> einige Zentimeter (gepunktet, Lupe), geladene Pionen 7,8 m · βγ – die meisten erreichen das Kalorimeter.</p>
        <p><b>R zählt Quarks.</b> R = σ(e⁺e⁻ → Hadronen) / σ(e⁺e⁻ → μ⁺μ⁻) ist die Summe 3 · Σ Q<sub>q</sub>² über die erreichbaren Quarksorten: 2 für u, d, s, dann 10/3 mit Charm und 11/3 mit Bottom. Die Drei sind die drei Farben. Im Dauerlauf misst du R selbst (rosa Punkte).</p>
      </div>
      <p class="co-modell"><b>Modell:</b> Hadronisierung als vereinfachte Saite, pp-Stöße aus Fits an Messdaten, Detektorgröße und Auflösung typisch, kein bestimmtes Experiment. Nicht enthalten: Abstrahlung der Strahlteilchen (ISR, darum Z-Spitze 41,5 statt gemessen ~30 nb), Bhabha-Streuung, Gluonabstrahlung (3 Jets). e⁺e⁻ → γγ nur für |cos θ| &lt; 0,95. <b>Darstellungstrick:</b> Radialmaßstab ab 1,2 m gestaucht; „anreichern“ erzeugt seltene Prozesse gleich oft.</p>
      <p class="co-pruef"></p>
    </aside>
    </div>`;
  document.body.appendChild(r);
  S.cv = r.querySelector('.co-cv'); S.kcv = r.querySelector('.co-kurve'); S.hcv = r.querySelector('.co-hist');
  r.querySelectorAll('.co-maschine button').forEach(b => b.addEventListener('click', () => { S.maschine = +b.dataset.m; S.energie = [91.1876, 13600, 1960][S.maschine]; S.anreichern = S.maschine > 0; einstellen(); stoss(1, true); }));
  const sl = r.querySelector('.co-e');
  sl.addEventListener('input', () => { S.energie = E_MIN * Math.pow(E_MAX / E_MIN, sl.value / 1000); einstellen(true); });
  sl.addEventListener('change', () => stoss(1, true));
  r.querySelector('.co-stoss').addEventListener('click', () => stoss(1, true));
  r.querySelector('.co-dauer').addEventListener('click', () => { S.dauer = !S.dauer; knoepfe(); });
  r.querySelector('.co-tempo').addEventListener('click', () => { S.tempo = S.tempo ? 0 : 1; knoepfe(); });
  r.querySelector('.co-fest').addEventListener('click', () => {
    // gleiche Strahlenergie behalten: Collider-Strahl E = √s/2 -> fester Strahl mit derselben Energie
    if (!S.fest) S.energie = Math.max(S.w / 2, (S.info?.mStrahl || 0) * 1.001); else S.energie = S.w;
    S.fest = !S.fest; einstellen(); stoss(1, true);
  });
  r.querySelector('.co-anr').addEventListener('click', () => { S.anreichern = !S.anreichern; einstellen(); stoss(1, true); });
  r.querySelector('.co-leeren').addEventListener('click', () => { S.k?.colLeeren(); S.stat = S.k?.colStatistik(); S.schmutz = true; seitenText(); });
  r.querySelectorAll('.co-ansicht button').forEach(b => b.addEventListener('click', () => { S.ansicht = b.dataset.a; r.querySelectorAll('.co-ansicht button').forEach(x => x.classList.toggle('an', x === b)); S.schmutz = true; }));
  r.querySelector('.co-lupe').addEventListener('click', () => { S.lupe = (S.lupe + 1) % 3; r.querySelector('.co-lupe').textContent = ['Lupe aus', 'Lupe 2 cm', 'Lupe 20 cm'][S.lupe]; r.querySelector('.co-lupe').classList.toggle('an', S.lupe > 0); S.schmutz = true; });
  r.querySelectorAll('.co-htabs button').forEach(b => b.addEventListener('click', () => { S.hist = +b.dataset.h; r.querySelectorAll('.co-htabs button').forEach(x => x.classList.toggle('an', x === b)); zeichneHist(); }));
  r.querySelector('.co-legende').innerHTML = [['e', 'e±'], ['mu', 'μ±'], ['gamma', 'γ'], ['had', 'Hadron±'], ['n', 'neutral'], ['v0', 'K⁰ₛ, Λ'], ['nu', 'ν (fehlt)']].map(([k, s]) => `<span style="--f:${FARBE[k]}"><i class="${k === 'gamma' || k === 'nu' ? 'gestr' : k === 'n' || k === 'v0' ? 'punkt' : ''}"></i>${s}</span>`).join('');
  r.querySelector('.co-toast').addEventListener('click', () => { r.querySelector('.co-toast').hidden = true; });
}

// ---------------------------------------------------------------- Einstellen und Stoßen
function einstellen(nurAnzeige = false) {
  if (!S.k) return;
  S.w = S.k.colEinstellen(S.maschine, S.energie, S.fest);
  S.k.colAnreichern(S.anreichern);
  S.info = S.k.colInfo();
  S.kanaele = S.k.colKanaele();
  if (!nurAnzeige) S.stat = S.k.colStatistik();
  knoepfe(); seitenText(); S.schmutz = true;
}
function stoss(n = 1, zeigen = false) {
  if (!S.k) return;
  const t0 = performance.now();
  const k = S.k.colStoss(n);
  S.zeiten.stoss.push((performance.now() - t0) / Math.max(n, 1)); if (S.zeiten.stoss.length > 60) S.zeiten.stoss.shift();
  if (zeigen || !S.ev) {
    S.ev = k ? S.k.colEreignis() : null;
    S.daten = k ? S.k.colEreignisDaten() : null;
    vorbereiten();
    S.anim = { t0: performance.now(), laeuft: !ruhig, T: ruhig ? 99 : 0 };
    S.letzteAnzeige = performance.now();
    if (S.ev?.neu?.length) zeigeEntdeckung(S.ev.neu[0]);
  }
  S.info = S.k.colInfo();
  S.stat = S.k.colStatistik();
  ereignisText(); seitenText(); S.schmutz = true;
  return k;
}
// Startzeiten der Teilchen fuer das Wachsen der Spuren (Weg in m wie die Teilchen: alle fast mit c)
function vorbereiten() {
  const d = S.daten; if (!d) { S.teile = []; return; }
  const n = d.n, t = d.teile, L = [];
  for (let i = 0; i < n; i++) {
    const o = 16 * i, code = t[o], name = S.namen.get(code) || { s: '?', k: '?' };
    const mu = t[o + 7];
    const start = mu >= 0 ? (L[mu].start + (L[mu].ende === 1 ? L[mu].laenge : 0)) : 0;
    L.push({ code, s: name.s, k: name.k, q: t[o + 1], m: t[o + 2], e: t[o + 3], px: t[o + 4], py: t[o + 5], pz: t[o + 6], mutter: mu, klasse: t[o + 8], ende: t[o + 9], weg: t[o + 10],
      p0: t[o + 11], pn: t[o + 12], final: t[o + 13] > 0, turm: t[o + 14], laenge: t[o + 15], start });
  }
  // kumulierte Bogenlaenge entlang der Punkte
  for (const p of L) {
    if (p.pn < 2) continue;
    const s = new Float32Array(p.pn); let acc = 0;
    for (let j = 1; j < p.pn; j++) { const a = 3 * (p.p0 + j - 1), b = 3 * (p.p0 + j); acc += Math.hypot(d.punkte[b] - d.punkte[a], d.punkte[b + 1] - d.punkte[a + 1], d.punkte[b + 2] - d.punkte[a + 2]); s[j] = acc; }
    p.bogen = s;
  }
  // Myonkammern, durch die ein Myon geflogen ist (Radius 3,2 / 4,0 / 4,9 m, 12 Sektoren)
  S.myonSektor = new Set();
  for (const p of L) {
    if (p.klasse !== 2 || p.pn < 2) continue;
    let ra = 0;
    for (let j = 0; j < p.pn; j++) {
      const o = 3 * (p.p0 + j), x = d.punkte[o], y = d.punkte[o + 1], r = Math.hypot(x, y);
      for (const r0 of [3.2, 4.0, 4.9]) if (ra < r0 && r >= r0) S.myonSektor.add(`${r0}:${Math.floor(((Math.atan2(y, x) + 2 * Math.PI) % (2 * Math.PI)) / (Math.PI / 6))}`);
      ra = r;
    }
  }
  S.teile = L;
}
function farbe(p) {
  const k = p.k;
  if (k === 'e-' || k === 'e+') return FARBE.e;
  if (k === 'mu-' || k === 'mu+') return FARBE.mu;
  if (k === 'tau-' || k === 'tau+') return FARBE.tau;
  if (k === 'gamma') return FARBE.gamma;
  if (k.startsWith('nu')) return FARBE.nu;
  if (k === 'p' || k === 'p~') return FARBE.p;
  if (k === 'K_S' || k.startsWith('Lambda') || k.startsWith('Sigma') || k.startsWith('Xi')) return p.q ? FARBE.had : FARBE.v0;
  if (/^[DB][0+-]/.test(k)) return FARBE.schwer;
  if (!p.q) return FARBE.n;
  return FARBE.had;
}

// ---------------------------------------------------------------- Texte
function knoepfe() {
  const r = S.root; if (!r) return;
  r.querySelectorAll('.co-maschine button').forEach(b => b.classList.toggle('an', +b.dataset.m === S.maschine));
  const sl = r.querySelector('.co-e');
  sl.value = Math.round(1000 * Math.log(S.energie / E_MIN) / Math.log(E_MAX / E_MIN));
  r.querySelector('.co-rtext').textContent = S.fest ? `Strahlenergie (ruhendes ${S.maschine ? 'Proton' : 'Elektron'})` : 'Schwerpunktsenergie √s';
  r.querySelector('.co-rwert').textContent = S.fest ? fEs(S.energie) + ' → √s ' + fEs(S.w) : fEs(S.w) + ' · je Strahl ' + fEs(S.w / 2);
  const t = (sel, an) => { const b = r.querySelector(sel); b.classList.toggle('an', an); b.setAttribute('aria-pressed', an); };
  t('.co-dauer', S.dauer); t('.co-fest', S.fest); t('.co-anr', S.anreichern);
  r.querySelector('.co-dauer').textContent = S.dauer ? 'Halt' : 'Dauerlauf';
  r.querySelector('.co-tempo').textContent = S.tempo ? 'zeigen' : 'sammeln';
  r.querySelector('.co-tempo').title = S.tempo ? 'Dauerlauf zeigt jedes Ereignis (umschalten: schnell sammeln)' : 'Dauerlauf sammelt so schnell wie möglich und zeigt ab und zu ein Ereignis';
  const ch = r.querySelector('.co-chips');
  const liste = PRESETS[S.maschine];
  ch.innerHTML = liste.map(([n, e]) => `<button data-e="${e}" class="${!S.fest && Math.abs(e - S.w) < 1e-6 * e ? 'an' : ''}"><i>${fEs(e, 4)}</i>${n}</button>`).join('');
  ch.querySelectorAll('button').forEach(b => b.addEventListener('click', () => { S.fest = false; S.energie = +b.dataset.e; einstellen(); stoss(1, true); }));
  // grosse Zahl
  const [v, u] = fE(S.w, 4);
  r.querySelector('.co-w').textContent = v; r.querySelector('.co-einheit').textContent = u;
}
function ereignisText() {
  const r = S.root, ev = S.ev; if (!r) return;
  const nr = S.info ? S.info.ereignisse : 0;
  r.querySelector('.co-nr').textContent = `Stoß ${String(nr).padStart(6, '0')} · ${MASCHINEN[S.maschine]}${S.fest ? ' · fester Strahl' : ''}${S.anreichern ? ' · angereichert' : ''} · B ${de(S.info?.b || 2, 0)} T`;
  const tit = r.querySelector('.co-titel');
  if (!ev) { tit.innerHTML = `<em>nichts</em> möglich`; r.querySelector('.co-zeile').textContent = `Unter der Schwelle: Bei √s = ${fEs(S.w)} kann aus ${MASCHINEN[S.maschine]} nichts entstehen.`; return; }
  const titel = ev.endzustand.startsWith('νν') ? `νν̄ <em>– nichts zu sehen</em>` : ev.endzustand === 'elastisch' ? `elastisch <em>– im Strahlrohr</em>` : esc(ev.quelle);
  tit.innerHTML = titel;
  tit.classList.remove('neu'); void tit.offsetWidth; if (!ruhig) tit.classList.add('neu');
  const met = Math.hypot(ev.met[0], ev.met[1]);
  r.querySelector('.co-zeile').innerHTML = `<span class="gl">${esc(ev.gleichung)}</span><span class="mono">${ev.final} Teilchen, davon ${ev.geladen} geladen sichtbar${met > 0.5 ? ` · fehlender Querimpuls ${de(met, 1)} GeV` : ''} · Erhaltung ${ev.abweichung < 1e-12 ? 'exakt' : de(ev.abweichung * 1e9, 2) + '·10⁻⁹'}${ev.w !== S.w ? ` · W = ${fEs(ev.w, 5)}` : ''}</span>`;
}
const esc = s => String(s).replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' }[c]));
function seitenText() {
  const r = S.root; if (!r || !S.info) return;
  // Entdeckungen
  const m = S.info.entdeckt;
  r.querySelector('.co-entd-liste').innerHTML = ENTD.map((e, i) => `<li class="${m & (1 << i) ? 'ja' : ''}" title="${m & (1 << i) ? esc(e.text) : 'noch nicht erzeugt'}"><b>${e.s}</b><small>${e.jahr}</small></li>`).join('');
  const zuletzt = ENTD.filter((e, i) => m & (1 << i)).at(-1);
  r.querySelector('.co-entd-text').innerHTML = zuletzt ? `<b>${zuletzt.s} · ${zuletzt.jahr}</b> ${esc(zuletzt.text)}` : 'Erzeuge die Teilchen, mit denen die Physik das Standardmodell gefunden hat. Tipp: J/ψ bei 3,097 GeV, Z bei 91,19 GeV, Higgs mit e⁺e⁻ ab 216 GeV oder am LHC (anreichern).';
  // Zahlen
  const st = S.stat || { ereignisse: 0, lumi_nb: 0, endzustaende: [] };
  r.querySelector('.co-kenn').innerHTML = `<div><dt>Ereignisse</dt><dd>${st.ereignisse.toLocaleString('de-DE')}</dd></div><div><dt>${S.anreichern ? 'angereichert' : 'Luminosität'}</dt><dd>${S.anreichern ? '–' : fLumi(st.lumi_nb)}</dd></div><div><dt>σ gesamt</dt><dd>${fSigma(S.info.sigmaTot)}</dd></div>`;
  const ez = st.endzustaende.slice(0, 7), mx = ez.length ? ez[0][1] : 1;
  r.querySelector('.co-end').innerHTML = ez.map(([k, n]) => `<li><span>${esc(k)}</span><i><u style="width:${(100 * n / mx).toFixed(1)}%"></u></i><b>${n.toLocaleString('de-DE')}</b></li>`).join('') || '<li class="leer">noch keine Ereignisse</li>';
  // Vergleich Collider / fester Strahl
  const mS = S.info.mStrahl, eKoll = S.w / 2, eFest = S.info.eFest;
  const lo = Math.log10(Math.max(eKoll, 1e-4)), hi = Math.log10(Math.max(eFest, eKoll * 1.0001));
  const skala = x => 100 * (Math.log10(x) - (lo - 1)) / (Math.max(hi, lo + 1) - (lo - 1));
  r.querySelector('.co-balken').innerHTML = `<div class="b1"><span>Collider: zwei Strahlen je</span><i><u style="width:${skala(eKoll).toFixed(1)}%"></u></i><b>${fEs(eKoll)}</b></div>
    <div class="b2"><span>fester Strahl auf ruhendes ${S.maschine ? 'Proton' : 'Elektron'}</span><i><u style="width:${Math.min(100, skala(eFest)).toFixed(1)}%"></u></i><b>${fEs(eFest)}</b></div>`;
  const faktor = eFest / (2 * eKoll);
  r.querySelector('.co-vtext').innerHTML = S.fest
    ? `Fester Strahl: Von ${fEs(S.energie)} Strahlenergie bleiben nur √s = √(2Emc² + 2m²c⁴) = <b>${fEs(S.w)}</b> für neue Teilchen. Der Rest steckt in der Bewegung des Schwerpunkts, denn der Impuls bleibt erhalten: Im Längsschnitt fliegt alles nach vorn.`
    : `Für dasselbe √s = ${fEs(S.w)} bräuchte ein Strahl auf ruhende ${S.maschine ? 'Protonen' : 'Elektronen'} E = (s − 2m²c⁴)/(2mc²) = <b>${fEs(eFest)}</b>, also ${faktor >= 10 ? 'das ' + fmtFaktor(faktor) + '-Fache' : 'etwas mehr als'} beider Strahlen zusammen.`;
  // Kanaele
  const kl = S.kanaele?.kanaele || [];
  r.querySelector('.co-kliste').innerHTML = kl.slice(0, 7).map(c => `<li><span>${esc(c.name)}</span><b>${fSigma(c.sigma_nb)}</b><small>${c.anteil >= 0.001 ? de(100 * c.anteil, c.anteil >= 0.1 ? 0 : 1) + ' %' : '< 0,1 %'} · ${esc(c.herkunft)}</small></li>`).join('') || '<li class="leer">Unter der Schwelle passiert nichts.</li>';
}
const hoch = e => String(e).split('').map(c => c === '-' ? '⁻' : '⁰¹²³⁴⁵⁶⁷⁸⁹'[+c]).join('');
function fmtFaktor(f) { if (f < 1e4) return de(f, 0); const e = Math.floor(Math.log10(f)); return de(f / 10 ** e, 1) + ' · 10' + hoch(e); }
function zeigeEntdeckung(k) {
  const i = ENTD.findIndex(e => e.k === k); if (i < 0) return;
  const e = ENTD[i], t = S.root.querySelector('.co-toast');
  t.innerHTML = `<small>Entdeckt · ${e.jahr}</small><b>${e.s}</b><p>${esc(e.text)}</p>`;
  t.hidden = false; t.classList.remove('rein'); void t.offsetWidth; if (!ruhig) t.classList.add('rein');
  clearTimeout(S.toast); S.toast = setTimeout(() => { t.hidden = true; }, 9000);
}

// ---------------------------------------------------------------- Takt
function takt(t) {
  if (!S.lauf) return;
  try {
    if (S.dauer && S.k) {
      if (S.tempo) { if (t - S.letzteAnzeige > (ruhig ? 1400 : 1100)) stoss(1, true); }
      else {
        // schnell sammeln: ~10 ms je Bild, alle 0,9 s ein Ereignis zeigen
        const t0 = performance.now(); let n = 0;
        while (performance.now() - t0 < 10 && n < 4000) { n += S.k.colStoss(S.maschine ? 2 : 20); }
        const zeigen = t - S.letzteAnzeige > 900;
        if (zeigen) stoss(1, true); else { S.info = S.k.colInfo(); if ((S.tik = (S.tik || 0) + 1) % 6 === 0) { S.stat = S.k.colStatistik(); seitenText(); ereignisText(); zeichneHist(); zeichneKurve(); } }
      }
    }
    if (S.anim.laeuft) { S.anim.T = Math.min(9, 9 * (1 - Math.pow(1 - Math.min(1, (t - S.anim.t0) / 1100), 3))); if (S.anim.T >= 9) S.anim.laeuft = false; S.schmutz = true; }
    if (S.schmutz) zeichne();
  } catch (err) { console.error(err); }
  requestAnimationFrame(takt);
}
function groesse() {
  const d = Math.min(devicePixelRatio || 1, 2);
  for (const c of [S.cv, S.kcv, S.hcv]) { const b = c.getBoundingClientRect(); c.width = Math.max(1, Math.round(b.width * d)); c.height = Math.max(1, Math.round(b.height * d)); }
  S.schmutz = true; zeichne();
}
function zeichne() {
  if (!S.cv) return;
  const t0 = performance.now();
  zeichneDetektor(S.cv.getContext('2d'), S.cv.width, S.cv.height, Math.min(devicePixelRatio || 1, 2));
  zeichneKurve(); zeichneHist();
  S.schmutz = false;
  S.zeiten.bild.push(performance.now() - t0); if (S.zeiten.bild.length > 60) S.zeiten.bild.shift();
}

// ---------------------------------------------------------------- Detektor
// Radialmassstab: bis 1,2 m linear (55 % des Radius), Kalorimeter und Myonsystem gestaucht (Darstellungstrick)
function fr(r) { const a = Math.abs(r); const v = a <= 1.2 ? 0.55 * a / 1.2 : a <= 2.7 ? 0.55 + 0.25 * (a - 1.2) / 1.5 : 0.8 + 0.2 * Math.min(1.3, (a - 2.7) / 2.8); return Math.sign(r) * v; }
function fz(z) { const a = Math.abs(z); const v = a <= 3.0 ? 0.6 * a / 3.0 : a <= 3.7 ? 0.6 + 0.12 * (a - 3.0) / 0.7 : 0.72 + 0.28 * Math.min(1.2, (a - 3.7) / 2.8); return Math.sign(z) * v; }
function zeichneDetektor(g, W, H, d) {
  g.setTransform(1, 0, 0, 1, 0, 0);
  g.fillStyle = TINTE; g.fillRect(0, 0, W, H);
  const schmal = W < 700 * d;
  const cx = schmal ? W / 2 : W * 0.58, cy = schmal ? H * 0.55 : H * 0.53;
  const R = Math.min(schmal ? W * 0.47 : W * 0.4, H * (schmal ? 0.42 : 0.45));
  const quer = S.ansicht === 'quer';
  const P = quer ? (x, y) => { const r = Math.hypot(x, y); const f = r > 0 ? fr(r) / r : 0.55 / 1.2; return [cx + x * f * R, cy - y * f * R]; }
    : (z, rho) => [cx + fz(z) * R * (schmal ? 0.98 : 1.32), cy - fr(rho) * R * 0.92];
  g.save();
  if (quer) detektorQuer(g, cx, cy, R, d); else detektorLaengs(g, cx, cy, R, d, schmal);
  // Ereignis
  const T = S.anim.T;
  const L = S.teile || [], pk = S.daten?.punkte;
  if (pk) {
    g.lineCap = 'round'; g.lineJoin = 'round';
    for (const p of L) {
      if (p.pn < 2 || !p.bogen) continue;
      const lok = T - p.start; if (lok <= 0) continue;
      g.strokeStyle = farbe(p);
      const geladen = p.q !== 0;
      g.lineWidth = d * (p.klasse === 2 ? 2.6 : p.klasse === 1 && geladen ? 2.1 : geladen ? 1.4 : 1.2);
      g.globalAlpha = geladen ? (p.klasse === 3 ? 0.82 : 1) : p.klasse === 1 ? 0.85 : 0.75;
      g.setLineDash(p.k === 'gamma' ? [5 * d, 4 * d] : (!geladen ? [1.2 * d, 3.6 * d] : []));
      g.beginPath();
      let letzt = null;
      for (let j = 0; j < p.pn; j++) {
        const o = 3 * (p.p0 + j);
        const [x, y, z] = [pk[o], pk[o + 1], pk[o + 2]];
        let q = quer ? P(x, y) : P(z, Math.sign(y || 1) * Math.hypot(x, y));
        if (p.bogen[j] > lok) {
          // Teilstueck bis zur Front
          const a = 3 * (p.p0 + j - 1), f = (lok - p.bogen[j - 1]) / Math.max(1e-9, p.bogen[j] - p.bogen[j - 1]);
          const xx = pk[a] + (x - pk[a]) * f, yy = pk[a + 1] + (y - pk[a + 1]) * f, zz = pk[a + 2] + (z - pk[a + 2]) * f;
          q = quer ? P(xx, yy) : P(zz, Math.sign(yy || 1) * Math.hypot(xx, yy));
          g.lineTo(q[0], q[1]); letzt = q; break;
        }
        if (j === 0) g.moveTo(q[0], q[1]); else g.lineTo(q[0], q[1]);
        letzt = q;
      }
      g.stroke();
      // Zerfallspunkt
      if (letzt && p.ende === 1 && lok >= p.laenge && p.laenge > 0.002) { g.setLineDash([]); g.globalAlpha = 0.9; g.fillStyle = farbe(p); g.beginPath(); g.arc(letzt[0], letzt[1], 2.2 * d, 0, 7); g.fill(); }
    }
    g.setLineDash([]); g.globalAlpha = 1;
    // Kalorimeter und Myonkammern erst, wenn die Teilchen angekommen sind
    if (T > 1.3) kalorimeter(g, cx, cy, R, d, quer, P, Math.min(1, (T - 1.3) / 1.2));
    // fehlender Querimpuls
    if (S.ev && T > 2) {
      const [mx, my] = S.ev.met, m = Math.hypot(mx, my);
      if (m > 0.5) {
        const lgm = Math.min(1, Math.log10(1 + m) / 3), len = R * (0.25 + 0.6 * lgm) * Math.min(1, (T - 2) / 1.5);
        g.strokeStyle = FARBE.nu; g.lineWidth = 2.4 * d; g.setLineDash([7 * d, 5 * d]);
        const ux = mx / m, uy = my / m;
        const [ax, ay] = quer ? [cx + ux * len, cy - uy * len] : [cx, cy - Math.sign(my) * len * 0.6];
        g.beginPath(); g.moveTo(cx, cy); g.lineTo(ax, ay); g.stroke(); g.setLineDash([]);
        const wv = Math.atan2(ay - cy, ax - cx); g.fillStyle = FARBE.nu; g.beginPath();
        g.moveTo(ax + Math.cos(wv) * 9 * d, ay + Math.sin(wv) * 9 * d); g.lineTo(ax + Math.cos(wv + 2.5) * 9 * d, ay + Math.sin(wv + 2.5) * 9 * d); g.lineTo(ax + Math.cos(wv - 2.5) * 9 * d, ay + Math.sin(wv - 2.5) * 9 * d); g.fill();
        g.font = `600 ${11 * d}px "Cascadia Mono",Consolas,monospace`; g.fillText(`ν? ${de(m, 1)} GeV`, ax + 12 * d, ay + 4 * d);
      }
    }
    // Beschriftung energiereicher Leptonen und Photonen
    if (T > 1.8) {
      g.font = `700 ${11.5 * d}px "Cascadia Mono",Consolas,monospace`;
      const kand = L.filter(p => p.final && p.pn >= 2 && (p.klasse === 2 || p.klasse === 1) && Math.hypot(p.px, p.py, p.pz) > Math.max(1, S.w * 0.04)).sort((a, b) => b.e - a.e).slice(0, 6);
      for (const p of kand) {
        const o = 3 * (p.p0 + p.pn - 1); const [x, y, z] = [pk[o], pk[o + 1], pk[o + 2]];
        const q = quer ? P(x, y) : P(z, Math.sign(y || 1) * Math.hypot(x, y));
        g.fillStyle = farbe(p); g.globalAlpha = Math.min(1, (T - 1.8) / 0.8);
        const t = `${p.s} ${fEs(p.e, 3)}`; const links = q[0] < cx;
        g.textAlign = links ? 'right' : 'left'; g.fillText(t, q[0] + (links ? -8 : 8) * d, q[1] - 6 * d);
      }
      g.textAlign = 'left'; g.globalAlpha = 1;
    }
  }
  // Stosspunkt
  const blitz = S.anim.laeuft ? Math.max(0, 1 - T / 1.2) : 0;
  g.fillStyle = PINK; g.beginPath(); g.arc(cx, cy, (2.5 + 10 * blitz) * d, 0, 7); g.globalAlpha = 0.3 + 0.7 * (1 - blitz); g.fill(); g.globalAlpha = 1;
  g.restore();
  if (S.lupe && pk) lupe(g, W, H, d, quer);
  // Massstab
  g.font = `600 ${10.5 * d}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = 'rgba(163,161,194,.75)'; g.textAlign = 'right';
  if (W / d < 600) {
    // Handy: unten liegen √s und Ansichtsknoepfe, daher kurz und oben unter der Kopfzeile
    g.font = `600 ${9.5 * d}px "Cascadia Mono",Consolas,monospace`; g.textAlign = 'left';
    g.fillText(quer ? 'Querschnitt · bis 1,2 m maßstäblich, außen gestaucht' : 'Längsschnitt · ρ = ±√(x² + y²)', 14 * d, 100 * d);
  } else
  g.fillText(quer ? 'Querschnitt (Blick entlang der Strahlen) · bis 1,2 m maßstäblich, außen gestaucht' : 'Längsschnitt (Strahlen von links und rechts) · ρ = ±√(x² + y²)', W - 16 * d, H - 14 * d);
  g.textAlign = 'left';
}
function ring(g, cx, cy, r, f, w, d) { g.strokeStyle = f; g.lineWidth = w * d; g.beginPath(); g.arc(cx, cy, r, 0, 7); g.stroke(); }
function detektorQuer(g, cx, cy, R, d) {
  const RR = r => fr(r) * R;
  // Myonsystem: Joch (Flaechen) und Kammern in 12 Sektoren
  g.fillStyle = '#111120'; g.beginPath(); g.arc(cx, cy, RR(5.5), 0, TAU); g.moveTo(cx + RR(2.85), cy); g.arc(cx, cy, RR(2.85), TAU, 0, true); g.fill();
  for (const r0 of [3.2, 4.0, 4.9]) {
    for (let k = 0; k < 12; k++) {
      const a0 = k * Math.PI / 6 + 0.03, a1 = (k + 1) * Math.PI / 6 - 0.03;
      g.strokeStyle = S.myonSektor?.has(`${r0}:${k}`) ? FARBE.mu : '#2b2a45'; g.lineWidth = 5 * d;
      g.beginPath(); g.arc(cx, cy, RR(r0), -a1, -a0); g.stroke();
    }
  }
  // HCAL und ECAL als Ringe aus 72 Tuermen
  g.fillStyle = '#14142a'; g.beginPath(); g.arc(cx, cy, RR(R_HCAL1), 0, TAU); g.moveTo(cx + RR(R_HCAL0), cy); g.arc(cx, cy, RR(R_HCAL0), TAU, 0, true); g.fill();
  g.fillStyle = '#1b1a33'; g.beginPath(); g.arc(cx, cy, RR(1.55), 0, TAU); g.moveTo(cx + RR(1.25), cy); g.arc(cx, cy, RR(1.25), TAU, 0, true); g.fill();
  g.strokeStyle = 'rgba(7,7,13,.9)'; g.lineWidth = 1 * d;
  for (let k = 0; k < 72; k++) { const a = k / 72 * 2 * Math.PI; g.beginPath(); g.moveTo(cx + Math.cos(a) * RR(1.25), cy - Math.sin(a) * RR(1.25)); g.lineTo(cx + Math.cos(a) * RR(2.7), cy - Math.sin(a) * RR(2.7)); g.stroke(); }
  // Solenoid
  ring(g, cx, cy, RR(1.2), '#3a3860', 3, d);
  // Spurkammer: Siliziumlagen und Driftlagen
  for (const r of [0.033, 0.05, 0.088, 0.122, 0.3, 0.37, 0.44, 0.51]) ring(g, cx, cy, RR(r), '#24233d', 0.8, d);
  for (let r = 0.56; r < 1.1; r += 0.045) ring(g, cx, cy, RR(r), '#191830', 0.7, d);
  ring(g, cx, cy, RR(1.1), '#2c2b4a', 1, d);
  ring(g, cx, cy, RR(R_ROHR), '#4b4970', 1.2, d);
  // Beschriftung
  g.font = `600 ${10 * d}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = 'rgba(163,161,194,.55)';
  const lab = (r, t) => { const a = -0.88; g.fillText(t, cx + Math.cos(a) * RR(r) + 4 * d, cy - Math.sin(a) * RR(r)); };
  lab(0.8, 'Spurkammer'); lab(1.4, 'ECAL'); lab(2.15, 'HCAL'); lab(4.45, 'Myonkammern');
}
const TAU = 2 * Math.PI, R_HCAL0 = 1.6, R_HCAL1 = 2.7, R_ROHR = 0.03; // wie kern/src/beschleuniger.rs
function detektorLaengs(g, cx, cy, R, d, schmal) {
  const sx = R * (schmal ? 0.98 : 1.32), sy = R * 0.92;
  const box = (z0, z1, r0, r1, f) => { g.fillStyle = f; for (const s of [1, -1]) { const ya = cy - fr(s * r0) * sy, yb = cy - fr(s * r1) * sy; g.fillRect(cx + fz(z0) * sx, Math.min(ya, yb), (fz(z1) - fz(z0)) * sx, Math.abs(yb - ya)); } };
  box(-6.5, 6.5, 2.85, 5.5, '#111120');
  box(-3.7, 3.7, 1.6, 2.7, '#14142a'); box(-3.7, -3.2, 0, 1.6, '#14142a'); box(3.2, 3.7, 0, 1.6, '#14142a');
  box(-3.2, 3.2, 1.25, 1.55, '#1b1a33'); box(-3.2, -3.0, 0.05, 1.25, '#1b1a33'); box(3.0, 3.2, 0.05, 1.25, '#1b1a33');
  g.strokeStyle = '#2c2b4a'; g.lineWidth = 1 * d;
  for (const s of [1, -1]) {
    g.strokeRect(cx + fz(-3) * sx, cy - fr(s * 1.1) * sy, (fz(3) - fz(-3)) * sx, fr(s * 1.1) * sy - fr(s * 0.03) * sy);
    for (const r of [3.2, 4.0, 4.9]) { g.strokeStyle = '#2b2a45'; g.lineWidth = 4 * d; g.beginPath(); g.moveTo(cx + fz(-6.2) * sx, cy - fr(s * r) * sy); g.lineTo(cx + fz(6.2) * sx, cy - fr(s * r) * sy); g.stroke(); }
    g.strokeStyle = '#3a3860'; g.lineWidth = 3 * d; g.beginPath(); g.moveTo(cx + fz(-3) * sx, cy - fr(s * 1.2) * sy); g.lineTo(cx + fz(3) * sx, cy - fr(s * 1.2) * sy); g.stroke();
  }
  // Strahlrohr und Strahlen
  g.strokeStyle = '#4b4970'; g.lineWidth = 1.2 * d; g.beginPath(); g.moveTo(cx - sx * 1.05, cy); g.lineTo(cx + sx * 1.05, cy); g.stroke();
  g.font = `600 ${10 * d}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = 'rgba(163,161,194,.6)';
  const [a, b] = S.fest ? [S.maschine ? 'p →' : 'e⁺ →', 'Ziel ruht (z = 0)'] : S.maschine === 0 ? ['e⁻ →', '← e⁺'] : S.maschine === 1 ? ['p →', '← p'] : ['p →', '← p̄'];
  g.fillText(a, cx - sx * 1.02, cy - 8 * d); g.textAlign = 'right'; g.fillText(b, cx + sx * 1.02, cy - 8 * d); g.textAlign = 'left';
}
function kalorimeter(g, cx, cy, R, d, quer, P, a) {
  const d0 = S.daten; if (!d0) return;
  const n = d0.ecal.length;
  let mx = 0; for (let k = 0; k < n; k++) mx = Math.max(mx, d0.ecal[k], d0.hcal[k]);
  if (mx <= 0) return;
  const h = e => Math.sqrt(e / mx);
  if (quer) {
    const RR = r => fr(r) * R;
    for (const [arr, r0, r1, f] of [[d0.ecal, 1.25, 1.55, FARBE.gamma], [d0.hcal, 1.6, 2.7, FARBE.n]]) {
      for (let k = 0; k < n; k++) {
        if (arr[k] < 0.02 * mx && arr[k] < 0.3) continue;
        const a0 = k / n * 2 * Math.PI, a1 = (k + 1) / n * 2 * Math.PI;
        const ra = RR(r0), rb = ra + (RR(r1) - ra) * Math.min(1.5, h(arr[k]) * 1.4) * a;
        g.fillStyle = f; g.globalAlpha = 0.35 + 0.6 * h(arr[k]);
        g.beginPath(); g.arc(cx, cy, rb, -a1 + 0.01, -a0 - 0.01); g.arc(cx, cy, ra, -a0 - 0.01, -a1 + 0.01, true); g.fill();
      }
    }
    g.globalAlpha = 1;
  } else {
    // Laengsschnitt: Energie am Austrittspunkt der Teilchen als Kaestchen
    for (const p of S.teile) {
      if (!p.final || p.ende !== 2 || p.pn < 2) continue;
      const o = 3 * (p.p0 + p.pn - 1), pk = d0.punkte;
      const q = P(pk[o + 2], Math.sign(pk[o + 1] || 1) * Math.hypot(pk[o], pk[o + 1]));
      const s = (3 + 14 * Math.sqrt(p.e / mx)) * d * a;
      g.fillStyle = p.klasse === 1 ? FARBE.gamma : FARBE.n; g.globalAlpha = 0.55; g.fillRect(q[0] - s / 2, q[1] - s / 2, s, s);
    }
    g.globalAlpha = 1;
  }
}
function lupe(g, W, H, d, quer) {
  const r = Math.min(W, H) * 0.17, cx = W - r - 18 * d, cy = r + (W < 700 * d ? 150 : 86) * d;
  const halb = S.lupe === 1 ? 0.02 : 0.2; // m
  g.save();
  g.beginPath(); g.arc(cx, cy, r, 0, 7); g.fillStyle = '#0c0c18'; g.fill(); g.strokeStyle = '#3a3860'; g.lineWidth = 1.5 * d; g.stroke(); g.clip();
  const f = r / halb, pk = S.daten.punkte, T = S.anim.T;
  if (!quer) { /* Laengsschnitt auch in der Lupe */ }
  ring(g, cx, cy, Math.min(r * 0.98, 0.03 * f), '#4b4970', 1, d);
  for (const p of S.teile || []) {
    if (p.pn < 2 || !p.bogen) continue;
    const lok = T - p.start; if (lok <= 0) continue;
    g.strokeStyle = farbe(p); g.lineWidth = 1.4 * d; g.setLineDash(p.q ? [] : [1.5 * d, 3 * d]);
    g.beginPath();
    let letzt = null;
    for (let j = 0; j < p.pn; j++) {
      const o = 3 * (p.p0 + j); const x = quer ? pk[o] : pk[o + 2], y = quer ? pk[o + 1] : Math.hypot(pk[o], pk[o + 1]) * Math.sign(pk[o + 1] || 1);
      const q = [cx + x * f, cy - y * f];
      if (j === 0) g.moveTo(q[0], q[1]); else g.lineTo(q[0], q[1]);
      letzt = q;
      if (p.bogen[j] > lok || Math.hypot(x, y) > 2 * halb) break;
    }
    g.stroke();
    if (letzt && p.ende === 1 && lok >= p.laenge) { g.setLineDash([]); g.fillStyle = farbe(p); g.beginPath(); g.arc(letzt[0], letzt[1], 2.4 * d, 0, 7); g.fill(); }
  }
  g.setLineDash([]); g.restore();
  g.font = `700 ${10.5 * d}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = LEISE; g.textAlign = 'center';
  g.fillText(`Vertex-Lupe ±${S.lupe === 1 ? '2 cm' : '20 cm'} (maßstäblich)`, cx, cy + r + 14 * d); g.textAlign = 'left';
}

// ---------------------------------------------------------------- Kurve: R(√s) bzw. σ(√s)
function zeichneKurve() {
  const c = S.kcv; if (!c || !S.k) return;
  const g = c.getContext('2d'), W = c.width, H = c.height, d = Math.min(devicePixelRatio || 1, 2);
  g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, W, H);
  const ee = S.maschine === 0;
  const [x0, x1] = ee ? [0.25, 300] : [5, 15000];
  const key = S.maschine + ':' + W;
  if (S.kurveKey !== key) {
    S.kurveKey = key;
    S.kurve = ee ? [S.k.colKurve(0, 700, x0, x1)] : [3, 4, 5, 6, 7].map(a => S.k.colKurve(a, 260, x0, x1));
  }
  const [y0, y1] = ee ? [0.3, 1e5] : [1e-4, 3e8];
  const L = 44 * d, Rr = 10 * d, T = 10 * d, B = 24 * d;
  const X = x => L + (pos(x) - pos(x0)) / (pos(x1) - pos(x0)) * (W - L - Rr);
  const Y = y => T + (1 - (pos(Math.max(y, y0)) - pos(y0)) / (pos(y1) - pos(y0))) * (H - T - B);
  // Gitter
  g.font = `600 ${10 * d}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = LEISE; g.strokeStyle = 'rgba(163,161,194,.12)'; g.lineWidth = 1;
  for (let e = Math.ceil(pos(x0)); e <= pos(x1); e++) { const x = X(10 ** e); g.beginPath(); g.moveTo(x, T); g.lineTo(x, H - B); g.stroke(); g.textAlign = 'center'; g.fillText(fEs(10 ** e, 1), x, H - 8 * d); }
  g.textAlign = 'right';
  for (let e = Math.ceil(pos(y0)); e <= pos(y1); e += ee ? 1 : 2) { const y = Y(10 ** e); g.beginPath(); g.moveTo(L, y); g.lineTo(W - Rr, y); g.stroke(); g.fillText(ee ? (e <= 2 && e >= 0 ? String(10 ** e) : e < 0 ? de(10 ** e, -e) : '10' + hoch(e)) : fSigma(10 ** e), L - 5 * d, y + 3 * d); }
  g.textAlign = 'left';
  const linie = (k, f, w, strich = []) => { g.strokeStyle = f; g.lineWidth = w * d; g.setLineDash(strich.map(v => v * d)); g.beginPath(); let an = false; for (let i = 0; i < k.x.length; i++) { const y = k.y[i]; if (!(y > 0)) { an = false; continue; } const p = [X(k.x[i]), Y(y)]; if (an) g.lineTo(p[0], p[1]); else g.moveTo(p[0], p[1]); an = true; } g.stroke(); g.setLineDash([]); };
  if (ee) {
    linie(S.kurve[0], CREME, 1.6);
    // Quarkmodell-Stufen
    g.strokeStyle = 'rgba(246,241,231,.3)'; g.setLineDash([3 * d, 4 * d]); g.lineWidth = 1 * d;
    for (const [a, b, v, t, dy] of [[1.25, 3.0, 2, 'uds: 2', 13], [4.2, 9.3, 10 / 3, '+c: 10/3', -5], [11, 60, 11 / 3, '+b: 11/3', 13]]) { g.beginPath(); g.moveTo(X(a), Y(v)); g.lineTo(X(b), Y(v)); g.stroke(); g.fillStyle = 'rgba(246,241,231,.55)'; g.fillText(t, X(a) + 2 * d, Y(v) + dy * d); }
    g.setLineDash([]);
    g.fillStyle = LEISE;
    for (const [m, t] of [[0.7753, 'ρ ω'], [1.0195, 'φ'], [3.0969, 'J/ψ'], [3.6861, 'ψ′'], [9.6, 'Υ'], [91.19, 'Z']]) { g.textAlign = 'center'; g.fillText(t, X(m), T + 10 * d); }
    g.textAlign = 'left';
    // Messpunkte
    for (const p of S.stat?.r || []) {
      const x = X(p.w), y = Y(p.r), ya = Y(Math.max(p.r - p.fehler, y0)), yb = Y(p.r + p.fehler);
      g.strokeStyle = PINK; g.lineWidth = 1.5 * d; g.beginPath(); g.moveTo(x, ya); g.lineTo(x, yb); g.stroke();
      g.fillStyle = PINK; g.beginPath(); g.arc(x, y, 3.2 * d, 0, 7); g.fill();
    }
  } else {
    const fb = [[CREME, 1.6, [], 'σ gesamt'], ['#e056fd', 1.6, [], 'W'], ['#e056fd', 1.4, [5, 4], 'Z'], [FARBE.mu, 1.6, [], 'tt̄'], ['#ffc857', 1.8, [], 'H']];
    S.kurve.forEach((k, i) => linie(k, fb[i][0], fb[i][1], fb[i][2]));
    let yy = T + 12 * d;
    for (const [f, , st, t] of fb) { g.strokeStyle = f; g.lineWidth = 2 * d; g.setLineDash(st.map(v => v * d)); g.beginPath(); g.moveTo(L + 8 * d, yy - 3 * d); g.lineTo(L + 24 * d, yy - 3 * d); g.stroke(); g.setLineDash([]); g.fillStyle = f; g.fillText(t, L + 30 * d, yy); yy += 13 * d; }
  }
  // aktuelle Energie
  const xw = X(S.w);
  if (xw >= L && xw <= W - Rr) {
    g.strokeStyle = PINK; g.lineWidth = 1.5 * d; g.beginPath(); g.moveTo(xw, T); g.lineTo(xw, H - B); g.stroke();
    g.fillStyle = PINK; g.font = `700 ${10.5 * d}px "Cascadia Mono",Consolas,monospace`; g.textAlign = xw > W * 0.7 ? 'right' : 'left';
    g.fillText(ee ? `R = ${de(S.k ? r_jetzt() : 0, 2)}` : `σ = ${fSigma(S.info?.sigmaTot || 0)}`, xw + (xw > W * 0.7 ? -6 : 6) * d, H - B - 6 * d); g.textAlign = 'left';
  }
  const r = S.root;
  r.querySelector('.co-ktitel').innerHTML = ee ? 'R<em>(√s)</em>' : 'σ<em>(√s)</em>';
  r.querySelector('.co-kinfo').textContent = ee ? 'Hadronen / μ⁺μ⁻-Punktquerschnitt · Rechnung (Linie), deine Messung (Punkte)' : `${MASCHINEN[S.maschine]} · Wirkungsquerschnitte (Messwerte, Interpolation: Modell)`;
  r.querySelector('.co-kfuss').textContent = ee ? 'Schmale Spitzen sind mit der Energieunschärfe der Strahlen verschmiert (σ_W = 5·10⁻⁴ · W, Modell).' : 'Ein Higgs auf 10¹⁰ Stöße bei 13 TeV: Darum braucht man Trigger (hier: „anreichern“).';
}
function r_jetzt() { const k = S.kurve?.[0]; if (!k) return 0; let b = 0; for (let i = 0; i < k.x.length; i++) if (Math.abs(Math.log(k.x[i] / S.w)) < Math.abs(Math.log(k.x[b] / S.w))) b = i; return k.y[b]; }

// ---------------------------------------------------------------- Histogramm
function zeichneHist() {
  const c = S.hcv; if (!c || !S.k) return;
  const g = c.getContext('2d'), W = c.width, H = c.height, d = Math.min(devicePixelRatio || 1, 2);
  g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, W, H);
  const h = S.k.colHist(S.hist), N = h.length, lo = -1, hi = 3.5;
  let mx = 0, sum = 0; for (const v of h) { mx = Math.max(mx, v); sum += v; }
  const L = 26 * d, Rr = 14 * d, T = 14 * d, B = 24 * d;
  const X = lm => L + (lm - lo) / (hi - lo) * (W - L - Rr);
  g.font = `600 ${10 * d}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = LEISE; g.strokeStyle = 'rgba(163,161,194,.12)'; g.lineWidth = 1; g.textAlign = 'center';
  for (const m of [0.1, 1, 10, 100, 1000]) { const x = X(Math.log10(m)); g.beginPath(); g.moveTo(x, T); g.lineTo(x, H - B); g.stroke(); g.fillText(fEs(m, 1), x, H - 8 * d); }
  for (const [m, t] of MARKEN) { const x = X(Math.log10(m)); g.fillStyle = 'rgba(163,161,194,.5)'; g.fillText(t, x, T - 2 * d); }
  if (mx > 0) {
    const bw = (W - L - Rr) / N;
    g.fillStyle = CREME;
    for (let k = 0; k < N; k++) { if (!h[k]) continue; const hh = (H - T - B) * Math.sqrt(h[k] / mx); g.fillRect(L + k * bw, H - B - hh, Math.max(1, bw - 0.4 * d), hh); }
    // hoechste Klasse beschriften
    let km = 0; for (let k = 1; k < N; k++) if (h[k] > h[km]) km = k;
    const mm = 10 ** (lo + (hi - lo) * (km + 0.5) / N);
    g.fillStyle = PINK; g.textAlign = 'left'; g.fillText(`Spitze ~${fEs(mm, 3)}`, Math.min(L + km * bw + 6 * d, W - 110 * d), T + 14 * d);
  } else {
    g.fillStyle = LEISE; g.textAlign = 'center'; g.fillText(['Noch keine Myonpaare. Dauerlauf bei J/ψ, Υ oder Z.', 'Noch keine Elektronpaare.', 'Noch keine Photonpaare (je E_T > 20 GeV am LHC).', 'Noch keine vier Leptonen (Higgs, ZZ).'][S.hist], W / 2, H / 2);
  }
  g.textAlign = 'left';
  S.root.querySelector('.co-hinfo').textContent = `${sum.toLocaleString('de-DE')} Paare · Höhe √N · aus gemessenen Impulsen (Auflösung: Modell)${S.maschine === 0 ? ' · direkt erzeugte Paare liegen bei m = √s' : ''}`;
}

// ---------------------------------------------------------------- Start
einbinden();

// ---------------------------------------------------------------- zum Pruefen (Pane evtl. versteckt: rAF steht)
window.atomwerkCollider = {
  S, oeffnen, schliessen,
  setze(o) { Object.assign(S, o); einstellen(); },
  stoss(n = 1) { const k = stoss(n, true); S.anim.T = 99; S.anim.laeuft = false; zeichne(); return { k, ev: S.ev, info: S.info }; },
  /** Stoesse, bis bedingung(ereignis) erfuellt ist (hoechstens max), dann dieses Ereignis zeigen */
  suche(bedingung, max = 30000) {
    let n = 0; for (; n < max; n++) { S.k.colStoss(1); if (bedingung(S.k.colEreignis())) break; }
    S.ev = S.k.colEreignis(); S.daten = S.k.colEreignisDaten(); vorbereiten(); S.anim.T = 99; S.anim.laeuft = false;
    S.info = S.k.colInfo(); S.stat = S.k.colStatistik(); ereignisText(); seitenText(); zeichne(); return { n, ev: S.ev };
  },
  sammeln(n = 1000) { const t0 = performance.now(); let k = 0; while (k < n) k += S.k.colStoss(Math.min(200, n - k)) || 1; const ms = performance.now() - t0; stoss(1, true); S.anim.T = 99; S.anim.laeuft = false; zeichne(); return { ms, jeStoss: ms / n, stat: S.stat }; },
  zeiten: () => Object.fromEntries(Object.entries(S.zeiten).map(([k, v]) => [k, v.length ? +(v.reduce((a, b) => a + b, 0) / v.length).toFixed(3) : null])),
  /** Bild als JPEG-dataURL: 'ereignis' (Detektor mit Kopfzeile) oder 'r' (Kurve und Histogramm) */
  bild(welche = 'ereignis', q = 0.9) {
    const d = Math.min(devicePixelRatio || 1, 2), c = document.createElement('canvas'), g = c.getContext('2d');
    if (welche === 'ereignis') {
      c.width = S.cv.width; c.height = S.cv.height; g.drawImage(S.cv, 0, 0); g.scale(d, d);
      g.fillStyle = PINK; g.font = '700 12px "Cascadia Mono",Consolas,monospace'; g.fillText(S.root.querySelector('.co-nr').textContent.toUpperCase(), 28, 36);
      g.fillStyle = CREME; g.font = '800 58px Bahnschrift,"Segoe UI",sans-serif'; g.fillText(S.ev ? S.ev.quelle : '', 26, 96);
      g.font = '600 13px "Cascadia Mono",Consolas,monospace'; g.fillStyle = '#d9d6ea'; g.fillText(S.ev ? S.ev.gleichung : '', 28, 124);
      g.fillStyle = PINK; g.font = '800 92px Bahnschrift,"Segoe UI",sans-serif'; const [v, u] = fE(S.w, 4); g.fillText(v, 24, S.cv.height / d - 34); const wv = g.measureText(v).width;
      g.font = '700 18px "Cascadia Mono",Consolas,monospace'; g.fillText(u + '  √s', 34 + wv, S.cv.height / d - 38);
    } else {
      const W = S.kcv.width + S.hcv.width + 30 * d, H = Math.max(S.kcv.height, S.hcv.height) + 90 * d; c.width = W; c.height = H;
      g.fillStyle = TINTE; g.fillRect(0, 0, W, H); g.drawImage(S.kcv, 0, 70 * d); g.drawImage(S.hcv, S.kcv.width + 30 * d, 70 * d); g.scale(d, d);
      g.fillStyle = CREME; g.font = '800 34px Bahnschrift,"Segoe UI",sans-serif'; g.fillText(S.maschine === 0 ? 'R(√s): Quarks zählen' : 'σ(√s)', 14, 40);
      g.fillStyle = PINK; g.font = '700 12px "Cascadia Mono",Consolas,monospace'; g.fillText(`Linie: Rechnung · Punkte: Messung aus ${S.stat?.ereignisse?.toLocaleString('de-DE') || 0} Stößen`, 14, 60);
      g.fillStyle = CREME; g.font = '800 26px Bahnschrift,"Segoe UI",sans-serif'; g.fillText('invariante Masse ' + HIST_NAMEN[S.hist][1], S.kcv.width / d + 44, 40);
    }
    return c.toDataURL('image/jpeg', q);
  },
};
