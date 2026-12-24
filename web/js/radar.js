// Radar Lab (Stufe 3): Rueckstreuquerschnitt (RCS) von Formen, Radargleichung, Radarschirm.
// Die Streuphysik rechnet der Rust-Kern (kern/src/radar.rs, Block "// === Radar ===" in kern.js): Flaechen nach der
// physikalischen Optik, Kantenbeugung nach Ufimzew, Mehrfachreflexion. Diese Datei zeichnet nur, rechnet die
// Radargleichung (Lehrbuchformel) und baut den Schirm. Rauschen, Antennenkeule und Entdeckungsschwelle sind Modell.
// Eigene WASM-Instanz wie die Wellenwanne; bindet sich selbst in die Navigation ein (Knopf #nav-radar).
import { ladeKern } from './kern.js';

const $ = id => document.getElementById(id);
const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
const de = (v, n = 1) => (Number.isFinite(v) ? v : 0).toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n }).replace('-', '−');
const C0 = 299792458, K_B = 1.380649e-23, T0 = 290, RAD = Math.PI / 180;
const LIME = '#c8ff4d', CREME = '#f6f1e7', LEISE = '#a9a8d6';
const VGL_FARBEN = [CREME, '#8fb4d6', LEISE];
const lg = x => Math.log10(Math.max(x, 1e-30));
const dbsm = s => 10 * lg(s);

// ---------------------------------------------------------------- Vorlagen (Nummern = radarKoerper(vorlage, ...))
const VORLAGEN = [
  { nr: '01', titel: 'Ebene <em>Platte</em>', g: 1, groesse: 'Kantenlänge',
    kurz: 'Ein Spiegel für Radarwellen. Steht sie senkrecht zum Strahl, kommt ein riesiges Echo zurück; wenige Grad daneben ist es fast weg.',
    text: `<p>Eine leitende Platte wirkt wie ein Spiegel. Trifft die Welle senkrecht auf, strahlen alle Flächenstücke phasengleich zurück, und es gilt <b>σ = 4π A² / λ²</b>. σ wächst mit dem <b>Quadrat</b> der Fläche, weil sich die Felder aller Flächenstücke addieren und nicht ihre Leistungen.</p>
      <p>Kippt die Platte um θ, laufen die Wellen zu den Rändern verschieden weit, hin und zurück. Wie beim Einzelspalt löschen sie sich aus, wenn der Gangunterschied <b>2a · sin θ = λ</b> erreicht: Die Hauptkeule ist nur etwa λ / (2a) breit. Daneben liegen Nebenkeulen, die Spitzen bei 90° kommen von den Kanten.</p>` },
  { nr: '02', titel: 'Die <em>Kugel</em>', g: 1, groesse: 'Durchmesser',
    kurz: 'Von allen Seiten gleich: Eine große Metallkugel hat σ = π r², genau ihre Schattenfläche. Damit eicht man Radaranlagen.',
    text: `<p>Bei einer Kugel steht immer genau ein kleiner Fleck senkrecht zum Strahl, egal von wo das Radar schaut. Ist sie groß gegen die Wellenlänge (Umfang 2πr ≫ λ), wird <b>σ = π r²</b>, unabhängig von λ (optischer Bereich).</p>
      <p>Für kleine Kugeln (2πr ≪ λ) gilt die <b>Rayleigh-Streuung σ ∝ r⁶ / λ⁴</b>: Regentropfen leuchten deshalb im X-Band viel heller als im L-Band. Dazwischen liegt der Mie-Bereich, in dem σ schwankt, weil eine Kriechwelle um die Kugel läuft und sich mit der Spiegelung überlagert.</p>` },
  { nr: '03', titel: 'Metall<em>zylinder</em>', g: 2, groesse: 'Länge',
    kurz: 'Von der Seite ein heller Strich, von vorn fast nichts: Ein Zylinder spiegelt nur in einer Ebene.',
    text: `<p>Längs der Achse ist der Zylinder gerade wie eine Platte, quer dazu gekrümmt wie eine Kugel. Von der Breitseite gilt <b>σ = 2π r L² / λ</b>: quadratisch in der Länge wie die Platte, aber nur linear im Radius wie die Kugel. Dreht er sich aus der Breitseite, fällt σ so schnell ab wie bei einer Platte der Länge L.</p>
      <p>Von der Stirnseite sieht das Radar eine Kreisscheibe, also wieder eine Platte: σ = 4π (πr²)² / λ². Der Durchmesser ist hier ein Viertel der Länge.</p>` },
  { nr: '04', titel: 'Winkel<em>reflektor</em>', g: 1, groesse: 'Kantenlänge',
    kurz: 'Zwei Platten im rechten Winkel werfen die Welle über zwei Spiegelungen zurück, und zwar über einen breiten Winkelbereich.',
    text: `<p>Zwei aufeinander senkrechte Spiegel schicken jeden Strahl, der senkrecht zur Knickkante einfällt, <b>genau in die Einfallsrichtung zurück</b>: nach zwei Reflexionen, wie ein Billardball aus einer Ecke. Das Echo bleibt deshalb über rund ±45° groß, nicht nur bei einem Winkel. Für zwei Platten a × b gilt in der Mitte <b>σ ≈ 8π a² b² / λ²</b>.</p>
      <p>Für Tarnformen sind rechte Winkel darum tabu: Flügel und Rumpf, Leitwerk und Rumpf bilden solche Ecken. Die doppelte Spiegelung dreht die Phase bei HH und VV verschieden, daran erkennen polarimetrische Radare Winkelreflektoren.</p>` },
  { nr: '05', titel: 'Tripel<em>spiegel</em>', g: 0.3, groesse: 'Kantenlänge',
    kurz: 'Drei Spiegel wie die Ecke eines Zimmers: Jeder Strahl kommt nach drei Reflexionen genau zurück, aus fast jeder Richtung des Viertelraums.',
    text: `<p>Drei aufeinander senkrechte Spiegel kehren jede der drei Richtungskomponenten des Strahls einmal um, insgesamt also die Richtung selbst: <b>Retroreflexion</b>. Für dreieckige Flächen der Kantenlänge a ist das Maximum <b>σ = 4π a⁴ / (3 λ²)</b>, in Richtung der Raumdiagonale.</p>
      <p>Schon 30 cm Kantenlänge geben im X-Band fast 40 m², so viel wie ein großes Flugzeug. Bojen, Rettungsinseln und Segelboote tragen darum Radarreflektoren; auf dem Mond stehen Tripelspiegel für Laserlicht.</p>` },
  { nr: '06', titel: 'Facetten<em>körper</em>', g: 10, groesse: 'Länge',
    kurz: 'Schräge, ebene Flächen spiegeln das Radar zur Seite weg. Was zurückkommt, stammt fast nur von den Kanten, gebündelt in wenige schmale Spitzen.',
    text: `<p>Jede Fläche ist so geneigt, dass ihre Normale für ein Radar von vorn oder von der Seite nie zum Sender zeigt. Die Spiegelung geht am Sender vorbei, wie Sonnenlicht an einer schrägen Glasfassade. Übrig bleibt die schwache <b>Beugung an den Kanten</b>.</p>
      <p>Die Kanten zeigen in nur wenige Richtungen (Rautenform in der Draufsicht). Eine gerade Kante streut nur dann stark zurück, wenn der Strahl senkrecht auf sie trifft. So bündelt sich das Restecho in einige schmale Spitzen im Polardiagramm; dazwischen ist es sehr leise, und auf dem Schirm blitzt das Ziel nur kurz auf.</p>` },
  { nr: '07', titel: 'Runder <em>Rumpf</em>', g: 10, groesse: 'Länge',
    kurz: 'Gleich groß wie der Facettenkörper, aber glatt gewölbt: Irgendein Fleck steht immer senkrecht zum Strahl, das Echo reißt nie ab.',
    text: `<p>Eine gewölbte Fläche hat für jede Richtung einen <b>Glanzpunkt</b>, an dem sie senkrecht zum Strahl steht. Nach der physikalischen Optik liefert er <b>σ ≈ π R₁ R₂</b> mit den beiden Krümmungsradien dort (bei der Kugel π r²). Dieser Beitrag hängt nicht von λ ab und verschwindet aus keiner Richtung.</p>
      <p>Darum gibt ein rundlicher Rumpf rundherum ein kräftiges, gleichmäßiges Echo. Der Facettenkörper ist im Mittel viel leiser, dafür in wenigen Richtungen hell.</p>` },
  { nr: '08', titel: 'Spitzer <em>Kegel</em>', g: 2, groesse: 'Länge',
    kurz: 'Von vorn fast unsichtbar, von hinten ein Spiegel: Die Spitze streut kaum zurück, der flache Boden dafür so stark wie eine Platte.',
    text: `<p>Von vorn steht keine Fläche senkrecht zum Strahl. Die Spitze selbst streut nach der physikalischen Optik nur winzig (σ ∝ λ²). Was zurückkommt, stammt fast ganz vom <b>Rand des Bodens</b>, der als Kreiskante beugt (Ufimzew). Darum haben Wiedereintrittskörper und Raketenspitzen Kegelform.</p>
      <p>Von hinten sieht das Radar den Boden als Kreisscheibe: <b>σ = 4π (πr²)² / λ²</b>, wie bei einer Platte. Schräg von vorn blitzt ein heller Strich auf, wenn der Strahl senkrecht auf eine Mantellinie trifft: bei 90° − α von der Spitze aus (α = halber Öffnungswinkel, hier 11,3°, der Radius ist ein Fünftel der Länge).</p>` },
];
const BAENDER = [[0.3, 'VHF', 'Frühwarnung, Weitbereich'], [1, 'UHF', 'Weitbereichsradar'], [2, 'L', 'Luftraumüberwachung'], [4, 'S', 'Flughafen-Rundsicht, Wetter'], [8, 'C', 'Wetterradar'], [12, 'X', 'Schiffsradar, Zielverfolgung'], [18, 'Ku', 'Satelliten, Höhenmesser'], [27, 'K', 'Verkehrsüberwachung'], [40, 'Ka', 'Geschwindigkeitsmessung'], [75, 'V', 'Nahbereich'], [111, 'W', 'Autoradar (77 GHz)']];
const band = ghz => BAENDER.find(b => ghz < b[0]) || BAENDER.at(-1);
const REFERENZ = [[1e-5, 'Insekt'], [0.01, 'Vogel'], [1, 'Mensch'], [100, 'Großraumflugzeug']]; // Lehrbuch-Groessenordnungen (Skolnik), Mikrowellen

const S = {
  k: null, root: null, lauf: false, takt0: 0, warLaeuft: false, pause: false,
  v: 5, g: 10, mat: 0, absorber: -20, eps: 4, ghz: 10, pol: 0, az: 20, el: 0, dreh: !ruhig, drehRate: 6,
  cam: { psi: 0.82, th: 0.5 }, zieh: null, neu: new Set(['alles']), titelNeu: true,
  geo: null, polar: null, vgl: [], vglAuto: true, sigma: 0, anteile: null, zahlTakt: 0,
  gl: { ptkW: 1000, gdb: 33, rkm: 20, bmhz: 1, fdb: 3 },
  ziel: { flug: !ruhig, v: 250, rk: 3000, h: 6000, phi: 0, beta: 50 * RAD, sigma: 0, az: 0, el: 0, rs: 0, vr: 0, pos: [0, 0], kurs: [0, 1] },
  schirm: { an: !ruhig, t: 0, w: 0, trot: 4, keule: 1.5, raffer: 1, na: 720, nr: 320, buf: null, tw: null, map: null, amap: null, img: null, rdisp: 100e3, standbild: false },
  ascope: { t: 0, spur: new Float32Array(360), fenster: 4000 },
  zeiten: { koerper: [], polar: [], fein: [], rcs: [], vgl: [], bild: [], ppi: [] },
};

// ---------------------------------------------------------------- Einbindung in die Navigation
function einbinden() {
  const knopf = $('nav-radar'); if (!knopf) return;
  knopf.addEventListener('click', () => { if (document.body.classList.contains('im-radar')) schliessen(); else oeffnen(); });
  document.querySelector('.haupt')?.addEventListener('click', e => { const b = e.target.closest('button'); if (b && b !== knopf && document.body.classList.contains('im-radar')) schliessen(); }, true);
  addEventListener('keydown', e => {
    if (!document.body.classList.contains('im-radar') || e.target.closest?.('input,select,textarea')) return;
    e.stopImmediatePropagation();
    if (e.key === ' ') { e.preventDefault(); setzePause(!S.pause); }
    if (e.key === 'Escape') schliessen();
  }, true);
}
async function oeffnen() {
  const b = document.body;
  if (b.classList.contains('im-labor')) $('nav-labor')?.click();
  if (b.classList.contains('im-spektrum')) $('nav-spektrum')?.click();
  if (b.classList.contains('im-wanne')) $('nav-wanne')?.click();
  if ($('tafel') && !$('tafel').hidden) $('tafel-zu')?.click();
  const p = $('pause'); S.warLaeuft = !!p && p.textContent.trim() === 'Pause'; if (S.warLaeuft) p.click();
  b.classList.add('im-radar'); $('nav-radar').classList.add('an'); $('nav-radar').textContent = innerWidth < 760 ? 'Kammer' : '← Kammer';
  if (!S.root) bauen();
  S.root.hidden = false;
  if (!S.k) {
    try { S.k = await ladeKern(); } catch (err) { console.error(err); }
    if (!S.k?.radarDa?.()) { S.root.querySelector('.ra-kurz').textContent = 'Der Physik-Kern dieser Fassung kennt das Radar noch nicht (atomwerk.wasm neu bauen).'; S.k = null; return; }
    vorlage(S.v, true);
  }
  groesse();
  if (!S.lauf) { S.lauf = true; S.takt0 = performance.now(); requestAnimationFrame(takt); }
}
function schliessen() {
  if (!document.body.classList.contains('im-radar')) return;
  document.body.classList.remove('im-radar'); if (S.root) S.root.hidden = true; S.lauf = false;
  $('nav-radar').classList.remove('an'); $('nav-radar').textContent = 'Radar Lab';
  const p = $('pause'); if (S.warLaeuft && p && p.textContent.trim() !== 'Pause') p.click(); S.warLaeuft = false;
}

// ---------------------------------------------------------------- Aufbau der Seite
function bauen() {
  const r = S.root = document.createElement('section'); r.className = 'radar'; r.hidden = true; r.setAttribute('aria-label', 'Radar Lab');
  r.innerHTML = `
    <div class="ra-buehne">
      <canvas class="ra-cv" aria-label="Messkammer: Körper auf dem Drehteller. Ziehen dreht die Ansicht."></canvas>
      <div class="ra-kopf"><small class="ra-nr"></small><h1 class="ra-titel"></h1><p class="ra-kurz"></p></div>
      <div class="ra-zahl"><div class="ra-db-zeile"><b class="ra-db">−</b><span>dBsm</span></div><small class="ra-m2"></small></div>
      <div class="ra-anteile" aria-label="Beiträge zum Echo"></div>
      <button class="ra-drehen ra-k" aria-pressed="false">Drehteller</button>
    </div>
    <div class="ra-seite">
      <div class="ra-instr">
        <figure class="ra-fig ra-fig-polar">
          <figcaption><b>σ über dem Azimut</b><span class="ra-pinfo"></span></figcaption>
          <canvas class="ra-polar" aria-label="Polardiagramm des Rückstreuquerschnitts in dBsm"></canvas>
          <div class="ra-legende"></div>
          <div class="ra-vgl"><label><span>Vergleichen mit</span><select class="ra-vgl-wahl" aria-label="Vergleichskurve hinzufügen"></select></label></div>
        </figure>
        <figure class="ra-fig ra-fig-schirm">
          <figcaption><b>Rundsicht<em>schirm</em></b><span class="ra-sinfo"></span></figcaption>
          <canvas class="ra-ppi" aria-label="Radarschirm (Rundsicht): Echo des Ziels über Rauschen"></canvas>
          <canvas class="ra-ascope" aria-label="A-Schirm: Echo über der Entfernung, Antenne folgt dem Ziel"></canvas>
          <div class="ra-schirm-knoepfe"><button class="ra-k ra-flug" aria-pressed="false">Ziel fliegt</button><button class="ra-k ra-schirm-an" aria-pressed="false">Antenne dreht</button><button class="ra-k ra-raffer" title="Zeitraffer für Antenne und Flug (Darstellungstrick)">Echtzeit</button></div>
        </figure>
      </div>
      <aside class="ra-karte">
        <section class="ra-gl">
          <h2>Radar<em>gleichung</em></h2>
          <div class="ra-formel" aria-label="Radargleichung">P<sub>r</sub> = <span class="bruch"><span>P<sub>t</sub> G² λ² σ</span><span>(4π)³ R⁴</span></span></div>
          <div class="ra-gl-regler"></div>
          <dl class="ra-werte"></dl>
          <p class="ra-viertel"></p>
          <canvas class="ra-reich" aria-label="Reichweite über dem Rückstreuquerschnitt"></canvas>
        </section>
        <div class="ra-text"></div>
        <p class="ra-pruef"></p>
        <details class="ra-geschichte"><summary>Warum die ersten Tarnformen eckig waren</summary>
          <p>1962 veröffentlichte der sowjetische Physiker <b>Pjotr Ufimzew</b> in Moskau seine Methode der Randwellen: Zur Spiegelung an den Flächen (physikalische Optik) kommt ein Zusatzstrom an den Kanten, und der lässt sich für gerade Kanten geschlossen ausrechnen. Die Arbeit erschien 1971 auf Englisch.</p>
          <p>Mitte der 1970er Jahre bauten Ingenieure in den USA darauf Rechenprogramme, die das Echo eines Körpers aus ebenen Dreiecksflächen und geraden Kanten vorhersagten. Gekrümmte Flächen schafften die Rechner damals nicht, darum bestanden die ersten Tarnentwürfe ganz aus Facetten. Heute rechnet man auch gewölbte Formen; das Prinzip ist geblieben: Spiegelungen vom Sender weglenken, Kanten in wenige Richtungen bündeln.</p>
        </details>
        <p class="ra-modell"></p>
      </aside>
    </div>
    <div class="ra-leiste">
      <div class="ra-chips" role="tablist" aria-label="Körper"></div>
      <div class="ra-regler"></div>
      <div class="ra-knoepfe"><button class="ra-k ra-pause">Pause</button></div>
    </div>`;
  document.body.append(r);
  S.cv = r.querySelector('.ra-cv'); S.c2 = S.cv.getContext('2d');
  S.pcv = r.querySelector('.ra-polar'); S.pc = S.pcv.getContext('2d');
  S.scv = r.querySelector('.ra-ppi'); S.sc = S.scv.getContext('2d');
  S.acv = r.querySelector('.ra-ascope'); S.ac = S.acv.getContext('2d');
  S.rcv = r.querySelector('.ra-reich'); S.rc = S.rcv.getContext('2d');
  S.poff = document.createElement('canvas'); S.pog = S.poff.getContext('2d');
  const chips = r.querySelector('.ra-chips');
  VORLAGEN.forEach((v, i) => { const b = document.createElement('button'); b.dataset.v = i; b.setAttribute('role', 'tab'); b.innerHTML = `<i>${v.nr}</i>${v.titel.replace(/<\/?em>/g, '')}`; b.onclick = () => vorlage(i); chips.append(b); });
  const wahl = r.querySelector('.ra-vgl-wahl');
  wahl.onchange = () => { const i = +wahl.value; wahl.value = ''; if (i >= 0) vglDazu(i); };
  r.querySelector('.ra-pause').onclick = () => setzePause(!S.pause);
  r.querySelector('.ra-drehen').onclick = () => { S.dreh = !S.dreh; knoepfe(); };
  r.querySelector('.ra-flug').onclick = () => { S.ziel.flug = !S.ziel.flug; knoepfe(); };
  r.querySelector('.ra-schirm-an').onclick = () => { S.schirm.an = !S.schirm.an; if (!S.schirm.an) S.schirm.standbild = false; knoepfe(); };
  r.querySelector('.ra-raffer').onclick = () => { S.schirm.raffer = S.schirm.raffer === 1 ? 5 : 1; knoepfe(); };
  zeiger(); reglerBauen(); glReglerBauen(); knoepfe(); modellText();
  addEventListener('resize', () => { if (!r.hidden) groesse(); });
}
function setzePause(p) { S.pause = p; S.root.querySelector('.ra-pause').textContent = p ? 'Weiter' : 'Pause'; }
function knoepfe() {
  const q = s => S.root.querySelector(s);
  const setz = (b, an, t) => { b.classList.toggle('an', an); b.setAttribute('aria-pressed', an); if (t) b.textContent = t; };
  setz(q('.ra-drehen'), S.dreh, S.dreh ? 'Drehteller dreht' : 'Drehteller steht');
  setz(q('.ra-flug'), S.ziel.flug, S.ziel.flug ? 'Ziel fliegt Kreis' : 'Ziel steht');
  setz(q('.ra-schirm-an'), S.schirm.an, S.schirm.an ? 'Antenne dreht' : 'Standbild');
  q('.ra-raffer').textContent = S.schirm.raffer === 1 ? 'Echtzeit' : 'Zeitraffer ×5';
  q('.ra-raffer').classList.toggle('an', S.schirm.raffer !== 1);
}

// ---------------------------------------------------------------- Regler
function regler(box, liste) {
  box.innerHTML = '';
  for (const r of liste) {
    if (r.wahl) {
      const g = document.createElement('div'); g.className = 'ra-wahl'; g.setAttribute('role', 'group'); if (r.name) g.setAttribute('aria-label', r.name);
      for (const [w, t, tip] of r.wahl) { const b = document.createElement('button'); b.textContent = t; if (tip) b.title = tip; b.dataset.w = w; b.classList.toggle('an', w === r.wert()); b.onclick = () => { r.setze(w); g.querySelectorAll('button').forEach(x => x.classList.toggle('an', x === b)); }; g.append(b); }
      r.el = g; r.aus = () => g.querySelectorAll('button').forEach(x => x.classList.toggle('an', x.dataset.w === String(r.wert())));
      box.append(g); continue;
    }
    const l = document.createElement('label'); l.className = 'ra-r' + (r.klasse ? ' ' + r.klasse : '');
    // log: Regler 0..1000 bildet min..max logarithmisch ab
    const zu = r.log ? v => r.min * (r.max / r.min) ** (v / 1000) : v => v, von = r.log ? x => 1000 * Math.log(x / r.min) / Math.log(r.max / r.min) : x => x;
    l.innerHTML = `<span>${r.name}</span><b></b><input type="range" min="${r.log ? 0 : r.min}" max="${r.log ? 1000 : r.max}" step="${r.log ? 1 : r.step}" aria-label="${r.name.replace(/<[^>]+>/g, '')}">`;
    const i = l.querySelector('input'), o = l.querySelector('b'); i.value = von(r.wert());
    const zeige = () => { o.innerHTML = r.text(r.wert()); };
    i.addEventListener('input', () => { r.setze(zu(+i.value)); zeige(); }); zeige();
    r.aus = () => { i.value = von(r.wert()); zeige(); }; r.el = l; r.input = i;
    box.append(l);
  }
  return liste;
}
function reglerBauen() {
  const neu = w => S.neu.add(w);
  S.regler = regler(S.root.querySelector('.ra-regler'), [
    { name: 'Größe', log: true, min: 0.05, max: 30, wert: () => S.g, text: v => `${VORLAGEN[S.v].groesse} ${v < 1 ? de(v * 100, 0) + ' cm' : de(v, v < 10 ? 1 : 0) + ' m'} · ${de(v / lam(), 0)} λ`, setze: v => { S.g = +v.toPrecision(3); neu('koerper'); } },
    { name: 'Frequenz', log: true, min: 0.1, max: 100, wert: () => S.ghz, text: v => `<i>${band(v)[1]}</i> ${de(v, v < 1 ? 2 : v < 10 ? 1 : 0)} GHz · λ = ${lamText(C0 / (v * 1e9))}`, setze: v => { S.ghz = +v.toPrecision(3); neu('frequenz'); glText(); }, klasse: 'ra-r-f' },
    { name: 'Azimut (Blick des Radars)', min: 0, max: 360, step: 0.5, wert: () => S.az, text: v => `${de(v, 1)}° ${richtung(v)}`, setze: v => { S.az = v; S.dreh = false; knoepfe(); } },
    { name: 'Elevation', min: -30, max: 60, step: 1, wert: () => S.el, text: v => `${de(v, 0)}° ${v > 0 ? 'von oben' : v < 0 ? 'von unten' : 'waagrecht'}`, setze: v => { S.el = v; neu('el'); } },
    { name: 'Material', wahl: [['0', 'Metall', 'idealer Leiter'], ['1', 'Absorber', 'Radarabsorbierende Beschichtung'], ['2', 'Dielektrikum', 'nichtleitender Werkstoff, z. B. GFK']], wert: () => String(S.mat), setze: w => { S.mat = +w; neu('material'); matRegler(); } },
    { name: 'Reflexionsfaktor des Absorbers', min: -40, max: -3, step: 1, wert: () => S.absorber, text: v => `|Γ|² = ${de(v, 0)} dB`, setze: v => { S.absorber = v; neu('material'); }, klasse: 'ra-r-abs' },
    { name: 'Permittivität ε<sub>r</sub>', min: 1.5, max: 20, step: 0.1, wert: () => S.eps, text: v => `${de(v, 1)} · senkrecht |Γ|² = ${de(dbsm(fresnel(v)), 1)} dB`, setze: v => { S.eps = v; neu('material'); }, klasse: 'ra-r-eps' },
    { name: 'Polarisation', wahl: [['0', 'HH', 'horizontal senden und empfangen'], ['1', 'VV', 'vertikal senden und empfangen']], wert: () => String(S.pol), setze: w => { S.pol = +w; neu('pol'); } },
  ]);
  matRegler();
}
function matRegler() {
  for (const r of S.regler) { if (r.klasse === 'ra-r-abs') r.el.hidden = S.mat !== 1; if (r.klasse === 'ra-r-eps') r.el.hidden = S.mat !== 2; }
}
const fresnel = eps => ((Math.sqrt(eps) - 1) / (Math.sqrt(eps) + 1)) ** 2; // Lehrbuch: senkrechter Einfall, verlustfrei
const lam = () => C0 / (S.ghz * 1e9);
const lamText = l => l >= 1 ? de(l, 2) + ' m' : l >= 0.01 ? de(l * 100, l >= 0.1 ? 0 : 1) + ' cm' : de(l * 1000, 1) + ' mm';
const richtung = a => { a = ((a % 360) + 360) % 360; return a < 15 || a > 345 ? 'von vorn' : a > 165 && a < 195 ? 'von hinten' : a > 75 && a < 105 ? 'von links' : a > 255 && a < 285 ? 'von rechts' : ''; };
function reglerTexte() { for (const r of S.regler || []) r.aus?.(); for (const r of S.glRegler || []) r.aus?.(); }

function glReglerBauen() {
  const G = S.gl;
  S.glRegler = regler(S.root.querySelector('.ra-gl-regler'), [
    { name: 'Sendeleistung P<sub>t</sub> (Puls)', log: true, min: 1, max: 5000, wert: () => G.ptkW, text: v => v >= 1000 ? de(v / 1000, 2) + ' MW' : de(v, 0) + ' kW', setze: v => { G.ptkW = v; } },
    { name: 'Antennengewinn G', min: 10, max: 45, step: 0.5, wert: () => G.gdb, text: v => `${de(v, 1)} dBi · Keule ${de(keule(), 1)}°`, setze: v => { G.gdb = v; } },
    { name: 'Entfernung R', log: true, min: 1, max: 400, wert: () => G.rkm, text: v => de(v, v < 10 ? 1 : 0) + ' km', setze: v => { G.rkm = v; } },
    { name: 'Bandbreite B', log: true, min: 0.1, max: 20, wert: () => G.bmhz, text: v => `${de(v, v < 1 ? 2 : 1)} MHz · ΔR = ${de(C0 / (2 * v * 1e6), 0)} m`, setze: v => { G.bmhz = v; } },
    { name: 'Rauschzahl F', min: 0, max: 10, step: 0.1, wert: () => G.fdb, text: v => de(v, 1) + ' dB', setze: v => { G.fdb = v; } },
  ]);
}
// Keulenbreite aus dem Gewinn: Faustformel G ≈ 26 000 / (θ_az · θ_el) (Grad), Faecherkeule θ_el = 6 θ_az (Modell)
const keule = () => Math.max(0.3, Math.min(20, Math.sqrt(26000 / 10 ** (S.gl.gdb / 10) / 6)));

// ---------------------------------------------------------------- Physik steuern (alles ueber den Kern)
function alleSetzen() {
  const k = S.k;
  k.radarMaterial(S.mat, matWert()); k.radarPol(S.pol);
}
const matWert = () => S.mat === 1 ? S.absorber : S.mat === 2 ? S.eps : 0;
function vorlage(i, erzwingen = false) {
  if (i !== S.v || erzwingen) { S.g = VORLAGEN[i].g; S.titelNeu = true; }
  S.v = i; S.neu.add('koerper');
  if (S.vglAuto) { S.vgl = []; if (i === 5) S.vgl.push({ v: 6, g: S.g, db: null, key: '' }); if (i === 6) S.vgl.push({ v: 5, g: S.g, db: null, key: '' }); }
  S.root.querySelectorAll('.ra-chips button').forEach(b => { const an = +b.dataset.v === i; b.classList.toggle('an', an); b.setAttribute('aria-selected', an); });
  vorlageText(); reglerTexte(); vglWahl();
}
function vorlageText() {
  const v = VORLAGEN[S.v], r = S.root;
  r.querySelector('.ra-nr').textContent = `${v.nr} / 0${VORLAGEN.length} · Messkammer`;
  const t = r.querySelector('.ra-titel'); t.innerHTML = v.titel;
  if (S.titelNeu && !ruhig) { t.classList.remove('neu'); void t.offsetWidth; t.classList.add('neu'); } S.titelNeu = false;
  r.querySelector('.ra-kurz').textContent = v.kurz;
  r.querySelector('.ra-text').innerHTML = v.text;
}
/** Parameter in den Kern schreiben und neu rechnen (hoechstens einmal pro Bild) */
function anwenden() {
  if (!S.neu.size) return;
  const n = S.neu; S.neu = new Set();
  const k = S.k, t0 = performance.now();
  k.radarFrequenz(S.ghz); // vor dem Koerper: das Netz gekruemmter Koerper haengt von λ ab (Kern baut dann selbst neu)
  if (n.has('koerper') || n.has('alles')) { k.radarKoerper(S.v, S.g); geoHolen(); for (const c of S.vgl) if (S.vglAuto && (c.v === 5 || c.v === 6)) c.g = S.g; }
  else if (n.has('frequenz')) geoHolen();
  alleSetzen();
  mess(S.zeiten.koerper, performance.now() - t0);
  S.paramGen = (S.paramGen || 0) + 1; auftrag(); pruefText();
}
function geoHolen() {
  const f = Float32Array.from(S.k.radarFacetten()), kn = Float32Array.from(S.k.radarKanten());
  const nf = f.length / 9, nrm = new Float32Array(nf * 3);
  let r = 0, mn = [1e9, 1e9, 1e9], mx = [-1e9, -1e9, -1e9];
  for (let i = 0; i < nf; i++) {
    const o = i * 9, ax = f[o + 3] - f[o], ay = f[o + 4] - f[o + 1], az = f[o + 5] - f[o + 2], bx = f[o + 6] - f[o], by = f[o + 7] - f[o + 1], bz = f[o + 8] - f[o + 2];
    let nx = ay * bz - az * by, ny = az * bx - ax * bz, nz = ax * by - ay * bx; const l = Math.hypot(nx, ny, nz) || 1; nrm[i * 3] = nx / l; nrm[i * 3 + 1] = ny / l; nrm[i * 3 + 2] = nz / l;
    for (let j = 0; j < 9; j += 3) { r = Math.max(r, Math.hypot(f[o + j], f[o + j + 1], f[o + j + 2])); for (let d = 0; d < 3; d++) { mn[d] = Math.min(mn[d], f[o + j + d]); mx[d] = Math.max(mx[d], f[o + j + d]); } }
  }
  S.geo = { f, k: kn, n: nrm, nf, ne: kn.length / 6, r: r || S.g / 2, mn, mx };
}
const polarKey = () => [S.v, S.g, S.mat, matWert(), S.ghz, S.pol, S.el].join('|');
/** Feinheit: rund 3 Punkte je Keule (Keulenabstand ~ λ/(2L)), 720..2880 */
const feinN = L => Math.min(2880, Math.max(720, Math.ceil(12 * Math.PI * L / lam() / 360) * 360));
/** Polardiagramme rechnet ein Web Worker mit eigener Kern-Instanz (radar-rechner.js), gestaffelt grob -> fein */
function rechner() {
  if (S.wk) return S.wk;
  S.wk = new Worker(new URL('./radar-rechner.js', import.meta.url), { type: 'module' });
  S.wk.onmessage = e => {
    const m = e.data; if (m.gen !== S.gen) return;
    if (m.typ === 'fertig') { S.rechnerFertig = true; return; }
    const ziel = m.name === 'h' ? S.polar : S.vgl.find(c => c.id === m.name);
    if (!ziel) return;
    ziel.db = m.db; ziel.n = m.db.length; ziel.feinN = m.n; ziel.prozent = m.prozent; ziel.fertig = m.fertig; ziel.facetten = m.facetten;
    if (m.fertig) mess(m.name === 'h' ? S.zeiten.fein : S.zeiten.vgl, m.ms);
    if (m.name === 'h' && !ziel.erstMs) { ziel.erstMs = performance.now() - ziel.t0; mess(S.zeiten.polar, ziel.erstMs); }
    S.polarDirty = true;
  };
  S.wk.onerror = e => console.error('Radar-Rechner', e.message);
  return S.wk;
}
function auftrag() {
  const key = polarKey(), vk = S.vgl.map(c => c.v + ':' + c.g).join(',');
  if (S.polar?.key === key && S.vglSig === vk) return;
  if (S.polar?.key !== key) S.polar = { key, db: S.polar?.db || null, n: S.polar?.n || 0, feinN: 0, prozent: 0, fertig: false, t0: performance.now(), alt: true };
  S.vglSig = vk; S.gen = (S.gen || 0) + 1; S.rechnerFertig = false;
  S.vgl.forEach((c, i) => { c.id = 'v' + i + ':' + c.v + ':' + c.g; });
  const nh = feinN(2 * (S.geo?.r || S.g / 2));
  rechner().postMessage({ typ: 'auftrag', gen: S.gen, mat: S.mat, wert: matWert(), ghz: S.ghz, pol: S.pol, el: S.el,
    kurven: [{ name: 'h', v: S.v, g: S.g, n: nh }, ...S.vgl.map(c => ({ name: c.id, v: c.v, g: c.g, n: Math.min(1440, feinN(c.g)) }))] });
}
function vglDazu(i) { S.vglAuto = false; if (S.vgl.length >= 3) S.vgl.shift(); S.vgl.push({ v: i, g: i === 5 || i === 6 ? S.g : VORLAGEN[i].g, db: null, key: '' }); vglWahl(); S.polarDirty = true; }
function vglWahl() {
  const w = S.root.querySelector('.ra-vgl-wahl');
  w.innerHTML = '<option value="">Körper wählen …</option>' + VORLAGEN.map((v, i) => i === S.v ? '' : `<option value="${i}">${v.titel.replace(/<\/?em>/g, '')}</option>`).join('');
}
function mess(liste, ms) { liste.push(ms); if (liste.length > 60) liste.shift(); }

// ---------------------------------------------------------------- Takt
function takt(t) {
  if (!S.lauf) return;
  try {
    const dt = Math.min(1 / 20, (t - S.takt0) / 1000); S.takt0 = t;
    schritt(S.pause ? 0 : dt);
    zeichne(t);
  } catch (err) { console.error(err); }
  requestAnimationFrame(takt);
}
function schritt(dt) {
  if (!S.k) return;
  anwenden(); auftrag();
  if (S.dreh && !S.zieh && dt > 0) { S.az = (S.az + S.drehRate * dt) % 360; if ((S.zahlTakt + 1) % 8 === 0) S.regler[2].aus(); } // nicht hochzaehlen: zahlTakt zaehlt nur unten (+1 je Bild), sonst haengt die Paritaet und die Anteile frieren beim Drehen ein
  const t0 = performance.now();
  const sk = S.az.toFixed(2) + '|' + S.el + '|' + S.paramGen; // nur neu rechnen, wenn sich der Blickwinkel geaendert hat
  if (sk !== S.sigKey) { S.sigma = S.k.radarRcs(S.az, S.el); if (S.zahlTakt % 6 === 0 || !S.anteile || !S.dreh) S.anteile = S.k.radarAnteile(S.az, S.el); S.sigKey = sk; }
  flug(dt * S.schirm.raffer);
  mess(S.zeiten.rcs, performance.now() - t0);
  schirmSchritt(dt * S.schirm.raffer);
  if (++S.zahlTakt % 3 === 0) { zahl(); glText(); }
}

// ---------------------------------------------------------------- Ziel im Flug (Ost/Nord/Hoehe in m, Radar im Ursprung)
function flug(dt) {
  const Z = S.ziel, rg = S.gl.rkm * 1000;
  if (Z.flug) Z.phi += Z.v / Z.rk * dt;
  const cx = rg * Math.sin(Z.beta), cy = rg * Math.cos(Z.beta);
  const x = cx + Z.rk * Math.cos(Z.phi), y = cy + Z.rk * Math.sin(Z.phi);
  const ug = Math.hypot(x, y), ux = -x / ug, uy = -y / ug; // Ziel -> Radar (Boden)
  let dx, dy;
  if (Z.flug) { dx = -Math.sin(Z.phi); dy = Math.cos(Z.phi); }
  else { const a = -S.az * RAD; dx = ux * Math.cos(a) - uy * Math.sin(a); dy = ux * Math.sin(a) + uy * Math.cos(a); } // steht: Aspekt = Messkammer-Azimut
  Z.pos = [x, y]; Z.kurs = [dx, dy];
  Z.az = ((Math.atan2(dx * uy - dy * ux, dx * ux + dy * uy) / RAD) + 360) % 360;
  Z.el = -Math.atan2(Z.h, ug) / RAD; // Radar sieht von unten (Querneigung im Kurvenflug nicht beruecksichtigt: Modell)
  Z.rs = Math.hypot(ug, Z.h);
  const vx = Z.flug ? Z.v * dx : 0, vy = Z.flug ? Z.v * dy : 0;
  Z.vr = -(vx * x + vy * y) / Z.rs; // >0: kommt naeher
  const zk = Z.az.toFixed(2) + '|' + Z.el.toFixed(2) + '|' + S.paramGen; if (zk !== Z.key) { Z.sigma = S.k.radarRcs(Z.az, Z.el); Z.key = zk; }
}
/** Radargleichung (Lehrbuch), Leistungen in W */
function bilanz(sigma = S.ziel.sigma, R = S.ziel.rs) {
  const G = S.gl, l = lam(), pt = G.ptkW * 1e3, g = 10 ** (G.gdb / 10);
  const pr = pt * g * g * l * l * sigma / ((4 * Math.PI) ** 3 * R ** 4);
  const n = K_B * T0 * G.bmhz * 1e6 * 10 ** (G.fdb / 10);
  const snrMin = 10 ** (albersheim(0.9, 1e-6) / 10);
  const rmax = s => (pt * g * g * l * l * s / ((4 * Math.PI) ** 3 * n * snrMin)) ** 0.25;
  return { pr, n, snr: pr / n, snrMin, rmax, l };
}
/** Albersheim (1981): noetiges SNR in dB fuer einen Puls, nicht schwankendes Ziel (Modell der Entdeckungsschwelle) */
function albersheim(pd, pfa, n = 1) { const A = Math.log(0.62 / pfa), B = Math.log(pd / (1 - pd)); return -5 * Math.log10(n) + (6.2 + 4.54 / Math.sqrt(n + 0.44)) * Math.log10(A + 0.12 * A * B + 1.7 * B); }

// ---------------------------------------------------------------- Radarschirm (PPI): Rohvideo mit Nachleuchten
function schirmNeu() {
  const P = S.schirm, na = P.na, nr = P.nr, d = 2 * nr;
  P.buf = new Float32Array(na * nr); P.tw = new Float64Array(na).fill(-1e9);
  P.map = new Int32Array(d * d); P.amap = new Int16Array(d * d);
  for (let j = 0; j < d; j++) for (let i = 0; i < d; i++) {
    const x = i + .5 - nr, y = nr - (j + .5), r = Math.hypot(x, y), o = j * d + i;
    if (r >= nr) { P.map[o] = -1; continue; }
    let b = Math.atan2(x, y); if (b < 0) b += 2 * Math.PI; const a = Math.min(na - 1, Math.floor(b / (2 * Math.PI) * na));
    P.map[o] = a * nr + Math.floor(r); P.amap[o] = a;
  }
  P.off = document.createElement('canvas'); P.off.width = P.off.height = d; P.og = P.off.getContext('2d');
  P.img = P.og.createImageData(d, d); P.u32 = new Uint32Array(P.img.data.buffer);
  P.lut = new Uint32Array(256);
  const stops = [[0, [3, 8, 6]], [.18, [14, 46, 22]], [.45, [70, 150, 40]], [.75, [200, 255, 77]], [1, [246, 255, 220]]];
  for (let i = 0; i < 256; i++) {
    const t = i / 255; let a = stops[0], b = stops.at(-1);
    for (let s = 0; s < stops.length - 1; s++) if (t >= stops[s][0] && t <= stops[s + 1][0]) { a = stops[s]; b = stops[s + 1]; break; }
    const f = (t - a[0]) / Math.max(1e-9, b[0] - a[0]), c = a[1].map((v, k) => Math.round(v + (b[1][k] - v) * f));
    P.lut[i] = 0xff000000 | (c[2] << 16) | (c[1] << 8) | c[0];
  }
}
const gauss = () => { let u = 0; while (!u) u = Math.random(); return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * Math.random()); };
/** Leistung (in Einheiten des Rauschens) einer Entfernungszelle: komplexes Gaussrauschen plus Echo (Modell) */
const zelle = snr => { const a = Math.sqrt(snr) + gauss() * Math.SQRT1_2, b = gauss() * Math.SQRT1_2; return a * a + b * b; };
function rdispWahl() { const need = Math.hypot(S.gl.rkm * 1000 + S.ziel.rk, S.ziel.h) * 1.1; return [10e3, 25e3, 50e3, 100e3, 200e3, 400e3].find(r => r >= need) || 400e3; }
function schirmZeile(a, t, ziel) {
  const P = S.schirm, nr = P.nr, o = a * nr, buf = P.buf, dr = P.rdisp / nr;
  for (let r = 0; r < nr; r++) buf[o + r] = hell(-Math.log(1 - Math.random()));
  if (ziel) {
    const bw = (a + .5) / P.na * 360, d = ((bw - ziel.brg + 540) % 360) - 180, g2 = Math.exp(-8 * Math.LN2 * (d / P.keule) ** 2); // Zwei-Wege-Keule, gaussfoermig
    // Leuchtfleck: das Echo (ΔR = c/2B, hier kleiner als eine Zelle) wird auf 5 Zellen verbreitert, damit es sichtbar ist (Darstellungstrick, wie der Fleck einer Bildroehre)
    if (g2 > 1e-4) { const ri = Math.floor(ziel.rg / dr); for (const [d, f] of [[0, 1], [-1, .5], [1, .5], [-2, .15], [2, .15]]) if (ri + d >= 0 && ri + d < nr) buf[o + ri + d] = Math.max(buf[o + ri + d], hell(zelle(ziel.snr * g2 * f))); }
  }
  P.tw[a] = t;
}
const hell = p => Math.max(0, Math.min(1, (10 * Math.log10(Math.max(p, 1e-6)) + 2) / 30));
function zielSchirm() {
  const Z = S.ziel, b = bilanz();
  let brg = Math.atan2(Z.pos[0], Z.pos[1]) / RAD; if (brg < 0) brg += 360;
  return { brg, rg: Z.rs, snr: b.snr }; // Laufzeit misst die Schraegentfernung (wie der A-Schirm), nicht die Bodenentfernung
}
function schirmSchritt(dt) {
  const P = S.schirm; if (!P.buf) schirmNeu();
  P.keule = keule();
  const rd = rdispWahl(); if (rd !== P.rdisp) { P.rdisp = rd; P.buf.fill(0); P.tw.fill(-1e9); P.standbild = false; }
  const t0 = performance.now(), z = zielSchirm();
  if (!P.an) { // Standbild: eine volle Umdrehung auf einmal (reduzierte Bewegung)
    if (!P.standbild || ++P.sbTakt % 90 === 0) { for (let a = 0; a < P.na; a++) schirmZeile(a, P.t, z); P.standbild = true; }
  } else if (dt > 0) {
    const w0 = P.w; P.t += dt; P.w = (P.w + dt / P.trot * 360) % 360;
    let a0 = Math.floor(w0 / 360 * P.na), a1 = Math.floor(P.w / 360 * P.na); if (a1 < a0) a1 += P.na;
    for (let a = a0 + 1; a <= a1; a++) schirmZeile(a % P.na, P.t, z);
  }
  ascopeSchritt(dt, z);
  mess(S.zeiten.ppi, performance.now() - t0);
}
function ascopeSchritt(dt, z) {
  const A = S.ascope; A.t += dt; if (dt > 0 && A.t < 1 / 30) return; A.t = 0;
  const n = A.spur.length, w = A.fenster, dr = C0 / (2 * S.gl.bmhz * 1e6);
  for (let i = 0; i < n; i++) {
    const x = (i / (n - 1) - .5) * 2 * w, tri = Math.max(0, 1 - Math.abs(x) / dr); // Ausgang des Optimalfilters: Dreieck der Breite 2ΔR
    A.spur[i] = zelle(z.snr * tri * tri);
  }
}

// ---------------------------------------------------------------- Zeichnen
function groesse() {
  const d = Math.min(devicePixelRatio || 1, 2);
  const fit = (cv, g) => { const w = cv.clientWidth, h = cv.clientHeight; cv.width = Math.max(1, Math.round(w * d)); cv.height = Math.max(1, Math.round(h * d)); g.setTransform(d, 0, 0, d, 0, 0); return [w, h]; };
  [S.w, S.h] = fit(S.cv, S.c2); [S.pw, S.ph] = fit(S.pcv, S.pc); [S.sw, S.sh] = fit(S.scv, S.sc); [S.aw, S.ah] = fit(S.acv, S.ac); [S.rw, S.rh] = fit(S.rcv, S.rc);
  S.poff.width = S.pcv.width; S.poff.height = S.pcv.height; S.pog.setTransform(d, 0, 0, d, 0, 0);
  S.polarDirty = true;
}
function zeichne(t) {
  if (!S.k || !S.geo) return;
  const t0 = performance.now();
  zeichneBuehne(t); zeichnePolar(); zeichneSchirm(); zeichneAscope(); anteileZeigen();
  mess(S.zeiten.bild, performance.now() - t0);
}
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const radarRichtung = (az = S.az, el = S.el) => [Math.cos(el * RAD) * Math.cos(az * RAD), Math.cos(el * RAD) * Math.sin(az * RAD), Math.sin(el * RAD)];
function kamera() {
  const { psi, th } = S.cam, c = [Math.cos(th) * Math.cos(psi), Math.cos(th) * Math.sin(psi), Math.sin(th)];
  const r = [-c[1], c[0], 0], l = Math.hypot(r[0], r[1]) || 1; r[0] /= l; r[1] /= l;
  const u = [r[1] * c[2] - 0, -r[0] * c[2], r[0] * c[1] - r[1] * c[0]]; // u = c x r
  return { c, r, u };
}
function zeichneBuehne(t) {
  const g = S.c2, w = S.w, h = S.h, G = S.geo, K = kamera(), R = G.r;
  g.clearRect(0, 0, w, h);
  const schmal = w < 600;
  const cx = schmal ? w * .5 : w * .6, cy = schmal ? h * .6 : h * .54, sk = Math.min(w * (schmal ? .9 : .62), h * .8) / (4.2 * R);
  const D = 9 * R;
  const pr = (x, y, z) => { const d = x * K.c[0] + y * K.c[1] + z * K.c[2], s = sk * D / (D - d); return [cx + (x * K.r[0] + y * K.r[1] + z * K.r[2]) * s, cy - (x * K.u[0] + y * K.u[1] + z * K.u[2]) * s, d]; };
  const zf = G.mn[2] - .25 * R;
  // Drehteller und RCS-Blume auf dem Boden der Messkammer (Polarkurve in der Bodenebene, echte Kerndaten)
  const P = S.polar;
  if (P?.db) {
    const { mx: dmax } = polarSpanne(), dmin = dmax - 50, Rf = 2.05 * R;
    g.lineWidth = 1;
    for (const q of [1, .6]) { g.beginPath(); for (let i = 0; i <= 96; i++) { const a = i / 96 * 2 * Math.PI, p = pr(Rf * q * Math.cos(a), Rf * q * Math.sin(a), zf); i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]); } g.strokeStyle = 'rgba(246,241,231,.09)'; g.stroke(); }
    g.beginPath();
    for (let i = 0; i <= P.n; i++) { const a = (i % P.n) / P.n * 2 * Math.PI, rr = Rf * Math.max(0, Math.min(1.08, (P.db[i % P.n] - dmin) / (dmax - dmin))), p = pr(rr * Math.cos(a), rr * Math.sin(a), zf); i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]); }
    g.fillStyle = 'rgba(200,255,77,.07)'; g.fill(); g.strokeStyle = 'rgba(200,255,77,.5)'; g.lineWidth = 1; g.stroke();
  }
  // Koerper: Facetten und Kanten nach Tiefe sortiert (Maleralgorithmus)
  const rr = radarRichtung(), f = G.f, n = G.n, kn = G.k, nf = G.nf, ne = G.ne;
  const tiefe = new Float32Array(nf + ne), idx = new Uint32Array(nf + ne);
  const pp = new Float32Array(f.length);
  for (let i = 0; i < f.length; i += 3) { const p = pr(f[i], f[i + 1], f[i + 2]); pp[i] = p[0]; pp[i + 1] = p[1]; pp[i + 2] = p[2]; }
  for (let i = 0; i < nf; i++) { tiefe[i] = (pp[i * 9 + 2] + pp[i * 9 + 5] + pp[i * 9 + 8]) / 3; idx[i] = i; }
  for (let j = 0; j < ne; j++) { const o = j * 6; tiefe[nf + j] = ((kn[o] + kn[o + 3]) * K.c[0] + (kn[o + 1] + kn[o + 4]) * K.c[1] + (kn[o + 2] + kn[o + 5]) * K.c[2]) / 2 + R * .004; idx[nf + j] = nf + j; }
  const ord = Array.from(idx).sort((a, b) => tiefe[a] - tiefe[b]);
  // Licht von oben rechts vorn, relativ zur Kamera (Zwei-Ton-Schattierung wie im ganzen Atomwerk)
  const L = [0, 1, 2].map(i => K.c[i] * .45 + K.r[i] * .55 + K.u[i] * .75), ll = Math.hypot(...L); L[0] /= ll; L[1] /= ll; L[2] /= ll;
  const mat = S.mat, basisD = mat === 1 ? [22, 24, 30] : [38, 46, 78], basisH = mat === 1 ? [74, 76, 84] : mat === 2 ? [110, 150, 190] : [156, 168, 204];
  // Glanz: Flaechen, deren Normale zum Radar zeigt, spiegeln zurueck. Schaerfe ~ elektrische Groesse 2R/λ: Die Rueckstreu-Keule
  // einer Flaeche der Breite a hat ihre erste Nullstelle bei sin θ = λ/(2a) (hin und zurueck, halb so breit wie beim Senden mit λ/a)
  const krumm = [1, 2, 6, 7].includes(S.v), scharf = Math.min(krumm ? 140 : 4000, Math.max(30, (2 * R / lam()) ** 1.2 * 4)); // gekruemmt: Glanzpunkt mindestens eine Anzeigefacette breit (Darstellung)
  g.lineJoin = 'round';
  for (const o of ord) {
    if (o < nf) {
      const i = o; let nx = n[i * 3], ny = n[i * 3 + 1], nz = n[i * 3 + 2];
      if (nx * K.c[0] + ny * K.c[1] + nz * K.c[2] < 0) { nx = -nx; ny = -ny; nz = -nz; }
      const lam_ = Math.max(0, nx * L[0] + ny * L[1] + nz * L[2]), sp = Math.abs(nx * rr[0] + ny * rr[1] + nz * rr[2]);
      const glanz = mat === 1 ? 0 : Math.min(1, 1.6 * Math.pow(sp, scharf)) * (mat === 2 ? .5 : 1);
      const s = .1 + .9 * lam_ ** 1.3;
      const c = [0, 1, 2].map(k => Math.round((basisD[k] + (basisH[k] - basisD[k]) * s) * (1 - glanz) + [200, 255, 77][k] * glanz));
      const q = i * 9; g.beginPath(); g.moveTo(pp[q], pp[q + 1]); g.lineTo(pp[q + 3], pp[q + 4]); g.lineTo(pp[q + 6], pp[q + 7]); g.closePath();
      const st = `rgba(${c[0]},${c[1]},${c[2]},${mat === 2 ? .62 : 1})`; g.fillStyle = st; g.fill(); if (mat !== 2) { g.strokeStyle = st; g.lineWidth = .7; g.stroke(); }
    } else {
      const j = (o - nf) * 6, a = pr(kn[j], kn[j + 1], kn[j + 2]), b = pr(kn[j + 3], kn[j + 4], kn[j + 5]);
      const tx = kn[j + 3] - kn[j], ty = kn[j + 4] - kn[j + 1], tz = kn[j + 5] - kn[j + 2], tl = Math.hypot(tx, ty, tz) || 1;
      const ct = (tx * rr[0] + ty * rr[1] + tz * rr[2]) / tl, senk = Math.pow(Math.max(0, 1 - ct * ct), Math.min(1500, scharf * .5)); // Kante senkrecht zum Strahl: Kantenecho
      g.strokeStyle = senk > .05 ? `rgba(200,255,77,${(.3 + .7 * senk).toFixed(3)})` : 'rgba(246,241,231,.34)';
      g.lineWidth = senk > .05 ? 1 + 1.6 * senk : .9;
      g.beginPath(); g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]); g.stroke();
    }
  }
  // Radarstrahl: Pfeil aus der Richtung des Radars, ebene Wellenfronten laufen auf den Koerper zu
  const a0 = 3.1 * R, a1 = 1.18 * R, q = [-rr[1], rr[0], 0], ql = Math.hypot(q[0], q[1]); if (ql < 1e-6) { q[0] = 0; q[1] = 1; } else { q[0] /= ql; q[1] /= ql; }
  const P0 = pr(rr[0] * a0, rr[1] * a0, rr[2] * a0), P1 = pr(rr[0] * a1, rr[1] * a1, rr[2] * a1);
  g.strokeStyle = 'rgba(200,255,77,.9)'; g.lineWidth = 2; g.beginPath(); g.moveTo(P0[0], P0[1]); g.lineTo(P1[0], P1[1]); g.stroke();
  const ang = Math.atan2(P1[1] - P0[1], P1[0] - P0[0]); g.fillStyle = LIME; g.beginPath(); g.moveTo(P1[0], P1[1]); g.lineTo(P1[0] - 12 * Math.cos(ang - .38), P1[1] - 12 * Math.sin(ang - .38)); g.lineTo(P1[0] - 12 * Math.cos(ang + .38), P1[1] - 12 * Math.sin(ang + .38)); g.closePath(); g.fill();
  const ph = ruhig || S.pause ? .5 : (t / 1000 * .9) % 1;
  for (let m = 0; m < 4; m++) {
    const s = a1 + (a0 - a1) * ((m + 1 - ph) / 4.2), hl = .42 * R, al = Math.sin(Math.PI * (m + 1 - ph) / 4.2);
    const A = pr(rr[0] * s + q[0] * hl, rr[1] * s + q[1] * hl, rr[2] * s), B = pr(rr[0] * s - q[0] * hl, rr[1] * s - q[1] * hl, rr[2] * s);
    g.strokeStyle = `rgba(200,255,77,${(.55 * al).toFixed(3)})`; g.lineWidth = 1.5; g.beginPath(); g.moveTo(A[0], A[1]); g.lineTo(B[0], B[1]); g.stroke();
  }
  g.font = '600 11.5px "Cascadia Mono",Consolas,monospace'; g.fillStyle = 'rgba(200,255,77,.95)';
  let lx = Math.min(w - 150, Math.max(10, P0[0] + (P0[0] > cx ? 8 : -140))), ly = Math.min(h - 10, Math.max(20, P0[1] - 8));
  const kb = S.root.querySelector('.ra-kopf').getBoundingClientRect(), bb = S.cv.getBoundingClientRect(); if (ly < kb.bottom - bb.top + 6 && lx < kb.right - bb.left) ly = kb.bottom - bb.top + 18;
  g.fillText(`RADAR · ${S.ghz < 1 ? de(S.ghz, 2) : de(S.ghz, 1)} GHz`, lx, ly);
}
function polarSpanne() {
  let mx = -1e9; const P = S.polar;
  if (P?.db) for (let i = 0; i < P.n; i++) mx = Math.max(mx, P.db[i]);
  for (const c of S.vgl) if (c.db) for (let i = 0; i < c.db.length; i++) mx = Math.max(mx, c.db[i]);
  return { mx: Math.ceil((mx + 2) / 10) * 10 };
}
function statistik(db) { const s = Array.from(db).sort((a, b) => a - b); let m = 0; for (const v of db) m += 10 ** (v / 10); return { median: s[s.length >> 1], mittel: dbsm(m / db.length), max: s.at(-1) }; }
function zeichnePolar() {
  const P = S.polar; if (!P?.db) return;
  const w = S.pw, h = S.ph, cx = w / 2, cy = h / 2, R0 = Math.min(w / 2 - 34, h / 2 - 18);
  if (S.polarDirty) {
    S.polarDirty = false;
    const g = S.pog; g.clearRect(0, 0, w, h);
    const { mx } = polarSpanne(), mn = mx - 50, rad = v => R0 * Math.max(0, Math.min(1, (v - mn) / (mx - mn)));
    const pt = (a, r) => [cx - r * Math.sin(a * RAD), cy - r * Math.cos(a * RAD)]; // 0° oben (vorn), Azimut gegen den Uhrzeigersinn
    g.lineWidth = 1; g.font = '600 10.5px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'center';
    for (let d = mn + 10; d <= mx; d += 10) { g.beginPath(); g.arc(cx, cy, rad(d), 0, 7); g.strokeStyle = d === mx ? 'rgba(246,241,231,.25)' : 'rgba(246,241,231,.09)'; g.stroke(); }
    for (let a = 0; a < 360; a += 30) { const [x, y] = pt(a, R0); g.beginPath(); g.moveTo(cx, cy); g.lineTo(x, y); g.strokeStyle = 'rgba(246,241,231,.07)'; g.stroke(); }
    g.fillStyle = 'rgba(169,168,214,.9)';
    for (const [a, t, al] of [[0, '0° vorn', 'center'], [90, '90°', 'right'], [180, '180° hinten', 'center'], [270, '270°', 'left']]) { const [x, y] = pt(a, R0 + 4); g.textAlign = al; g.fillText(t, x + (al === 'right' ? -2 : al === 'left' ? 2 : 0), y + (a === 0 ? -4 : a === 180 ? 12 : 4)); }
    g.textAlign = 'left'; g.fillStyle = 'rgba(169,168,214,.75)';
    for (let d = mn + 10; d <= mx; d += 20) g.fillText(de(d, 0), cx + 3, cy - rad(d) + 11);
    // Draufsicht des Koerpers in der Mitte (Nase oben)
    const G = S.geo, sk = R0 * .16 / G.r; g.fillStyle = 'rgba(246,241,231,.12)';
    for (let i = 0; i < G.nf; i++) { const o = i * 9; g.beginPath(); for (let j = 0; j < 3; j++) { const x = cx - G.f[o + j * 3 + 1] * sk, y = cy - G.f[o + j * 3] * sk; j ? g.lineTo(x, y) : g.moveTo(x, y); } g.fill(); }
    const kurve = (db, farbe, breite, strich) => { g.beginPath(); const n = db.length; for (let i = 0; i <= n; i++) { const [x, y] = pt((i % n) / n * 360, rad(db[i % n])); i ? g.lineTo(x, y) : g.moveTo(x, y); } g.setLineDash(strich); g.strokeStyle = farbe; g.lineWidth = breite; g.stroke(); g.setLineDash([]); };
    S.vgl.forEach((c, i) => { if (c.db) kurve(c.db, VGL_FARBEN[i % 3], 1.2, i === 0 ? [5, 3] : [2, 3]); });
    kurve(P.db, LIME, 1.1, []);
    S.pmx = mx; S.pmn = mn;
    legende();
  }
  const g = S.pc; g.clearRect(0, 0, w, h); g.drawImage(S.poff, 0, 0, w, h);
  // aktueller Blickwinkel
  const rad = v => R0 * Math.max(0, Math.min(1, (v - S.pmn) / (S.pmx - S.pmn))), a = S.az * RAD, v = dbsm(S.sigma);
  g.strokeStyle = 'rgba(200,255,77,.55)'; g.lineWidth = 1; g.setLineDash([3, 3]); g.beginPath(); g.moveTo(cx, cy); g.lineTo(cx - R0 * Math.sin(a), cy - R0 * Math.cos(a)); g.stroke(); g.setLineDash([]);
  const x = cx - rad(v) * Math.sin(a), y = cy - rad(v) * Math.cos(a);
  g.fillStyle = LIME; g.beginPath(); g.arc(x, y, 4.5, 0, 7); g.fill(); g.strokeStyle = '#05080a'; g.lineWidth = 2; g.stroke();
  // Aspekt des fliegenden Ziels (andere Elevation!) als Raute
  const za = S.ziel.az * RAD, zr = R0 * 1.0; g.save(); g.translate(cx - zr * Math.sin(za), cy - zr * Math.cos(za)); g.rotate(Math.PI / 4); g.strokeStyle = CREME; g.lineWidth = 1.2; g.strokeRect(-3.5, -3.5, 7, 7); g.restore();
  const info = S.root.querySelector('.ra-pinfo'), P2 = S.polar;
  info.textContent = !P2.fertig ? ` · rechnet ${Math.round((P2.prozent || 0) * 100)} %` : ` · ${P2.n} Richtungen, El ${de(S.el, 0)}°`;
}
function legende() {
  const st = statistik(S.polar.db), z = (db, farbe, name, i) => { const s = statistik(db); return `<li style="--f:${farbe}"><i></i><span>${name}</span><b>${de(s.median, 1)}</b><b>${de(s.max, 1)}</b>${i >= 0 ? `<button data-i="${i}" aria-label="Kurve entfernen">×</button>` : ''}</li>`; };
  const L = S.root.querySelector('.ra-legende');
  L.innerHTML = `<ul><li class="ra-lk"><i></i><span>dBsm</span><b>Median</b><b>Max</b></li>${z(S.polar.db, LIME, VORLAGEN[S.v].titel.replace(/<\/?em>/g, ''), -1)}${S.vgl.map((c, i) => c.db ? z(c.db, VGL_FARBEN[i % 3], VORLAGEN[c.v].titel.replace(/<\/?em>/g, '') + (c.g !== S.g ? ` (${de(c.g, c.g < 1 ? 2 : 0)} m)` : ''), i) : '').join('')}</ul>`;
  L.querySelectorAll('button').forEach(b => b.onclick = () => { S.vglAuto = false; S.vgl.splice(+b.dataset.i, 1); S.polarDirty = true; });
  S.stat = st;
}
function anteileZeigen() {
  const A = S.anteile; if (!A || S.zahlTakt % 6) return;
  const box = S.root.querySelector('.ra-anteile'), mn = -60, mx = 40;
  const zeile = (name, s, tip) => { const v = dbsm(s), p = Math.max(0, Math.min(100, (v - mn) / (mx - mn) * 100)); return `<div class="ra-an" title="${tip}"><span>${name}</span><i><u style="width:${p.toFixed(1)}%"></u></i><b>${s > 1e-12 ? de(v, 1) : '–'}</b></div>`; };
  box.innerHTML = zeile('Flächen', A.flaechen, 'Spiegelung an den Flächen (physikalische Optik)') + zeile('Kanten', A.kanten, 'Kantenbeugung (Ufimzew)') + zeile('Mehrfach', A.mehrfach, 'Mehrfachreflexion, z. B. in Winkeln') + '<small>Beiträge in dBsm. Sie überlagern sich mit Phase, darum ist die Summe nicht einfach die Summe der Balken.</small>';
}
function zahl() {
  const r = S.root, v = dbsm(S.sigma);
  r.querySelector('.ra-db').textContent = de(v, 1);
  r.querySelector('.ra-m2').innerHTML = `σ = ${m2(S.sigma)} · Azimut ${de(S.az, 0)}° · Elevation ${de(S.el, 0)}° · ${['HH', 'VV'][S.pol]}`;
}
const m2 = s => s >= 100 ? de(s, 0) + ' m²' : s >= 1 ? de(s, 2) + ' m²' : s >= 1e-3 ? de(s * 1e4, 1) + ' cm²' : de(s * 1e6, 2) + ' mm²';
function zeichneSchirm(g = S.sc, w = S.sw, h = S.sh) {
  const P = S.schirm; if (!P.buf) return;
  const d = 2 * P.nr, buf = P.buf, map = P.map, amap = P.amap, out = P.u32, lut = P.lut;
  const dec = new Float32Array(P.na), tau = 2.4; // Nachleuchten des Leuchtschirms (P7, Modell)
  for (let a = 0; a < P.na; a++) dec[a] = P.an ? Math.exp(-(P.t - P.tw[a]) / tau) : .85;
  for (let o = 0; o < d * d; o++) { const m = map[o]; out[o] = m < 0 ? 0 : lut[Math.min(255, (buf[m] * dec[amap[o]] * 255) | 0)]; }
  P.og.putImageData(P.img, 0, 0);
  g.clearRect(0, 0, w, h);
  const s = Math.min(w, h) - 16, x0 = (w - s) / 2, y0 = (h - s) / 2, cx = w / 2, cy = h / 2, R = s / 2;
  g.fillStyle = '#030806'; g.beginPath(); g.arc(cx, cy, R + 4, 0, 7); g.fill();
  g.imageSmoothingEnabled = true; g.drawImage(P.off, x0, y0, s, s);
  // Entfernungsringe und Peilung
  const fs = Math.max(10, Math.round(Math.min(w, h) / 50));
  g.strokeStyle = 'rgba(200,255,77,.16)'; g.lineWidth = 1; g.font = `600 ${fs}px "Cascadia Mono",Consolas,monospace`; g.fillStyle = 'rgba(200,255,77,.6)';
  for (let i = 1; i <= 4; i++) { g.beginPath(); g.arc(cx, cy, R * i / 4, 0, 7); g.stroke(); g.fillText(de(P.rdisp / 4000 * i, (P.rdisp / 4000 * i) % 1 ? 1 : 0) + ' km', cx + R * i / 4 * .707 + 3, cy + R * i / 4 * .707 + fs * .4); }
  for (let a = 0; a < 360; a += 30) { const b = a * RAD; g.beginPath(); g.moveTo(cx + Math.sin(b) * R * .96, cy - Math.cos(b) * R * .96); g.lineTo(cx + Math.sin(b) * R, cy - Math.cos(b) * R); g.stroke(); }
  g.textAlign = 'center'; g.fillText('N', cx, cy - R + fs + 2); g.textAlign = 'left';
  if (P.an) { const b = P.w * RAD; const gr = g.createLinearGradient(cx, cy, cx + Math.sin(b) * R, cy - Math.cos(b) * R); gr.addColorStop(0, 'rgba(200,255,77,.0)'); gr.addColorStop(1, 'rgba(220,255,140,.75)'); g.strokeStyle = gr; g.lineWidth = 1.6; g.beginPath(); g.moveTo(cx, cy); g.lineTo(cx + Math.sin(b) * R, cy - Math.cos(b) * R); g.stroke(); }
  const Z = S.ziel, b = bilanz(), fd = 2 * Z.vr / b.l;
  S.root.querySelector('.ra-sinfo').innerHTML = ` · Ziel ${de(Z.rs / 1000, 1)} km · SNR ${de(10 * lg(b.snr), 1)} dB`;
}
function zeichneAscope(g = S.ac, w = S.aw, h = S.ah) {
  const A = S.ascope, n = A.spur.length; if (!w) return;
  g.clearRect(0, 0, w, h); g.fillStyle = '#030806'; g.fillRect(0, 0, w, h);
  const y = db => h - 14 - (Math.max(-5, Math.min(40, db)) + 5) / 45 * (h - 24);
  g.strokeStyle = 'rgba(246,241,231,.35)'; g.setLineDash([4, 4]); g.lineWidth = 1; const ys = y(10 * lg(bilanz().snrMin)); g.beginPath(); g.moveTo(0, ys); g.lineTo(w, ys); g.stroke(); g.setLineDash([]);
  g.beginPath(); for (let i = 0; i < n; i++) { const x = i / (n - 1) * w, v = y(10 * lg(A.spur[i])); i ? g.lineTo(x, v) : g.moveTo(x, v); } g.strokeStyle = LIME; g.lineWidth = 1.2; g.stroke();
  const Z = S.ziel, b = bilanz(), fd = 2 * Z.vr / b.l;
  g.font = '600 10.5px "Cascadia Mono",Consolas,monospace'; g.fillStyle = 'rgba(200,255,77,.85)';
  g.fillText(`A-Schirm · Antenne folgt dem Ziel · ${de((Z.rs - A.fenster) / 1000, 1)}–${de((Z.rs + A.fenster) / 1000, 1)} km`, 8, 13);
  g.textAlign = 'right'; g.fillStyle = 'rgba(246,241,231,.85)';
  g.fillText(`σ ${de(dbsm(Z.sigma), 1)} dBsm · Aspekt ${de(Z.az, 0)}° · f_D ${fd >= 0 ? '+' : ''}${de(fd / 1000, 2)} kHz`, w - 8, h - 3);
  g.fillStyle = 'rgba(246,241,231,.55)'; g.fillText('Schwelle', w - 8, ys - 4); g.textAlign = 'left';
}

// ---------------------------------------------------------------- Radargleichung: Werte und Reichweitenbild
function glText() {
  if (!S.k || !S.root) return;
  const Z = S.ziel, b = bilanz(), dBm = p => 10 * lg(p * 1e3), rm = b.rmax(Z.sigma), r30 = b.rmax(Z.sigma / 1000), fd = 2 * Z.vr / b.l;
  let kern = '';
  if (S.k.radarEmpfang) { const pk = S.k.radarEmpfang(S.gl.ptkW * 1e3, S.gl.gdb, S.ghz, Z.rs, Z.sigma); kern = Math.abs(pk - dBm(b.pr)) > 0.05 ? ` <em title="Kern weicht ab">Kern ${de(pk, 1)}</em>` : ''; }
  const werte = [
    ['σ im Flug', `${de(dbsm(Z.sigma), 1)} dBsm`], ['Schräg­entfernung', `${de(Z.rs / 1000, 1)} km`],
    ['Empfangen P<sub>r</sub>', `${de(dBm(b.pr), 1)} dBm${kern}`], ['Rauschen kTBF', `${de(dBm(b.n), 1)} dBm`],
    ['Signal / Rauschen', `${de(10 * lg(b.snr), 1)} dB`], ['nötig (P<sub>D</sub> 90 %)', `${de(10 * lg(b.snrMin), 1)} dB`],
    ['Reichweite R<sub>max</sub>', `${de(rm / 1000, rm < 1e4 ? 1 : 0)} km`], ['Doppler f<sub>D</sub> = 2v<sub>r</sub>/λ', `${fd >= 0 ? '+' : ''}${de(fd, 0)} Hz`],
  ];
  const dl = S.root.querySelector('.ra-werte'); dl.innerHTML = werte.map(([a, v]) => `<div><dt>${a}</dt><dd>${v}</dd></div>`).join('');
  dl.children[4].classList.toggle('gut', b.snr >= b.snrMin); dl.children[4].classList.toggle('schlecht', b.snr < b.snrMin);
  S.root.querySelector('.ra-viertel').innerHTML = `Die Entfernung steht in der <b>vierten</b> Potenz: R<sub>max</sub> ∝ σ<sup>1/4</sup>. Wird σ um 30 dB kleiner (ein Tausendstel), sinkt die Reichweite nur von ${de(rm / 1000, 0)} km auf <b>${de(r30 / 1000, 0)} km</b>, also auf 10<sup>−30/40</sup> = ${de(r30 / rm * 100, 1)} %.`;
  reichweiteBild(b, Z.sigma);
}
function reichweiteBild(b, sig) {
  const g = S.rc, w = S.rw, h = S.rh; if (!w) return;
  g.clearRect(0, 0, w, h);
  const s0 = -50, s1 = 30, X = v => 10 + (v - s0) / (s1 - s0) * (w - 20);
  const rs = [s0, s1].map(v => b.rmax(10 ** (v / 10)));
  const r0 = Math.log10(rs[0]), r1 = Math.log10(rs[1]), Y = r => h - 18 - (Math.log10(r) - r0) / (r1 - r0) * (h - 34);
  g.strokeStyle = 'rgba(246,241,231,.12)'; g.lineWidth = 1; g.beginPath(); g.moveTo(10, h - 18); g.lineTo(w - 10, h - 18); g.stroke();
  g.strokeStyle = 'rgba(200,255,77,.55)'; g.lineWidth = 1.5; g.beginPath(); g.moveTo(X(s0), Y(rs[0])); g.lineTo(X(s1), Y(rs[1])); g.stroke();
  g.font = '600 10px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'center';
  REFERENZ.forEach(([s, t], i) => { const v = dbsm(s); if (v < s0 || v > s1) return; const x = X(v), y = Y(b.rmax(s)); g.fillStyle = 'rgba(246,241,231,.7)'; g.beginPath(); g.arc(x, y, 2.5, 0, 7); g.fill(); g.fillStyle = 'rgba(169,168,214,.85)'; g.textAlign = x < 40 ? 'left' : x > w - 60 ? 'right' : 'center'; g.fillText(t, x, i % 2 ? h - 5 : y + 14); });
  const v = Math.max(s0, Math.min(s1, dbsm(sig))), x = X(v), y = Y(b.rmax(10 ** (v / 10)));
  g.fillStyle = LIME; g.beginPath(); g.arc(x, y, 4.5, 0, 7); g.fill();
  g.textAlign = x > w * .7 ? 'right' : 'left'; g.fillText(` ${de(b.rmax(sig) / 1000, 0)} km `, x, y - 8); g.textAlign = 'left';
  g.fillStyle = 'rgba(169,168,214,.7)'; g.fillText('R_max (log) über σ in dBsm · Punkte: Lehrbuch-Größenordnungen', 10, 10);
}

// ---------------------------------------------------------------- Lehrbuch gegen Kern
function pruefText() {
  const k = S.k, l = lam(), g = S.g, el = 0, z = [];
  const zeile = (was, soll, az, elv = el, gilt = '') => { const ist = k.radarRcs(az, elv); z.push(`${was}: Formel <b>${de(dbsm(soll), 1)}</b> dBsm, Kern <b>${de(dbsm(ist), 1)}</b> dBsm (Δ ${de(dbsm(ist) - dbsm(soll), 1)} dB)${gilt}`); };
  if (S.mat !== 0) { S.root.querySelector('.ra-pruef').innerHTML = 'Lehrbuchvergleich gilt für Metall.'; return; }
  const G = S.geo, ex = G.mx.map((m, i) => m - G.mn[i]);
  if (S.v === 0) { const nx = Math.abs(G.n[0]) > .9; zeile('senkrecht, σ = 4πA²/λ²', 4 * Math.PI * g ** 4 / l ** 2, nx ? 0 : 90); }
  if (S.v === 1) { const r = g / 2, ka = 2 * Math.PI * r / l; zeile(`π r² (ka = ${de(ka, 1)})`, Math.PI * r * r, 0); if (k.radarMie) zeile('exakte Mie-Reihe', Math.PI * r * r * k.radarMie(ka), 0); }
  if (S.v === 2) { const r = g / 8; zeile('Breitseite, σ = 2π r L²/λ', 2 * Math.PI * r * g * g / l, ex[0] > ex[1] ? 90 : 0); }
  if (S.v === 3) zeile('Mitte, σ = 8π a²b²/λ²', 8 * Math.PI * g ** 4 / l ** 2, 0);
  if (S.v === 4) zeile('Raumdiagonale, σ = 4π a⁴/(3λ²)', 4 * Math.PI * g ** 4 / (3 * l * l), 0);
  if (S.v === 7) { const r = .2 * g; zeile('Boden von hinten, σ = 4π (πr²)²/λ²', 4 * Math.PI * (Math.PI * r * r) ** 2 / l ** 2, 180); }
  S.root.querySelector('.ra-pruef').innerHTML = z.join('<br>');
}
function modellText() {
  S.root.querySelector('.ra-modell').innerHTML = `<b>Modell.</b> Kern: Flächen nach der physikalischen Optik, Kanten nach Ufimzew (PTD), Mehrfachreflexion; gut, wenn der Körper groß gegen λ ist. Radargleichung ohne Verluste und ohne Erdkrümmung. <b>Schirm:</b> Rauschen als komplexes Gaußrauschen (Rayleigh), Antennenkeule gaußförmig, Schwelle nach Albersheim für einen Puls (P<sub>D</sub> = 90 %, P<sub>FA</sub> = 10⁻⁶), Nachleuchten 2,4 s; Ziel fliegt waagrecht in 6 km Höhe, Querneigung in der Kurve nicht berücksichtigt. Zeitraffer ×5 ist ein Darstellungstrick.`;
}

// ---------------------------------------------------------------- Ziehen dreht die Ansicht
function zeiger() {
  const cv = S.cv;
  cv.addEventListener('pointerdown', e => { S.zieh = { x: e.clientX, y: e.clientY, psi: S.cam.psi, th: S.cam.th }; cv.setPointerCapture(e.pointerId); });
  cv.addEventListener('pointermove', e => { if (!S.zieh) return; S.cam.psi = S.zieh.psi - (e.clientX - S.zieh.x) * .008; S.cam.th = Math.max(.06, Math.min(1.45, S.zieh.th + (e.clientY - S.zieh.y) * .006)); });
  const los = () => { S.zieh = null; }; cv.addEventListener('pointerup', los); cv.addEventListener('pointercancel', los);
  cv.addEventListener('dblclick', () => { S.cam.psi = .82; S.cam.th = .5; });
}

// ---------------------------------------------------------------- zum Pruefen (Pane evtl. versteckt: rAF steht)
window.atomwerkRadar = {
  S, VORLAGEN, vorlage: i => { vorlage(i); schritt(0); }, bilanz, albersheim,
  /** n Bilder rechnen und zeichnen (je 1/60 s) */
  bilder: (n = 1) => { for (let i = 0; i < n; i++) { schritt(1 / 60); zeichne(performance.now()); } return { sigma: S.sigma, db: dbsm(S.sigma), az: S.az, polar: S.polar && (S.polar.n + '/' + S.polar.feinN + (S.polar.fertig ? ' fertig' : '')) }; },
  /** alles fertig rechnen (Feinpolar, Vergleiche) */
  /** warten, bis der Rechner alle Kurven fertig hat (Promise) */
  fertig: async (max = 60000) => { const t0 = performance.now(); schritt(0); while (!S.rechnerFertig && performance.now() - t0 < max) await new Promise(r => setTimeout(r, 50)); S.polarDirty = true; zeichne(performance.now()); return { ms: Math.round(performance.now() - t0), fertig: S.rechnerFertig }; },
  zeiten: () => Object.fromEntries(Object.entries(S.zeiten).map(([k, v]) => [k, v.length ? { mittel: +(v.reduce((a, b) => a + b, 0) / v.length).toFixed(2), max: +Math.max(...v).toFixed(2), n: v.length } : null])),
  setze: o => { Object.assign(S, o); S.neu.add('koerper'); reglerTexte(); vorlageText(); },
  bild: (welche = 'polar', q = .9) => {
    const d = Math.min(devicePixelRatio || 1, 2), c = document.createElement('canvas'), g = c.getContext('2d');
    if (welche === 'polar') {
      const W = S.cv.width + S.pcv.width + 24 * d, H = Math.max(S.cv.height, S.pcv.height + 120 * d); c.width = W; c.height = H;
      g.fillStyle = '#04080c'; g.fillRect(0, 0, W, H); g.drawImage(S.cv, 0, 0); g.drawImage(S.pcv, S.cv.width + 24 * d, 40 * d);
      g.scale(d, d); const v = VORLAGEN[S.v], [a, b] = v.titel.split('<em>');
      g.fillStyle = LIME; g.font = '700 11.5px "Cascadia Mono",Consolas,monospace'; g.fillText(`${v.nr} / 0${VORLAGEN.length} · RADAR LAB · ${de(S.ghz, 1)} GHz · ${['HH', 'VV'][S.pol]} · ${de(S.g, 1)} m`, 24, 34);
      g.fillStyle = CREME; g.font = '800 64px Bahnschrift,"Segoe UI",sans-serif'; g.fillText(a, 22, 96); const wa = g.measureText(a).width;
      g.fillStyle = '#b9d6a0'; g.font = 'italic 400 64px Georgia,serif'; g.fillText((b || '').replace('</em>', ''), 22 + wa, 96);
      g.fillStyle = LIME; g.font = '800 54px Bahnschrift,"Segoe UI",sans-serif'; g.fillText(de(dbsm(S.sigma), 1) + ' dBsm', 22, S.h - 30);
      g.fillStyle = CREME; g.font = '600 12px "Cascadia Mono",Consolas,monospace'; g.fillText(`σ bei Azimut ${de(S.az, 0)}°, Elevation ${de(S.el, 0)}° · Lime: Flächen/Kanten, die gerade zum Radar zurückstreuen`, 24, S.h - 10);
      const x0 = S.w + 24; g.font = '600 12px "Cascadia Mono",Consolas,monospace'; let y = S.ph + 70;
      g.fillStyle = LIME; g.fillText('σ(Azimut) in dBsm, Elevation ' + de(S.el, 0) + '°', x0, 26);
      const zeilen = [[VORLAGEN[S.v].titel.replace(/<\/?em>/g, ''), S.polar.db, LIME], ...S.vgl.filter(c => c.db).map((c, i) => [VORLAGEN[c.v].titel.replace(/<\/?em>/g, ''), c.db, VGL_FARBEN[i % 3]])];
      for (const [n, db, f] of zeilen) { const s = statistik(db); g.fillStyle = f; g.fillText(`${n}: Median ${de(s.median, 1)}, Max ${de(s.max, 1)} dBsm`, x0, y); y += 18; }
    } else {
      const W = 900, H = 1080; c.width = W; c.height = H; g.fillStyle = '#04080c'; g.fillRect(0, 0, W, H);
      g.save(); g.translate(0, 70); zeichneSchirm(g, W, 820); g.restore();
      g.save(); g.translate(20, 905); zeichneAscope(g, W - 40, 150); g.restore();
      const Z = S.ziel, v = VORLAGEN[S.v], [a, b] = v.titel.split('<em>');
      g.fillStyle = LIME; g.font = '700 13px "Cascadia Mono",Consolas,monospace';
      g.fillText(`RUNDSICHT · ${de(S.ghz, 1)} GHz · Pt ${de(S.gl.ptkW / 1000, 1)} MW · G ${de(S.gl.gdb, 0)} dBi · B ${de(S.gl.bmhz, 1)} MHz · F ${de(S.gl.fdb, 0)} dB`, 24, 30);
      g.fillStyle = CREME; g.font = '800 34px Bahnschrift,"Segoe UI",sans-serif'; g.fillText(a, 22, 66); const wa = g.measureText(a).width;
      g.fillStyle = '#b9d6a0'; g.font = 'italic 400 34px Georgia,serif'; g.fillText((b || '').replace('</em>', ''), 22 + wa, 66);
      g.fillStyle = CREME; g.font = '600 13px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'right';
      g.fillText(`Ziel ${de(Z.rs / 1000, 1)} km · σ ${de(dbsm(Z.sigma), 1)} dBsm · SNR ${de(10 * lg(bilanz().snr), 1)} dB`, W - 24, 66); g.textAlign = 'left';
    }
    return c.toDataURL('image/jpeg', q);
  },
};

einbinden();
