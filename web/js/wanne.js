// Wellenwanne: mechanische Wellen zum Anfassen (Stufe 2, "Wellen allgemein").
// Physik komplett im Rust-Kern (kern/src/wasserwellen.rs): 2D-Wellengleichung fuer Wasserwellen (lineare Naeherung, Modell)
// mit c aus der echten Dispersionsrelation, dazu eine Seilwelle mit festem/losem Ende. Eigener Kern (zweite WASM-Instanz),
// damit die Kammer unberuehrt bleibt. Diese Datei bindet sich selbst in die Navigation ein (Knopf #nav-wanne).
import { ladeKern } from './kern.js';

const $ = id => document.getElementById(id);
const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches;
const de = (v, n = 1) => (Number.isFinite(v) ? v : 0).toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n });
const C_SCHALL = 343.2;
const GELB = '#ffd23f', CREME = '#f6f1e7';

// Farbtabelle Wasser: Tiefe Tinte -> Stahlblau -> Knochenweiss (2 Grundtoene, Gelb nur fuer Quellen und Messungen)
const LUT = new Uint32Array(256);
{
  const stops = [[0, [2, 6, 20]], [.32, [8, 22, 52]], [.5, [18, 52, 92]], [.7, [70, 122, 150]], [.88, [196, 214, 210]], [1, [250, 246, 236]]];
  for (let i = 0; i < 256; i++) {
    const t = i / 255; let a = stops[0], b = stops.at(-1);
    for (let s = 0; s < stops.length - 1; s++) if (t >= stops[s][0] && t <= stops[s + 1][0]) { a = stops[s]; b = stops[s + 1]; break; }
    const f = (t - a[0]) / Math.max(1e-9, b[0] - a[0]); const c = a[1].map((v, k) => Math.round(v + (b[1][k] - v) * f));
    LUT[i] = 0xff000000 | (c[2] << 16) | (c[1] << 8) | c[0];
  }
}
const WANDFARBE = 0xff000000 | (66 << 16) | (44 << 8) | 38; // RGB(38,44,66)

const S = {
  k: null, root: null, cv: null, g: null, off: null, og: null, img: null, buf: null,
  dims: null, breite: 0.45, hoehe: 0.30, px: 1, ox: 0, oy: 0, w: 0, h: 0,
  vorlage: 'frei', f: 10, tiefe: 0.005, beta: 0.5, mach: 2, d: 0.06, gegen: false, b: 0.012, gs: 0.05, bug: false,
  a1: 40, h2: 0.001, nSpalt: 6, gg: 0.034, fern: null, fernMax: [],
  tempo: .5, ansicht: 'schatten', rechnung: true, werkzeug: 'tropfen', schluckend: true, zaeh: false,
  pause: false, lauf: false, takt0: 0, halt: 0, mess: {}, messTakt: 0, gain: { s: 1e-9, h: 1e-9, a: 1e-9 },
  seil: { f: 1.0, lose: false, kraft: 8, mu: 0.5, l: 2, amp: 0.02, gamma: 0.2, erreger: true }, seilKurve: null,
  zieh: null, warLaeuft: false, groesse: '',
};

// ---------------------------------------------------------------- Vorlagen
const VORLAGEN = [
  { id: 'frei', nr: '01', titel: 'Wellen<em>wanne</em>', kurz: 'Tippe ins Wasser: Jeder Tropfen schickt einen Ring los. Zwei Ringe laufen einfach durcheinander hindurch.',
    text: `<p>Eine flache Wanne, 5 mm Wasser. Ein Tropfen hebt die Oberfläche kurz an; Schwerkraft und Oberflächenspannung ziehen sie zurück, und die Störung läuft als <b>Kreiswelle</b> nach außen. Das Wasser selbst wandert dabei nicht mit, es schwingt nur auf und ab: Transportiert wird <b>Energie</b>, keine Materie.</p>
      <p>Treffen sich zwei Wellen, addieren sich ihre Auslenkungen einfach (<b>Superposition</b>). Danach laufen beide unverändert weiter.</p>
      <p>Werkzeug <b>Erreger</b>: ein Tauchkörper, der mit der Frequenz f auf und ab wippt. Werkzeug <b>Wand</b>: zeichne Hindernisse und sieh, wie Wellen reflektiert werden.</p>` },
  { id: 'zwei', nr: '02', titel: 'Inter<em>ferenz</em>', kurz: 'Zwei Erreger im gleichen Takt. Wo Berg auf Tal trifft, bleibt das Wasser ruhig: Knotenlinien.',
    text: `<p>Beide Quellen schwingen <b>gleichphasig</b>. An jedem Punkt kommen zwei Wellen an, die verschieden weit gelaufen sind. Ist der <b>Gangunterschied</b> Δs = |r₁ − r₂| ein Vielfaches von λ, verstärken sie sich. Ist er (m + ½)·λ, löschen sie sich aus.</p>
      <p>Die Orte mit gleichem Δs sind <b>Hyperbeln</b> mit den Quellen als Brennpunkten. Die gestrichelten Linien sind gerechnet, das Wasser rechnet der Kern selbst. Schalte auf <b>Amplitude</b>, dann siehst du die ruhigen Streifen dunkel.</p>
      <p>Gegenphasig (eine Quelle um π verschoben) tauschen Maxima und Minima die Plätze: Auf der Mittellinie ist es dann ruhig.</p>` },
  { id: 'doppler', nr: '03', titel: 'Doppler<em>-Effekt</em>', kurz: 'Der Erreger fährt nach rechts. Vor ihm drängen sich die Wellenberge, hinter ihm ziehen sie sich auseinander.',
    text: `<p>Der Erreger schwingt weiter mit f, aber während einer Periode T fährt er die Strecke v·T. Jeder neue Wellenberg startet ein Stück weiter vorn. Vor der Quelle ist der Abstand der Berge darum nur <b>λ' = (c − v)·T</b>, hinter ihr <b>(c + v)·T</b>.</p>
      <p>Ein Beobachter in Ruhe zählt die ankommenden Berge: <b>f' = c / λ' = f · c / (c ∓ v)</b>. Vorn hört er höher, hinten tiefer. Die gelben Striche markieren die Wellenberge, die der Kern im Wasser findet; daraus ist λ' gemessen.</p>
      <p>Bei Schall ist es dieselbe Physik, nur mit c = 343 m/s: das Martinshorn, das beim Vorbeifahren tiefer wird.</p>` },
  { id: 'mach', nr: '04', titel: 'Mach<em>-Kegel</em>', kurz: 'Schneller als die eigene Welle: Die Kreise holen die Quelle nicht mehr ein und bilden einen Keil.',
    text: `<p>Ist v &gt; c, fährt die Quelle aus ihren eigenen Wellen heraus. Alle Kreise, die sie unterwegs ausgesendet hat, berühren zwei gemeinsame Geraden: den <b>Mach-Kegel</b> (in der Wanne ein Keil). Vor ihm ist das Wasser noch völlig in Ruhe.</p>
      <p>In der Zeit t läuft die Welle c·t, die Quelle v·t. Daraus folgt <b>sin α = c / v</b>. Die Mach-Zahl Ma = v / c sagt, wie viel schneller die Quelle ist.</p>
      <p>Auf dem Kegel kommen viele Wellenberge gleichzeitig an. Bei Schall ist das der <b>Überschallknall</b>, bei einem Boot die <b>Bugwelle</b>. Mit „Bug drückt“ schwingt die Quelle nicht, sie schiebt das Wasser nur vor sich her, wie ein Bootsrumpf.</p>` },
  { id: 'spalt', nr: '05', titel: 'Huygens<em> am Spalt</em>', kurz: 'Gerade Wellen treffen auf eine Wand mit Spalt. Dahinter laufen sie im Halbkreis weiter: Beugung.',
    text: `<p>Ein Wellenbalken erzeugt gerade (ebene) Wellen. Nach dem <b>Huygens-Prinzip</b> ist jeder Punkt einer Wellenfront Ausgangspunkt einer neuen kleinen Kreiswelle (Elementarwelle). Die neue Front ist ihre gemeinsame Einhüllende.</p>
      <p>Im Spalt bleiben nur wenige solcher Punkte übrig. Ist der Spalt schmal gegen λ, wirkt er wie <b>eine</b> Punktquelle: Dahinter entsteht ein Halbkreis. Ist er breit, laufen die Wellen fast gerade weiter, nur die Ränder biegen ab.</p>
      <p>Bei breitem Spalt löschen sich die Elementarwellen unter dem Winkel <b>sin θ = λ / b</b> aus: erstes Minimum. Die dünnen Kreise sind die Elementarwellen aus fünf Punkten im Spalt.</p>` },
  { id: 'doppelspalt', nr: '06', titel: 'Doppel<em>spalt</em>', kurz: 'Zwei schmale Spalte werden zu zwei gleichphasigen Quellen. Dahinter: Interferenz wie bei Licht.',
    text: `<p>Jeder der beiden Spalte wirkt nach Huygens wie eine Quelle, und beide schwingen im gleichen Takt, weil dieselbe Welle sie anregt. Hinter der Wand überlagern sich zwei Kreiswellen.</p>
      <p>In Richtung θ ist der Gangunterschied <b>Δs = g · sin θ</b>. Maxima liegen bei <b>g · sin θ = m · λ</b>. Die gestrichelten Strahlen sind diese Richtungen, gerechnet.</p>
      <p>Thomas Young zeigte 1802 genau so, dass Licht eine Welle ist. Im Light Lab kannst du dasselbe mit Licht ausprobieren.</p>` },
  { id: 'brechung', nr: '07', titel: 'Brechung<em> an der Untiefe</em>', kurz: 'Gerade Wellen laufen schräg auf flaches Wasser. Dort werden sie langsamer, kürzer und knicken zum Lot hin ab.',
    text: `<p>Rechts unten liegt eine <b>Untiefe</b> (in echten Wannen eine Glasplatte unter dem Wasser). Im flachen Wasser ist die Welle langsamer: Nach der Dispersionsrelation ist c bei h = 1 mm nur etwa halb so groß wie bei 10 mm. Die Frequenz bleibt gleich, also wird die <b>Wellenlänge kürzer</b>: λ = c / f.</p>
      <p>Trifft die Front schräg auf die Kante, erreicht ein Ende sie früher und wird früher gebremst. Die Front <b>knickt ab</b>, zum Lot hin. Aus der Geometrie (dieselbe Strecke auf der Kante, einmal mit λ₁, einmal mit λ₂ abgefahren) folgt das <b>Brechungsgesetz von Snellius</b>: sin α₁ / sin α₂ = c₁ / c₂.</p>
      <p>Die Winkel in der Tabelle misst der Kern im Wasser selbst: aus der Laufrichtung der Wellenberge vor und hinter der Kante. Ein Teil der Welle wird an der Kante auch <b>reflektiert</b>; vor der Kante überlagern sich darum zwei Wellen, und die Messung von α₁ ist dort um 1–2° unsicher. Bei Licht ist es dasselbe: Glas ist für Licht das „flache Wasser“.</p>` },
  { id: 'gitter', nr: '08', titel: 'Viele <em>Spalte</em>', kurz: 'N Spalte im gleichen Abstand: Die Maxima bleiben an derselben Stelle, werden aber mit jedem Spalt schärfer.',
    text: `<p>Jeder Spalt wird nach Huygens zur Quelle, alle schwingen im gleichen Takt. In Richtung θ ist der Gangunterschied zwischen Nachbarspalten <b>Δs = g · sin θ</b>. Nur wo er ein Vielfaches von λ ist, verstärken sich <b>alle N</b> Wellen: <b>Hauptmaxima bei g · sin θ = k · λ</b>, genau wie beim Doppelspalt.</p>
      <p>Neu ist, was dazwischen passiert: Schon kleine Abweichungen von dieser Richtung lassen die vielen Wellen sich gegenseitig auslöschen. Die Breite eines Hauptmaximums schrumpft wie <b>λ / (N · g)</b>; zwischen zwei Hauptmaxima liegen N − 2 schwache Nebenmaxima.</p>
      <p>Die Kurve unten zeigt, was ein Schirm <b>sehr weit weg</b> sähe. Der Kern zerlegt dazu die Welle direkt hinter dem Gitter in ebene Wellen (Fourier). So trennt ein <b>optisches Gitter</b> mit Hunderten Spalten pro Millimeter die Farben des Lichts sauber auf.</p>` },
  { id: 'seil', nr: '09', titel: 'Stehende <em>Welle</em>', kurz: 'Ein Seil, links ein Erreger. Bei bestimmten Frequenzen schaukelt es sich riesig auf: Resonanz.',
    text: `<p>Die Welle läuft das Seil entlang, wird am Ende reflektiert und überlagert sich mit sich selbst. Am <b>festen Ende</b> kommt sie umgedreht zurück (Phasensprung π), am <b>losen Ende</b> aufrecht. Probier es mit „Puls“.</p>
      <p>Passt ein ganzzahliges Vielfaches von λ/2 genau aufs Seil, verstärken sich hin- und rücklaufende Welle bei jedem Umlauf: eine <b>stehende Welle</b> mit Knoten (Ruhe) und Bäuchen. Das sind die <b>Eigenfrequenzen f<sub>n</sub> = n · c / (2L)</b>, beim losen Ende f<sub>n</sub> = (2n − 1) · c / (4L).</p>
      <p>Die Geschwindigkeit hängt nur am Seil: <b>c = √(F / μ)</b>. Mehr Spannkraft, höhere Töne: So stimmt man eine Gitarre.</p>` },
];
const V = id => VORLAGEN.find(v => v.id === id);

// ---------------------------------------------------------------- Einbindung in die Navigation
function einbinden() {
  const knopf = $('nav-wanne'); if (!knopf) return;
  knopf.addEventListener('click', () => { if (document.body.classList.contains('im-wanne')) schliessen(); else oeffnen(); });
  // andere Ansichten zuerst: Wanne schliessen, bevor deren Knopf wirkt
  document.querySelector('.haupt')?.addEventListener('click', e => { const b = e.target.closest('button'); if (b && b !== knopf && document.body.classList.contains('im-wanne')) schliessen(); }, true);
  // Tasten gehoeren hier der Wanne (die Kammer wuerde sonst mit der Leertaste pausieren)
  addEventListener('keydown', e => {
    if (!document.body.classList.contains('im-wanne') || e.target.closest?.('input,select,textarea')) return;
    e.stopImmediatePropagation();
    if (e.key === ' ') { e.preventDefault(); setzePause(!S.pause); }
    if (e.key === 'Escape') schliessen();
  }, true);
}
async function oeffnen() {
  const b = document.body;
  if (b.classList.contains('im-labor')) $('nav-labor')?.click();
  if (b.classList.contains('im-spektrum')) $('nav-spektrum')?.click();
  if ($('tafel') && !$('tafel').hidden) $('tafel-zu')?.click();
  // Kammer anhalten (und beim Schliessen wieder starten, falls sie lief)
  const p = $('pause'); S.warLaeuft = !!p && p.textContent.trim() === 'Pause'; if (S.warLaeuft) p.click();
  b.classList.add('im-wanne'); $('nav-wanne').classList.add('an'); $('nav-wanne').textContent = innerWidth < 760 ? 'Kammer' : '← Kammer';
  if (!S.k) {
    try { S.k = await ladeKern(); } catch (err) { console.error(err); }
    if (!S.k || !S.k.wanneDa?.()) { bauen(); S.root.querySelector('.wa-kurz').textContent = 'Der Physik-Kern dieser Fassung kennt die Wellenwanne noch nicht (atomwerk.wasm neu bauen).'; S.root.hidden = false; return; }
  }
  if (!S.root) bauen();
  S.root.hidden = false; groesse(true);
  if (!S.lauf) { S.lauf = true; S.takt0 = performance.now(); requestAnimationFrame(takt); }
}
function schliessen() {
  if (!document.body.classList.contains('im-wanne')) return;
  document.body.classList.remove('im-wanne'); if (S.root) S.root.hidden = true; S.lauf = false;
  $('nav-wanne').classList.remove('an'); $('nav-wanne').textContent = 'Ripple Tank';
  const p = $('pause'); if (S.warLaeuft && p && p.textContent.trim() !== 'Pause') p.click(); S.warLaeuft = false;
}

// ---------------------------------------------------------------- Aufbau der Seite
function bauen() {
  const r = S.root = document.createElement('section'); r.className = 'wanne'; r.hidden = true; r.setAttribute('aria-label', 'Wellenwanne');
  r.innerHTML = `
    <div class="wa-buehne"><canvas class="wa-cv" aria-label="Wasseroberfläche, tippen erzeugt Wellen"></canvas>
      <div class="wa-kopf"><small class="wa-nr"></small><h1 class="wa-titel"></h1><p class="wa-kurz"></p></div>
      <div class="wa-ecke"><span class="wa-zeit"></span></div>
      <div class="wa-ansicht" role="group" aria-label="Ansicht"><button data-a="schatten" title="So sieht es auf dem Schirm unter einer echten Wellenwanne aus">Schattenbild</button><button data-a="hoehe">Höhe</button><button data-a="amplitude" title="Wie stark schwingt das Wasser an jeder Stelle?">Amplitude</button></div>
    </div>
    <aside class="wa-karte">
      <dl class="wa-werte"></dl>
      <div class="wa-text"></div>
      <table class="wa-mess" aria-label="Messwerte"></table>
      <p class="wa-schall"></p>
      <p class="wa-modell"></p>
    </aside>
    <div class="wa-leiste">
      <div class="wa-chips" role="tablist" aria-label="Versuche"></div>
      <div class="wa-regler"></div>
      <div class="wa-knoepfe"><button class="wa-k wa-pause">Pause</button><button class="wa-k wa-neu">Neu</button><button class="wa-k wa-tempo" title="Zeitlupe">½×</button></div>
    </div>`;
  document.body.append(r);
  S.cv = r.querySelector('.wa-cv'); S.g = S.cv.getContext('2d');
  S.off = document.createElement('canvas'); S.og = S.off.getContext('2d');
  const chips = r.querySelector('.wa-chips');
  for (const v of VORLAGEN) { const b = document.createElement('button'); b.dataset.v = v.id; b.setAttribute('role', 'tab'); b.innerHTML = `<i>${v.nr}</i>${v.titel.replace(/<\/?em>/g, '')}`; b.onclick = () => vorlage(v.id); chips.append(b); }
  r.querySelectorAll('.wa-ansicht button').forEach(b => b.onclick = () => { S.ansicht = b.dataset.a; ansichtKnoepfe(); });
  r.querySelector('.wa-pause').onclick = () => setzePause(!S.pause);
  r.querySelector('.wa-neu').onclick = () => vorlage(S.vorlage, true);
  r.querySelector('.wa-tempo').onclick = () => { S.tempo = S.tempo === 1 ? .5 : S.tempo === .5 ? .25 : 1; tempoKnopf(); };
  zeiger(); tempoKnopf();
  addEventListener('resize', () => { if (!r.hidden) groesse(false); });
  vorlageText();
}
function tempoKnopf() { const b = S.root.querySelector('.wa-tempo'); b.textContent = S.tempo === 1 ? 'Echtzeit' : S.tempo === .5 ? 'Zeitlupe ½' : 'Zeitlupe ¼'; }
function setzePause(p) { S.pause = p; S.root.querySelector('.wa-pause').textContent = p ? 'Weiter' : 'Pause'; }
function ansichtKnoepfe() { S.root.querySelectorAll('.wa-ansicht button').forEach(b => b.classList.toggle('an', b.dataset.a === S.ansicht)); S.root.querySelector('.wa-ansicht').hidden = S.vorlage === 'seil'; }

/** Buehne vermessen; bei deutlich anderem Seitenverhaeltnis eine neue Wanne anlegen */
function groesse(erzwingen) {
  const st = S.root.querySelector('.wa-buehne'), d = Math.min(devicePixelRatio || 1, 2);
  S.w = st.clientWidth; S.h = st.clientHeight; S.cv.width = Math.round(S.w * d); S.cv.height = Math.round(S.h * d); S.g.setTransform(d, 0, 0, d, 0, 0);
  const asp = Math.max(.6, Math.min(2.2, S.w / Math.max(1, S.h)));
  const hoehe = .30, breite = Math.max(.2, Math.min(.62, hoehe * asp));
  const sig = breite.toFixed(3) + 'x' + hoehe;
  if (erzwingen && S.dims && S.groesse === sig) { vorlage(S.vorlage, true); return; }
  if (S.groesse !== sig) {
    S.groesse = sig; S.breite = breite; S.hoehe = hoehe;
    const dx = Math.max(.0012, Math.sqrt(breite * hoehe / 110000));
    S.dims = S.k.wanneNeu(breite, hoehe, dx, 30);
    const W = S.dims.nx - 2 * S.dims.rand, H = S.dims.ny - 2 * S.dims.rand; S.off.width = W; S.off.height = H;
    S.img = S.og.createImageData(W, H); S.buf = new Uint32Array(S.img.data.buffer);
    vorlage(S.vorlage, true);
  }
  S.px = Math.max(S.w / S.breite, S.h / S.hoehe); // Wanne fuellt die Buehne (cover)
  S.ox = (S.w - S.breite * S.px) / 2; S.oy = (S.h - S.hoehe * S.px) / 2;
}
const zuPx = (x, y) => [S.ox + x * S.px, S.oy + y * S.px];
const zuM = (px, py) => [(px - S.ox) / S.px, (py - S.oy) / S.px];

// ---------------------------------------------------------------- Regler
function regler() {
  const box = S.root.querySelector('.wa-regler'); box.innerHTML = '';
  const lam = () => S.k.wanneInfo().lambda;
  const liste = [];
  if (S.vorlage === 'seil') {
    liste.push({ name: 'Frequenz f', min: .2, max: 6.5, step: .01, wert: S.seil.f, text: v => de(v, 2) + ' Hz', setze: v => { S.seil.f = v; seilParam(); } });
    liste.push({ name: 'Spannkraft F', min: 2, max: 32, step: .5, wert: S.seil.kraft, text: v => de(v, 1) + ' N', setze: v => { S.seil.kraft = v; seilParam(); S.seilKurve = null; } });
    liste.push({ wahl: [['fest', 'festes Ende'], ['lose', 'loses Ende']], wert: S.seil.lose ? 'lose' : 'fest', setze: v => { S.seil.lose = v === 'lose'; seilParam(); S.seilKurve = null; S.k.seilLeeren(); } });
    liste.push({ wahl: [['an', 'Erreger an'], ['aus', 'Erreger aus']], wert: S.seil.erreger ? 'an' : 'aus', setze: v => { S.seil.erreger = v === 'an'; S.k.seilErreger(S.seil.erreger); } });
    liste.push({ knopf: 'Puls schicken', tu: () => { S.seil.erreger = false; S.k.seilLeeren(); S.k.seilPuls(); regler(); } });
  } else {
    liste.push({ name: 'Frequenz f', min: 4, max: 25, step: .1, wert: S.f, text: v => de(v, 1) + ' Hz', setze: v => { S.f = v; param(); if (['spalt', 'doppelspalt', 'doppler', 'mach', 'brechung', 'gitter'].includes(S.vorlage)) neuAufbauen(); } });
    if (S.vorlage === 'brechung') {
      liste.push({ name: 'Einfallswinkel α₁', min: 15, max: 60, step: 1, wert: S.a1, text: v => de(v, 0) + '°', setze: v => { S.a1 = v; neuAufbauen(); } });
      liste.push({ name: 'Untiefe h₂', min: .0005, max: .004, step: .0001, wert: S.h2, text: v => de(v * 1000, 1) + ' mm · c₂ = ' + de(S.k.wasser(S.f, v).c * 100, 1) + ' cm/s', setze: v => { S.h2 = v; neuAufbauen(); } });
    }
    if (S.vorlage === 'gitter') {
      liste.push({ name: 'Spaltzahl N', min: 2, max: 8, step: 1, wert: S.nSpalt, text: v => String(v), setze: v => { S.nSpalt = v; const i = S.root.querySelector('.wa-regler input[aria-label="Gitterkonstante g"]'); if (i) { i.max = gMax(); if (S.gg > gMax()) { S.gg = gMax(); i.value = S.gg; } } neuAufbauen(); reglerTexte(); } });
      liste.push({ name: 'Gitterkonstante g', min: .015, max: gMax(), step: .001, wert: Math.min(S.gg, gMax()), text: v => de(v * 100, 1) + ' cm = ' + de(v / lam(), 2) + ' λ', setze: v => { S.gg = v; neuAufbauen(); } });
    }
    if (S.vorlage === 'doppler') liste.push({ name: 'Geschwindigkeit v', min: 0, max: .9, step: .01, wert: S.beta, text: v => de(v, 2) + ' · c = ' + de(v * S.k.wanneInfo().c * 100, 1) + ' cm/s', setze: v => { S.beta = v; neuAufbauen(); } });
    if (S.vorlage === 'mach') {
      liste.push({ name: 'Mach-Zahl v/c', min: 1.1, max: 3, step: .05, wert: S.mach, text: v => 'Ma ' + de(v, 2) + ' = ' + de(v * S.k.wanneInfo().c * 100, 0) + ' cm/s', setze: v => { S.mach = v; neuAufbauen(); } });
      liste.push({ wahl: [['schwingt', 'Erreger schwingt'], ['bug', 'Bug drückt']], wert: S.bug ? 'bug' : 'schwingt', setze: v => { S.bug = v === 'bug'; param(); neuAufbauen(); } });
    }
    if (S.vorlage === 'zwei') {
      liste.push({ name: 'Abstand d', min: .015, max: .12, step: .001, wert: S.d, text: v => de(v * 100, 1) + ' cm = ' + de(v / lam(), 2) + ' λ', setze: v => { S.d = v; quellenZwei(); } });
      liste.push({ wahl: [['gleich', 'gleichphasig'], ['gegen', 'gegenphasig']], wert: S.gegen ? 'gegen' : 'gleich', setze: v => { S.gegen = v === 'gegen'; quellenZwei(); } });
    }
    if (S.vorlage === 'spalt') liste.push({ name: 'Spaltbreite b', min: .004, max: .08, step: .001, wert: S.b, text: v => de(v * 1000, 0) + ' mm = ' + de(v / lam(), 2) + ' λ', setze: v => { S.b = v; neuAufbauen(); } });
    if (S.vorlage === 'doppelspalt') liste.push({ name: 'Spaltabstand g', min: .02, max: .12, step: .001, wert: S.gs, text: v => de(v * 100, 1) + ' cm = ' + de(v / lam(), 2) + ' λ', setze: v => { S.gs = v; neuAufbauen(); } });
    if (S.vorlage === 'frei') liste.push({ wahl: [['tropfen', 'Tropfen'], ['erreger', 'Erreger'], ['wand', 'Wand'], ['flach', 'Untiefe']], wert: S.werkzeug, setze: v => { const neu = (v === 'flach') !== (S.werkzeug === 'flach'); S.werkzeug = v; if (neu) regler(); } });
    if (S.vorlage === 'frei' && S.werkzeug === 'flach') liste.push({ name: 'Untiefe h₂', min: .0005, max: .004, step: .0001, wert: S.h2, text: v => de(v * 1000, 1) + ' mm', setze: v => { S.h2 = v; } });
    liste.push({ name: S.vorlage === 'brechung' ? 'Tiefe h₁' : 'Wassertiefe h', min: .002, max: .03, step: .0005, wert: S.tiefe, text: v => de(v * 1000, 1) + ' mm', setze: v => { S.tiefe = v; param(); if (S.vorlage === 'brechung' || S.vorlage === 'gitter') neuAufbauen(); } });
    if (['zwei', 'spalt', 'doppelspalt', 'mach', 'brechung', 'gitter'].includes(S.vorlage)) liste.push({ wahl: [['an', 'Rechnung zeigen'], ['aus', 'ohne']], wert: S.rechnung ? 'an' : 'aus', setze: v => { S.rechnung = v === 'an'; } });
    if (S.vorlage === 'frei') liste.push({ wahl: [['schluck', 'Rand schluckt'], ['spiegel', 'Rand spiegelt']], wert: S.schluckend ? 'schluck' : 'spiegel', setze: v => { S.schluckend = v === 'schluck'; param(); } });
    liste.push({ wahl: [['aus', 'ohne Reibung'], ['an', 'Zähigkeit']], wert: S.zaeh ? 'an' : 'aus', setze: v => { S.zaeh = v === 'an'; param(); } });
  }
  for (const r of liste) {
    if (r.wahl) {
      const g = document.createElement('div'); g.className = 'wa-wahl'; g.setAttribute('role', 'group');
      for (const [w, t] of r.wahl) { const b = document.createElement('button'); b.textContent = t; b.classList.toggle('an', w === r.wert); b.onclick = () => { g.querySelectorAll('button').forEach(x => x.classList.toggle('an', x === b)); r.setze(w); }; g.append(b); }
      box.append(g); continue;
    }
    if (r.knopf) { const b = document.createElement('button'); b.className = 'wa-k wa-akz'; b.textContent = r.knopf; b.onclick = r.tu; box.append(b); continue; }
    const l = document.createElement('label'); l.className = 'wa-r';
    l.innerHTML = `<span>${r.name}</span><b></b><input type="range" min="${r.min}" max="${r.max}" step="${r.step}" value="${r.wert}" aria-label="${r.name}">`;
    const i = l.querySelector('input'), o = l.querySelector('b'); const zeige = () => o.textContent = r.text(+i.value);
    i.addEventListener('input', () => { r.setze(+i.value); zeige(); }); zeige(); r.aus = zeige; box.append(l);
  }
  S.reglerListe = liste;
}
function reglerTexte() { for (const r of S.reglerListe || []) r.aus?.(); }
/** groesste Gitterkonstante, bei der alle N Spalte in die Wanne passen */
function gMax() { return Math.max(.016, Math.min(.06, Math.floor(.92 * S.hoehe / S.nSpalt * 1000) / 1000)); }
/** Geometrie der Brechungs-Vorlage: Kante durch P0, Normale n (zeigt ins flache Wasser), Einfall laengs +x */
function brechGeo() { const a = S.a1 * Math.PI / 180; return { x0: S.breite * .52, y0: S.hoehe * .5, nx: Math.cos(a), ny: Math.sin(a) }; }
/** Gitter-Geometrie: Wand bei xw (Dicke t), Spaltmitten ys, Spaltbreite bs */
function gitterGeo() {
  const lam = S.k.wanneInfo().lambda, g = Math.min(S.gg, gMax()), n = S.nSpalt, cy = S.hoehe / 2, bs = Math.max(.004, Math.min(.42 * lam, .45 * g));
  return { xw: S.breite * .34, t: .006, g, n, bs, ys: Array.from({ length: n }, (_, i) => cy + (i - (n - 1) / 2) * g) };
}

// ---------------------------------------------------------------- Physik steuern
function param() { S.k.wanneParameter(S.f, S.tiefe); S.k.wanneSchalter({ schluckend: S.schluckend, zaeh: S.zaeh, bugwelle: S.vorlage === 'mach' && S.bug }); reglerTexte(); }
function seilParam() { const s = S.seil; S.k.seilParameter({ f: s.f, amp: s.amp, lose: s.lose, gamma: s.gamma, kraft: s.kraft }); reglerTexte(); }
let neuZeit = 0;
function neuAufbauen() { clearTimeout(neuZeit); neuZeit = setTimeout(() => vorlage(S.vorlage, true, true), 120); }
function quellenZwei() {
  const k = S.k, cy = S.hoehe * .5, cx = S.breite * .3; k.wanneQuellenLeeren();
  k.wanneQuelle(cx, cy - S.d / 2, 0, 0, 0); k.wanneQuelle(cx, cy + S.d / 2, 0, 0, S.gegen ? Math.PI : 0); reglerTexte();
}

/** Vorlage laden. neu = Wanne leeren und neu aufbauen; still = Regler nicht neu bauen */
function vorlage(id, neu = true, still = false) {
  const wechsel = id !== S.vorlage; S.vorlage = id; const k = S.k; if (!k || !S.dims) return;
  S.root.classList.toggle('ist-seil', id === 'seil');
  if (wechsel) {
    S.ansicht = id === 'zwei' || id === 'doppelspalt' || id === 'gitter' ? 'amplitude' : id === 'brechung' ? 'hoehe' : 'schatten'; S.schluckend = true;
    // eigene Grundeinstellung: Brechung braucht tiefes Wasser gegen eine deutliche Untiefe, das Gitter kurze Wellen
    if (id === 'brechung') { S.f = 8; S.tiefe = .010; } else if (id === 'gitter') { S.f = 15; S.tiefe = .005; } else if (['brechung', 'gitter'].includes(S.alt)) { S.f = 10; S.tiefe = .005; }
  }
  S.alt = id;
  if (id === 'seil') {
    k.seilNeu(S.seil.l, S.seil.kraft, S.seil.mu, 240); seilParam(); k.seilErreger(S.seil.erreger); S.seilKurve = null;
    k.seilLaufe(16, 2e5); // eingeschwungenes Bild zuerst (Einschwingzeit 1/γ = 5 s)
  } else {
    k.wanneLeeren(); k.wanneQuellenLeeren(); k.wanneWaendeLeeren(); if (k.wanneFlachLeeren) { k.wanneFlachLeeren(); k.wanneLockin(false); } param(); k.wanneAmaxTau(id === 'zwei' || id === 'doppelspalt' || id === 'gitter' ? 0.6 : 0.35);
    const B = S.breite, H = S.hoehe, lam = k.wanneInfo().lambda;
    if (id === 'frei') { k.wanneTropfen(B * .35, H * .45, 1e-3, .004); k.wanneTropfen(B * .62, H * .58, 1e-3, .004); }
    if (id === 'zwei') quellenZwei();
    if (id === 'doppler') k.wanneQuelle(B * .12, H * .5, S.beta * k.wanneInfo().c, 0, 0);
    if (id === 'mach') k.wanneQuelle(B * .04, H * .5, S.mach * k.wanneInfo().c, 0, 0);
    if (id === 'spalt' || id === 'doppelspalt') {
      const xw = B * .34, t = .006, cy = H / 2;
      k.wanneBalken(B * .05, cy, H + .1);
      if (id === 'spalt') { k.wanneWand(xw, -0.05, xw + t, cy - S.b / 2, true); k.wanneWand(xw, cy + S.b / 2, xw + t, H + .05, true); }
      else { const bs = Math.max(.004, Math.min(.5 * lam, S.gs * .4)); k.wanneWand(xw, -0.05, xw + t, cy - S.gs / 2 - bs / 2, true); k.wanneWand(xw, cy - S.gs / 2 + bs / 2, xw + t, cy + S.gs / 2 - bs / 2, true); k.wanneWand(xw, cy + S.gs / 2 + bs / 2, xw + t, H + .05, true); S.bs = bs; }
    }
    if (id === 'brechung' && k.wanneFlachHalbebene) {
      const G = brechGeo(); k.wanneBalken(B * .05, H / 2, H + .1);
      k.wanneFlachHalbebene(G.x0, G.y0, G.nx, G.ny, S.h2); k.wanneFlachHalbebene(B * .2, 0, -1, 0, 0); // nur rechts der Kante, nicht am Erreger
    }
    if (id === 'gitter') {
      const G = gitterGeo(); k.wanneBalken(B * .05, H / 2, H + .1);
      const kanten = [-0.05]; for (const y of G.ys) kanten.push(y - G.bs / 2, y + G.bs / 2); kanten.push(H + .05);
      for (let i = 0; i < kanten.length; i += 2) k.wanneWand(G.xw, kanten[i], G.xw + G.t, kanten[i + 1], true);
      S.bs = G.bs;
    }
    // Ergebnis zuerst: ein Stueck vorrechnen, damit gleich ein Muster da ist
    const vor = { frei: .25, zwei: 1.6, doppler: .9, mach: .25, spalt: 1.9, doppelspalt: 2.0, brechung: 2.4, gitter: 2.2 }[id] || 0;
    k.wanneLaufe(vor, 4000);
    // Brechung und Gitter: Lock-in (komplexe Amplitude) fuer die Messung, danach noch einige Perioden einschwingen
    if ((id === 'brechung' || id === 'gitter') && k.wanneLockin) { k.wanneLockin(true); k.wanneLaufe(7 / S.f, 4000); }
    S.gain = { s: 1e-9, h: 1e-9, a: 1e-9 }; S.halt = 0; S.mess = {}; S.fern = null; S.fernMax = [];
  }
  if (!still) { regler(); vorlageText(); }
  ansichtKnoepfe();
  if (ruhig && wechsel) setzePause(true);
}
function vorlageText() {
  const v = V(S.vorlage), r = S.root;
  r.querySelector('.wa-nr').textContent = v.nr + ' / 0' + VORLAGEN.length + ' · Wellenwanne';
  const t = r.querySelector('.wa-titel'); t.innerHTML = v.titel; if (!ruhig) { t.classList.remove('neu'); void t.offsetWidth; t.classList.add('neu'); }
  r.querySelector('.wa-kurz').textContent = v.kurz; r.querySelector('.wa-text').innerHTML = v.text;
  r.querySelectorAll('.wa-chips button').forEach(b => { const an = b.dataset.v === S.vorlage; b.classList.toggle('an', an); b.setAttribute('aria-selected', an); });
  const zusatz = S.vorlage === 'brechung' || (S.vorlage === 'frei' && S.werkzeug === 'flach') ? ' <b>Untiefe (Modell):</b> c(h) aus derselben Dispersionsrelation je Zelle, gerechnet wird η_tt = ∇·(c²∇η) wie in der Flachwassergleichung; ohne Bodenreibung, die Kante ist eine scharfe Stufe.'
    : S.vorlage === 'gitter' ? ' <b>Fernfeld:</b> komplexe Amplitude (Lock-in) längs einer Linie 1,5 λ hinter dem Gitter, in ebene Wellen zerlegt (Winkelspektrum mit Randfenster); das ist die Rechnung, kein Schirm in der Wanne.' : '';
  r.querySelector('.wa-modell').innerHTML = S.vorlage === 'seil'
    ? '<b>Modell:</b> lineare Seilwelle (kleine Auslenkung), Reibung γ = 0,2 s⁻¹ als ein Wert zusammengefasst. Auslenkung maßstäblich zur Seillänge. Seil 2 m, μ = 0,5 kg/m (ein Gummiseil).'
    : '<b>Modell:</b> lineare Wellengleichung auf einem Gitter (1,2 mm). c kommt aus der echten Dispersionsrelation ω² = (g·k + σ/ρ·k³)·tanh(k·h) für die Erregerfrequenz; im Gitter laufen alle Wellen mit diesem einen c (echte Wasserwellen anderer Frequenz wären etwas schneller oder langsamer). Ränder schlucken wie ein flacher Strand. <b>Darstellung:</b> Höhe stark überhöht, Helligkeit automatisch geregelt.' + zusatz;
}

// ---------------------------------------------------------------- Zeiger
function zeiger() {
  const cv = S.cv;
  cv.addEventListener('pointerdown', e => {
    if (S.vorlage === 'seil' || !S.k) return;
    const rr = cv.getBoundingClientRect(), [x, y] = zuM(e.clientX - rr.left, e.clientY - rr.top);
    if (x < 0 || y < 0 || x > S.breite || y > S.hoehe) return;
    cv.setPointerCapture(e.pointerId);
    if (S.vorlage === 'zwei') { // Quelle greifen?
      const q = S.k.wanneQuellen(); let best = -1, bd = 22 / S.px;
      q.forEach((p, i) => { const d = Math.hypot(p.x - x, p.y - y); if (d < bd) { bd = d; best = i; } });
      if (best >= 0) { S.zieh = { art: 'quelle', i: best, dy: q[best].y - y }; return; }
    }
    if (S.vorlage === 'frei' && S.werkzeug === 'wand') { S.zieh = { art: 'wand', x, y }; wandStueck(x, y, x, y); return; }
    if (S.vorlage === 'frei' && S.werkzeug === 'flach' && S.k.wanneFlachKreis) { S.zieh = { art: 'flach', x, y }; flachStueck(x, y, x, y); return; }
    if (S.vorlage === 'frei' && S.werkzeug === 'erreger') {
      const q = S.k.wanneQuellen(); const i = q.findIndex(p => Math.hypot(p.x - x, p.y - y) < 18 / S.px);
      const rest = q.filter((p, j) => j !== i); S.k.wanneQuellenLeeren();
      for (const p of rest) S.k.wanneQuelle(p.x, p.y, 0, 0, 0);
      if (i < 0) S.k.wanneQuelle(x, y, 0, 0, 0); return;
    }
    S.k.wanneTropfen(x, y, 1e-3, .004);
  });
  cv.addEventListener('pointermove', e => {
    if (!S.zieh) return; const rr = cv.getBoundingClientRect(); let [x, y] = zuM(e.clientX - rr.left, e.clientY - rr.top);
    x = Math.max(0, Math.min(S.breite, x)); y = Math.max(0, Math.min(S.hoehe, y));
    if (S.zieh.art === 'wand') { wandStueck(S.zieh.x, S.zieh.y, x, y); S.zieh.x = x; S.zieh.y = y; }
    if (S.zieh.art === 'flach') { if (Math.hypot(x - S.zieh.x, y - S.zieh.y) > .004) { flachStueck(S.zieh.x, S.zieh.y, x, y); S.zieh.x = x; S.zieh.y = y; } }
    if (S.zieh.art === 'quelle') { // beide Quellen symmetrisch zur Mitte verschieben: Abstand d folgt dem Finger
      const cy = S.hoehe / 2; S.d = Math.max(.015, Math.min(.12, 2 * Math.abs(y + S.zieh.dy - cy))); quellenZwei();
      const inp = S.root.querySelector('.wa-regler input[aria-label="Abstand d"]'); if (inp) inp.value = S.d;
    }
  });
  const los = () => { S.zieh = null; }; cv.addEventListener('pointerup', los); cv.addEventListener('pointercancel', los);
}
/** Untiefe mit einem runden Pinsel (Radius 1,4 cm) malen */
function flachStueck(x0, y0, x1, y1) { const n = Math.max(1, Math.ceil(Math.hypot(x1 - x0, y1 - y0) / .005)); for (let i = 0; i <= n; i++) S.k.wanneFlachKreis(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, .014, S.h2); }
function wandStueck(x0, y0, x1, y1) { const n = Math.max(1, Math.ceil(Math.hypot(x1 - x0, y1 - y0) / .0015)), r = .0018; for (let i = 0; i <= n; i++) { const x = x0 + (x1 - x0) * i / n, y = y0 + (y1 - y0) * i / n; S.k.wanneWand(x - r, y - r, x + r, y + r, true); } }

// ---------------------------------------------------------------- Takt
function takt(t) {
  if (!S.lauf) return;
  try {
    const dt = Math.min(1 / 30, (t - S.takt0) / 1000); S.takt0 = t;
    if (!S.pause) schritt(dt);
    if (S.vorlage === 'seil') zeichneSeil(); else zeichneWanne(t);
    if (++S.messTakt % 6 === 0) messen();
  } catch (err) { console.error(err); }
  requestAnimationFrame(takt);
}
function schritt(dt) {
  const k = S.k;
  if (S.vorlage === 'seil') { k.seilLaufe(dt * S.tempo, 4000); return; }
  if (S.halt > 0) { S.halt -= dt; if (S.halt <= 0) vorlage(S.vorlage, true, true); return; }
  k.wanneLaufe(dt * S.tempo, 80);
  if (S.vorlage === 'doppler' || S.vorlage === 'mach') {
    const q = k.wanneQuellen()[0];
    if (q && (q.x > S.breite * (S.vorlage === 'mach' ? .86 : .88) || !q.an)) { if (S.vorlage === 'mach') S.mess.alpha = k.wanneMach(0); S.halt = S.vorlage === 'mach' ? 2.2 : 1.4; }
  }
}
/** Messwerte aus dem Wasser holen (alle 6 Bilder) und die Karte fuellen */
function messen() {
  const k = S.k, id = S.vorlage, M = S.mess; if (!k) return;
  const zeilen = []; const werte = [];
  if (id === 'seil') {
    const s = S.seil, info = k.seilInfo(), f1 = k.seilEigen(1);
    const fn = [1, 2, 3, 4].map(n => k.seilEigen(n)).filter(f => f < 7);
    werte.push(['c = √(F/μ)', de(info.c, 2) + ' m/s'], ['f', de(s.f, 2) + ' Hz'], ['λ = c/f', de(info.c / s.f, 2) + ' m']);
    zeilen.push(['Eigenfrequenzen', fn.map(f => de(f, 2)).join(' · ') + ' Hz', s.lose ? '(2n−1)·c/4L' : 'n·c/2L']);
    zeilen.push(['Verstärkung', 'Rechnung ' + de(k.seilTheorie(s.f), 1) + '×', 'gemessen ' + de(info.verstaerkung, 1) + '×']);
    const nah = fn.find(f => Math.abs(s.f / f - 1) < .03); zeilen.push(['f / f₁', de(s.f / f1, 2), nah ? 'Resonanz' : '']);
    fuelle(werte, zeilen, ''); return;
  }
  const info = k.wanneInfo(), echt = k.wasser(S.f, S.tiefe), lam = info.lambda, c = info.c;
  werte.push(['f', de(S.f, 1) + ' Hz'], ['λ', de(lam * 1000, 1) + ' mm'], ['c', de(c * 100, 1) + ' cm/s']);
  let schall = '';
  if (id === 'frei' || id === 'zwei' || id === 'spalt' || id === 'doppelspalt') {
    zeilen.push(['Periode T = 1/f', de(1000 / S.f, 0) + ' ms', '']);
    zeilen.push(['Gruppengeschw.', de(echt.cgr * 100, 1) + ' cm/s', 'dω/dk']);
  }
  if (id === 'frei') {
    const q = k.wanneQuellen()[0];
    if (q) { const l = k.wanneLambdaMessen(q.x, q.y, 1, 0, S.breite); if (l > 0) M.lam = l; }
    if (M.lam) zeilen.push(['λ im Wasser gemessen', de(M.lam * 1000, 1) + ' mm', Math.abs(M.lam / lam - 1) < .03 ? 'passt' : de((M.lam / lam - 1) * 100, 1) + ' %']);
  }
  if (id === 'zwei') { const n = S.gegen ? 2 * Math.floor(S.d / lam) + 1 : 2 * Math.floor(S.d / lam + .5); zeilen.push(['Knotenlinien', String(n), S.gegen ? 'Δs = m·λ' : 'Δs = (m+½)·λ']); }
  if (id === 'doppler') {
    const b = S.beta, v = b * c; werte.push(['v', de(v * 100, 1) + ' cm/s']);
    const q = k.wanneQuellen()[0];
    if (q && q.an && q.x > S.breite * .35) { const lv = k.wanneLambdaMessen(q.x, q.y, 1, 0, S.breite), lh = k.wanneLambdaMessen(q.x, q.y, -1, 0, S.breite); if (lv > 0) M.lv = lv; if (lh > 0) M.lh = lh; }
    zeilen.push(['', 'Rechnung', 'im Wasser']);
    zeilen.push(['λ vorn', de(lam * (1 - b) * 1000, 1) + ' mm', M.lv ? de(M.lv * 1000, 1) + ' mm' : '…']);
    zeilen.push(['λ hinten', de(lam * (1 + b) * 1000, 1) + ' mm', M.lh ? de(M.lh * 1000, 1) + ' mm' : '…']);
    zeilen.push(['f\' vorn = f·c/(c−v)', de(S.f / (1 - b), 1) + ' Hz', M.lv ? de(c / M.lv, 1) + ' Hz' : '…']);
    zeilen.push(['f\' hinten = f·c/(c+v)', de(S.f / (1 + b), 1) + ' Hz', M.lh ? de(c / M.lh, 1) + ' Hz' : '…']);
    const vs = b * C_SCHALL; schall = `<b>Mit Schall:</b> dieselben Formeln, c = 343 m/s. Dein v/c = ${de(b, 2)} wäre in Luft ${de(vs, 0)} m/s (${de(vs * 3.6, 0)} km/h). Ein Ton von 440 Hz klänge vorn wie ${de(440 / (1 - b), 0)} Hz, hinten wie ${de(440 / (1 + b), 0)} Hz.${b > 0 && b < .1 ? ' Ein Krankenwagen mit 50 km/h kommt auf v/c ≈ 0,04.' : ''}`;
  }
  if (id === 'mach') {
    const m = S.mach, soll = Math.asin(1 / m) * 180 / Math.PI; werte.push(['v', de(m * c * 100, 0) + ' cm/s']);
    const q = k.wanneQuellen()[0]; if (q && q.an && q.x > S.breite * .55) { const a = k.wanneMach(0); if (a > 0) M.alpha = a; }
    zeilen.push(['', 'Rechnung', 'im Wasser']);
    zeilen.push(['Mach-Winkel α', de(soll, 1) + '°', M.alpha > 0 ? de(M.alpha, 1) + '°' : '…']);
    zeilen.push(['sin α = c/v', de(1 / m, 3), M.alpha > 0 ? de(Math.sin(M.alpha * Math.PI / 180), 3) : '…']);
    schall = `<b>Mit Schall:</b> Ma ${de(m, 2)} wären ${de(m * C_SCHALL, 0)} m/s (${de(m * C_SCHALL * 3.6, 0)} km/h). Der Kegel ist der Überschallknall; er zieht mit dem Flugzeug über den Boden. Ein Concorde-Kegel (Ma 2) hat α = 30°.`;
  }
  if (id === 'spalt') {
    const r = S.b / lam; zeilen.push(['b / λ', de(r, 2), r < 1 ? 'wirkt wie Punktquelle' : '']);
    zeilen.push(['1. Minimum sin θ = λ/b', r > 1 ? de(Math.asin(1 / r) * 180 / Math.PI, 1) + '°' : 'keins', r > 1 ? '' : 'b < λ']);
  }
  if (id === 'doppelspalt') {
    const r = S.gs / lam, ang = []; for (let m = 1; m <= 3 && m / r < 1; m++) ang.push(de(Math.asin(m / r) * 180 / Math.PI, 1) + '°');
    zeilen.push(['g / λ', de(r, 2), 'Spaltbreite ' + de((S.bs || 0) * 1000, 0) + ' mm']); zeilen.push(['Maxima m = 1, 2, 3', ang.join(' · ') || 'nur m = 0', 'g·sin θ = m·λ']);
  }
  if (id === 'brechung' && k.wanneRichtung) {
    const G = brechGeo(), c1 = c, c2 = k.wasser(S.f, S.h2).c, l1 = c1 / S.f, l2 = c2 / S.f;
    const ra = k.wanneRichtung(G.x0 - 2.5 * l1 * G.nx, G.y0 - 2.5 * l1 * G.ny, 1.5 * l1), rb = k.wanneRichtung(G.x0 + 2 * l2 * G.nx, G.y0 + 2 * l2 * G.ny, .8 * l2);
    if (ra.lambda > 0) { M.a1 = S.a1 - ra.winkel; M.l1 = ra.lambda; }
    if (rb.lambda > 0) { M.a2 = S.a1 - rb.winkel; M.l2 = rb.lambda; M.wb = rb.winkel; }
    const soll2 = Math.asin(Math.min(1, c2 / c1 * Math.sin(S.a1 * Math.PI / 180))) * 180 / Math.PI; M.soll2 = soll2;
    werte.length = 0; werte.push(['f', de(S.f, 1) + ' Hz'], ['c₁ tief', de(c1 * 100, 1) + ' cm/s'], ['c₂ flach', de(c2 * 100, 1) + ' cm/s']);
    zeilen.push(['', 'Rechnung', 'im Wasser']);
    zeilen.push(['λ₁ (h₁ = ' + de(S.tiefe * 1000, 1) + ' mm)', de(l1 * 1000, 1) + ' mm', M.l1 ? de(M.l1 * 1000, 1) + ' mm' : '…']);
    zeilen.push(['λ₂ (h₂ = ' + de(S.h2 * 1000, 1) + ' mm)', de(l2 * 1000, 1) + ' mm', M.l2 ? de(M.l2 * 1000, 1) + ' mm' : '…']);
    zeilen.push(['Einfall α₁', de(S.a1, 1) + '°', M.a1 !== undefined ? de(M.a1, 1) + '°' : '…']);
    zeilen.push(['Brechung α₂ (Snellius)', de(soll2, 1) + '°', M.a2 !== undefined ? de(M.a2, 1) + '°' : '…']);
    zeilen.push(['sin α₁ / sin α₂ = c₁ / c₂', de(c1 / c2, 3), M.a2 > 0 ? de(Math.sin(S.a1 * Math.PI / 180) / Math.sin(M.a2 * Math.PI / 180), 3) : '…']);
    schall = `<b>Mit Licht:</b> dasselbe Gesetz, n = c₀ / c. Von Luft in Glas (n ≈ 1,5) wird ein Strahl mit α₁ = ${de(S.a1, 0)}° auf ${de(Math.asin(Math.sin(S.a1 * Math.PI / 180) / 1.5) * 180 / Math.PI, 1)}° abgeknickt. Hier wirkt die Untiefe wie Glas mit c₁ / c₂ = ${de(c1 / c2, 2)}.`;
  }
  if (id === 'gitter' && k.wanneFernfeld) {
    const G = gitterGeo(), r = G.g / lam;
    S.fern = k.wanneFernfeld(G.xw + G.t + 1.5 * lam, 721); S.fernMax = k.wanneFernMaxima(.06);
    werte.push(['N · g', G.n + ' · ' + de(G.g * 100, 1) + ' cm']);
    zeilen.push(['g / λ', de(r, 2), 'Spaltbreite ' + de(G.bs * 1000, 0) + ' mm']);
    zeilen.push(['', 'Rechnung', 'im Wasser']);
    for (let kk = 0; kk <= 2; kk++) {
      const sn = kk / r; if (sn >= 1) break; const soll = Math.asin(sn) * 180 / Math.PI;
      const m = S.fernMax.reduce((a, v) => !Number.isFinite(a) || Math.abs(v - soll) < Math.abs(a - soll) ? v : a, NaN), ok = Number.isFinite(m) && Math.abs(m - soll) < 4;
      zeilen.push([kk === 0 ? 'Maximum k = 0' : 'k = ±' + kk + ': sin θ = ' + kk + 'λ/g', de(soll, 1) + '°', ok ? de(Math.abs(m) < .05 ? 0 : m, 1) + '°' : '…']);
    }
    if (1 / r < 1) { const th = Math.asin(1 / r), b = k.wanneFernBreite(th * 180 / Math.PI); zeilen.push(['Breite 1. Max. ≈ 0,89 λ/(N g cos θ)', de(.886 / (G.n * r * Math.cos(th)) * 180 / Math.PI, 1) + '°', b > 0 ? de(b, 1) + '°' : '…']); }
  }
  if (S.zaeh) zeilen.push(['Dämpfung γ = 2νk²', de(info.gamma, 3) + ' s⁻¹', 'Modell']);
  if (Math.abs(echt.c / c - 1) > 1e-6) zeilen.push(['Achtung', 'c im Gitter ≠ echt', '']);
  fuelle(werte, zeilen, schall);
}
function fuelle(werte, zeilen, schall) {
  const r = S.root;
  const w = werte.map(([a, b]) => `<div><dt>${a}</dt><dd>${b}</dd></div>`).join(''); const dl = r.querySelector('.wa-werte'); if (dl.dataset.w !== w) { dl.innerHTML = w; dl.dataset.w = w; }
  const z = zeilen.map(([a, b, c]) => a === '' ? `<tr class="wa-kopfzeile"><th></th><th>${b}</th><th>${c}</th></tr>` : `<tr><th>${a}</th><td>${b}</td><td>${c}</td></tr>`).join(''); const tb = r.querySelector('.wa-mess'); if (tb.dataset.w !== z) { tb.innerHTML = z; tb.dataset.w = z; }
  const sc = r.querySelector('.wa-schall'); if (sc.dataset.w !== schall) { sc.innerHTML = schall; sc.dataset.w = schall; sc.hidden = !schall; }
  r.querySelector('.wa-zeit').textContent = S.vorlage === 'seil' ? 't = ' + de(S.k.seilInfo().zeit, 1) + ' s' : 't = ' + de(S.k.wanneInfo().zeit, 2) + ' s · ' + (S.tempo === 1 ? 'Echtzeit' : 'Zeitlupe ' + (S.tempo === .5 ? '½' : '¼'));
}

// ---------------------------------------------------------------- Zeichnen: Wanne
function zeichneWanne(t) {
  const F = S.k.wanneFelder(), { nx, rand } = F, W = S.off.width, H = S.off.height, u = F.u, buf = S.buf, wand = F.wand;
  // Verstaerkung aus dem Mittel (jede 7. Zelle), geglaettet
  let s2 = 0, n = 0, mx = 0;
  const art = S.ansicht;
  // bei Spalt-Versuchen zaehlt fuer die Helligkeit nur das Wasser hinter der Wand (davor steht eine helle stehende Welle)
  const i0 = S.vorlage === 'spalt' || S.vorlage === 'doppelspalt' || S.vorlage === 'gitter' ? Math.round(W * .36) : 1;
  for (let j = 1; j < H - 1; j += 3) for (let i = i0; i < W - 1; i += 7) {
    const k = (j + rand) * nx + i + rand; let v;
    if (art === 'schatten') v = u[k - 1] + u[k + 1] + u[k - nx] + u[k + nx] - 4 * u[k]; else if (art === 'hoehe') v = u[k]; else v = F.amax[k];
    s2 += v * v; n++; if (Math.abs(v) > mx) mx = Math.abs(v);
  }
  // vor der Wand eigene Helligkeit (Darstellung), damit die stehende Welle dort nicht ueberstrahlt
  let sl = 0, nl = 0; for (let j = 1; j < H - 1; j += 5) for (let i = 1; i < i0 - 1; i += 7) { const k = (j + rand) * nx + i + rand; const v = art === 'schatten' ? u[k - 1] + u[k + 1] + u[k - nx] + u[k + nx] - 4 * u[k] : art === 'hoehe' ? u[k] : F.amax[k]; sl += v * v; nl++; }
  const ziel = Math.sqrt(s2 / Math.max(1, n)) * (art === 'amplitude' ? 2.2 : 2.6) + 1e-14, g = S.gain, key = art === 'schatten' ? 's' : art === 'hoehe' ? 'h' : 'a';
  g[key] = g[key] < 2e-9 ? ziel : g[key] * .9 + ziel * .1; const inv = 1 / Math.max(g[key], 1e-14);
  const zl = nl ? Math.sqrt(sl / nl) * (art === 'amplitude' ? 2.2 : 2.6) + 1e-14 : 0; const kl = 'l' + key; g[kl] = g[kl] > 2e-9 ? g[kl] * .9 + zl * .1 : zl; const invL = nl ? 1 / Math.max(g[kl], 1e-14) : inv;
  if (art === 'schatten') {
    // Schattenbild: Wellenberge buendeln das Licht wie Sammellinsen (hell ~ -Kruemmung), dazu etwas Hoehe
    const ih = 1 / Math.max(g.h, 1e-14); let sh = 0, nh = 0;
    for (let j = 0; j < H; j++) { const r0 = (j + rand) * nx + rand; for (let i = 0; i < W; i++) {
      const k = r0 + i; if (wand[k]) { buf[j * W + i] = WANDFARBE; continue; }
      const lap = u[k - 1] + u[k + 1] + u[k - nx] + u[k + nx] - 4 * u[k]; const v = -lap * (i < i0 ? invL : inv) * .8 + u[k] * ih * .2;
      if ((i & 7) === 0 && (j & 3) === 0 && i >= i0) { sh += u[k] * u[k]; nh++; }
      let x = 100 + 140 * Math.tanh(v); buf[j * W + i] = LUT[x < 0 ? 0 : x > 255 ? 255 : x | 0];
    } }
    const zh = Math.sqrt(sh / Math.max(1, nh)) * 2.6 + 1e-14; g.h = g.h < 2e-9 ? zh : g.h * .9 + zh * .1;
  } else if (art === 'hoehe') {
    for (let j = 0; j < H; j++) { const r0 = (j + rand) * nx + rand; for (let i = 0; i < W; i++) { const k = r0 + i; if (wand[k]) { buf[j * W + i] = WANDFARBE; continue; } let x = 120 + 118 * Math.tanh(u[k] * (i < i0 ? invL : inv)); buf[j * W + i] = LUT[x < 0 ? 0 : x > 255 ? 255 : x | 0]; } }
  } else {
    const a = F.amax; for (let j = 0; j < H; j++) { const r0 = (j + rand) * nx + rand; for (let i = 0; i < W; i++) { const k = r0 + i; if (wand[k]) { buf[j * W + i] = WANDFARBE; continue; } let x = 255 * Math.sqrt(Math.min(1, a[k] * (i < i0 ? invL : inv))); buf[j * W + i] = LUT[x > 255 ? 255 : x | 0]; } }
  }
  untiefeMalen(buf, W, H, nx, rand);
  S.og.putImageData(S.img, 0, 0);
  const c = S.g; c.clearRect(0, 0, S.w, S.h); c.imageSmoothingEnabled = true; c.imageSmoothingQuality = 'high';
  c.drawImage(S.off, S.ox, S.oy, S.breite * S.px, S.hoehe * S.px);
  ueberlagerung(c, t);
}
/** Untiefe sichtbar machen (Darstellung): feines Punktraster wie eine Glasplatte unter dem Wasser, Kante hell */
function untiefeMalen(buf, W, H, nx, rand) {
  const T = S.k.wanneTiefe?.(); if (!T) return; let da = false;
  for (let j = 0; j < H && !da; j += 4) for (let i = 0; i < W; i += 4) if (T[(j + rand) * nx + i + rand] > 0) { da = true; break; }
  if (!da) return;
  const mitKante = S.vorlage !== 'brechung'; // dort zeichnet die Ueberlagerung die Kante als Linie
  for (let j = 1; j < H - 1; j++) { const r0 = (j + rand) * nx + rand; for (let i = 1; i < W - 1; i++) {
    const k = r0 + i, t = T[k] > 0; if (!t && !(T[k + 1] > 0 || T[k - 1] > 0 || T[k + nx] > 0 || T[k - nx] > 0)) continue;
    if (t !== (T[k + 1] > 0) || t !== (T[k - 1] > 0) || t !== (T[k + nx] > 0) || t !== (T[k - nx] > 0)) { if (mitKante && t) { const v = buf[j * W + i]; buf[j * W + i] = 0xff000000 | ((((v >> 16) & 255) + 231) >> 1 << 16) | ((((v >> 8) & 255) + 241) >> 1 << 8) | (((v & 255) + 246) >> 1); } continue; }
    if (t && i % 6 === 0 && j % 6 === 0) { const v = buf[j * W + i]; buf[j * W + i] = 0xff000000 | (Math.min(255, ((v >> 16) & 255) + 50) << 16) | (Math.min(255, ((v >> 8) & 255) + 50) << 8) | Math.min(255, (v & 255) + 50); }
  } }
}
function strich(c, farbe, breite, gestrichelt) { c.strokeStyle = farbe; c.lineWidth = breite; c.setLineDash(gestrichelt ? [6, 6] : []); }
function ueberlagerung(c, t) {
  const k = S.k, id = S.vorlage, info = k.wanneInfo(), lam = info.lambda, B = S.breite, H = S.hoehe;
  const qs = k.wanneQuellen();
  c.save();
  // Rechnung: Knotenlinien (Hyperbeln)
  if (id === 'zwei' && S.rechnung && qs.length === 2) {
    const [a, b] = qs, mx = (a.x + b.x) / 2, my = (a.y + b.y) / 2, e = Math.hypot(b.x - a.x, b.y - a.y) / 2, ux = (b.x - a.x) / (2 * e), uy = (b.y - a.y) / (2 * e);
    strich(c, 'rgba(255,210,63,.55)', 1.2, true);
    for (let m = 0; m < 20; m++) {
      const ds = S.gegen ? m * lam : (m + .5) * lam; if (ds >= 2 * e) break; const A = ds / 2, Bb = Math.sqrt(e * e - A * A);
      for (const sx of S.gegen && m === 0 ? [0] : [-1, 1]) { c.beginPath(); for (let s = -3; s <= 3.001; s += .05) { const X = sx * A * Math.cosh(s), Y = Bb * Math.sinh(s), x = mx + ux * X - uy * Y, y = my + uy * X + ux * Y, [px, py] = zuPx(x, y); s === -3 ? c.moveTo(px, py) : c.lineTo(px, py); } c.stroke(); }
    }
    beschrift(c, 'gestrichelt: Rechnung Δs = ' + (S.gegen ? 'm·λ' : '(m + ½)·λ'), 14, S.h - 40);
  }
  // Doppelspalt: Richtungen der Maxima
  if (id === 'doppelspalt' && S.rechnung) {
    const [x0, y0] = zuPx(B * .34 + .006, H / 2), r = S.gs / lam; strich(c, 'rgba(255,210,63,.5)', 1.2, true);
    for (let m = -3; m <= 3; m++) { const s = m / r; if (Math.abs(s) >= 1) continue; const th = Math.asin(s), L = 2000; c.beginPath(); c.moveTo(x0, y0); c.lineTo(x0 + Math.cos(th) * L, y0 + Math.sin(th) * L); c.stroke(); }
    beschrift(c, 'gestrichelt: Maxima g·sin θ = m·λ', 14, S.h - 40);
  }
  // Brechung: Kante, Lot, einfallender und gebrochener Strahl mit Winkeln
  if (id === 'brechung') {
    const G = brechGeo(), M = S.mess, [px, py] = zuPx(G.x0, G.y0), L = 3000, dx = -G.ny, dy = G.nx;
    strich(c, 'rgba(246,241,231,.55)', 1.4, true); c.beginPath(); c.moveTo(px - dx * L, py - dy * L); c.lineTo(px + dx * L, py + dy * L); c.stroke();
    strich(c, 'rgba(246,241,231,.6)', 1.2, true); c.beginPath(); c.moveTo(px - G.nx * 130, py - G.ny * 130); c.lineTo(px + G.nx * 150, py + G.ny * 150); c.stroke();
    if (S.rechnung) {
      const pfeil = (x0, y0, w, l, farbe, gestr) => { const x1 = x0 + Math.cos(w) * l, y1 = y0 + Math.sin(w) * l; strich(c, farbe, 2, gestr); c.beginPath(); c.moveTo(x0, y0); c.lineTo(x1, y1); c.stroke(); c.setLineDash([]); c.beginPath(); c.moveTo(x1, y1); c.lineTo(x1 - 9 * Math.cos(w - .4), y1 - 9 * Math.sin(w - .4)); c.moveTo(x1, y1); c.lineTo(x1 - 9 * Math.cos(w + .4), y1 - 9 * Math.sin(w + .4)); c.stroke(); };
      const l = Math.min(140, .32 * S.breite * S.px), wn = Math.atan2(G.ny, G.nx);
      pfeil(px - l, py, 0, l - 2, 'rgba(255,210,63,.95)', false);
      if (M.wb !== undefined) pfeil(px, py, M.wb * Math.PI / 180, l, 'rgba(255,210,63,.95)', false);
      const wSoll = (S.a1 - (M.soll2 || 0)) * Math.PI / 180; c.globalAlpha = .9; pfeil(px, py, wSoll, l * 1.25, 'rgba(246,241,231,.8)', true); c.globalAlpha = 1;
      c.setLineDash([]); c.strokeStyle = 'rgba(255,210,63,.85)'; c.lineWidth = 1.4;
      c.beginPath(); c.arc(px, py, 38, Math.PI + wn, Math.PI, wn > 0); c.stroke(); // alpha1 zwischen Lot (rueckwaerts) und Einfall (rueckwaerts)
      const a2 = (M.wb !== undefined ? M.wb : S.a1 - (M.soll2 || 0)) * Math.PI / 180; c.beginPath(); c.arc(px, py, 54, Math.min(wn, a2), Math.max(wn, a2)); c.stroke();
      c.fillStyle = GELB; c.font = '700 13px "Cascadia Mono",Consolas,monospace';
      const m1 = Math.PI + wn / 2, m2 = (wn + a2) / 2; c.fillText('α₁', px + 52 * Math.cos(m1) - 8, py + 52 * Math.sin(m1) + 4); c.fillText('α₂', px + 70 * Math.cos(m2) - 6, py + 70 * Math.sin(m2) + 4);
    }
    const info2 = k.wasser(S.f, S.h2); c.font = '600 11.5px "Cascadia Mono",Consolas,monospace';
    const [ax, ay] = zuPx(B * .09, H * .8), [bx, by] = zuPx(G.x0 + .09 * G.nx, G.y0 + .09 * G.ny + .03);
    const eng = S.w < 560; // Handy: kuerzere Beschriftung, sonst stossen die Etiketten aneinander bzw. ragen aus dem Bild
    etikett(c, (eng ? 'c₁ = ' : 'tief · c₁ = ') + de(info.c * 100, 1) + ' cm/s', ax, ay); etikett(c, (eng ? 'c₂ = ' : 'Untiefe · c₂ = ') + de(info2.c * 100, 1) + ' cm/s', bx - 40, by);
    beschrift(c, S.rechnung ? (eng ? 'gelb: gemessen · weiß: Snellius' : 'gelb: Strahl gemessen · weiß gestrichelt: Snellius, Kante, Lot') : 'weiß gestrichelt: Kante und Lot', 14, S.h - 40);
  }
  // Gitter: Richtungen der Hauptmaxima und das Fernfeld (Schirm sehr weit weg)
  if (id === 'gitter') {
    const G = gitterGeo(), r = G.g / lam, [x0, y0] = zuPx(G.xw + G.t, H / 2);
    if (S.rechnung) { strich(c, 'rgba(255,210,63,.5)', 1.2, true); for (let m = -3; m <= 3; m++) { const sn = m / r; if (Math.abs(sn) >= 1) continue; const th = Math.asin(sn); c.beginPath(); c.moveTo(x0, y0); c.lineTo(x0 + Math.cos(th) * 3000, y0 + Math.sin(th) * 3000); c.stroke(); } }
    fernfeldBild(c, r);
    beschrift(c, 'gestrichelt: Hauptmaxima g·sin θ = k·λ', 14, S.h - 40);
  }
  // Spalt: Huygens-Elementarwellen aus fuenf Punkten im Spalt, im Takt der echten Welle
  if (id === 'spalt' && S.rechnung) {
    const xw = B * .34 + .006, kk = k.wanneKaemme(xw + .002, H / 2, 1, 0, B * .6);
    const r0 = kk.length ? (kk[0] + .002) % lam : 0; strich(c, 'rgba(255,210,63,.42)', 1, false);
    for (let p = 0; p < 5; p++) { const y = H / 2 + (p / 4 - .5) * S.b * .9, [px, py] = zuPx(xw, y); for (let n = 0; n < 4; n++) { const r = (r0 + n * lam) * S.px; c.beginPath(); c.arc(px, py, r, -Math.PI / 2, Math.PI / 2); c.stroke(); } c.fillStyle = GELB; c.beginPath(); c.arc(px, py, 2.4, 0, 7); c.fill(); }
    if (S.b > lam) { const th = Math.asin(lam / S.b), [x0, y0] = zuPx(xw, H / 2); strich(c, 'rgba(246,241,231,.45)', 1.2, true); for (const sg of [-1, 1]) { c.beginPath(); c.moveTo(x0, y0); c.lineTo(x0 + Math.cos(th) * 2000, y0 + sg * Math.sin(th) * 2000); c.stroke(); } }
    beschrift(c, 'gelb: Elementarwellen (Huygens) · gestrichelt: 1. Minimum', 14, S.h - 40);
  }
  // Mach-Kegel: gerechnete Kegellinien von der Quelle aus
  if (id === 'mach' && S.rechnung && qs[0]) {
    const q = qs[0], a = Math.asin(1 / S.mach), [px, py] = zuPx(q.x, q.y); strich(c, 'rgba(255,210,63,.6)', 1.3, true);
    for (const sg of [-1, 1]) { c.beginPath(); c.moveTo(px, py); c.lineTo(px - Math.cos(a) * 3000, py + sg * Math.sin(a) * 3000); c.stroke(); }
    c.setLineDash([]); c.strokeStyle = 'rgba(255,210,63,.8)'; c.beginPath(); c.arc(px, py, 46, Math.PI, Math.PI + a); c.stroke();
    c.fillStyle = GELB; c.font = '700 13px "Cascadia Mono",Consolas,monospace'; c.fillText('α', px - 62 * Math.cos(a / 2), py - 62 * Math.sin(a / 2) + 4);
    beschrift(c, 'gestrichelt: Rechnung sin α = c / v', 14, S.h - 40);
  }
  // Doppler: Wellenberge vorn und hinten markieren, Beobachter am Rand
  if (id === 'doppler' && qs[0]) {
    const q = qs[0];
    for (const sg of [1, -1]) { const kk = k.wanneKaemme(q.x, q.y, sg, 0, B); c.fillStyle = GELB; for (let i = 0; i < kk.length; i++) { const [px, py] = zuPx(q.x + sg * kk[i], q.y); c.fillRect(px - 1, py - 18, 2, 12); } }
    const b = S.beta;
    beobachter(c, B - .012, H * .5, 'vorn', de(S.f / (1 - b), 1) + ' Hz', -1);
    beobachter(c, .012, H * .5, 'hinten', de(S.f / (1 + b), 1) + ' Hz', 1);
  }
  // Quellen
  for (const q of qs) {
    if (!q.an && id !== 'mach' && id !== 'doppler') continue; if (q.x < 0 || q.x > B) continue;
    const [px, py] = zuPx(q.x, q.y), ph = ruhig ? 0 : Math.sin(2 * Math.PI * S.f * info.zeit);
    c.fillStyle = GELB; c.shadowColor = 'rgba(255,210,63,.8)'; c.shadowBlur = 14; c.beginPath(); c.arc(px, py, 5 + 1.2 * ph, 0, 7); c.fill(); c.shadowBlur = 0;
    c.strokeStyle = 'rgba(255,210,63,.45)'; c.lineWidth = 1.5; c.setLineDash([]); c.beginPath(); c.arc(px, py, 10, 0, 7); c.stroke();
    if (id === 'doppler' || id === 'mach') { c.beginPath(); c.moveTo(px + 14, py); c.lineTo(px + 34, py); c.lineTo(px + 28, py - 4); c.moveTo(px + 34, py); c.lineTo(px + 28, py + 4); c.stroke(); }
  }
  // Wellenbalken
  if (['spalt', 'doppelspalt', 'brechung', 'gitter'].includes(id)) { const [px] = zuPx(B * .05, 0); c.fillStyle = 'rgba(255,210,63,.85)'; c.fillRect(px - 2, 0, 4, S.h); }
  // Massstab 1 cm und lambda
  const [x0, y0] = [S.w - 24 - .01 * S.px, S.h - 20]; c.strokeStyle = CREME; c.lineWidth = 2; c.setLineDash([]);
  c.beginPath(); c.moveTo(x0, y0); c.lineTo(x0 + .01 * S.px, y0); c.moveTo(x0, y0 - 4); c.lineTo(x0, y0 + 4); c.moveTo(x0 + .01 * S.px, y0 - 4); c.lineTo(x0 + .01 * S.px, y0 + 4); c.stroke();
  c.fillStyle = CREME; c.font = '600 11px "Cascadia Mono",Consolas,monospace'; c.textAlign = 'right'; c.fillText('1 cm', x0 + .01 * S.px, y0 - 8); c.textAlign = 'left';
  if (S.halt > 0) { c.fillStyle = 'rgba(246,241,231,.85)'; c.font = '600 12px "Cascadia Mono",Consolas,monospace'; c.textAlign = 'right'; c.fillText('gleich von vorn …', S.w - 16, 22); c.textAlign = 'left'; }
  c.restore();
}
function etikett(c, t, x, y) { c.setLineDash([]); c.font = '600 11.5px "Cascadia Mono",Consolas,monospace'; const w = c.measureText(t).width; x = Math.max(8, Math.min(S.w - w - 14, x)); y = Math.max(20, Math.min(S.h - 70, y)); c.fillStyle = 'rgba(2,6,20,.62)'; c.fillRect(x - 6, y - 14, w + 12, 20); c.fillStyle = CREME; c.fillText(t, x, y); }
/** Fernfeld-Kurve: Intensitaet ueber dem Winkel, gerechnete Hauptmaxima gelb, gemessene als Punkte */
function fernfeldBild(c, r) {
  const f = S.fern; if (!f || !f.length) return;
  const pw = Math.min(330, S.w - 28), ph = S.w < 560 ? 74 : 92, x = S.w - pw - 14, y = S.h - 64 - ph, n = f.length;
  const wx = th => x + 8 + (th + 90) / 180 * (pw - 16), vy = v => y + ph - 16 - Math.sqrt(Math.max(0, v)) * (ph - 34);
  c.save(); c.setLineDash([]); c.fillStyle = 'rgba(2,6,20,.74)'; c.fillRect(x, y, pw, ph);
  c.fillStyle = 'rgba(246,241,231,.75)'; c.font = '600 10.5px "Cascadia Mono",Consolas,monospace'; c.fillText('Schirm weit weg: Amplitude über θ', x + 8, y + 13);
  for (let m = -3; m <= 3; m++) { const sn = m / r; if (Math.abs(sn) >= 1) continue; const px = wx(Math.asin(sn) * 180 / Math.PI); c.strokeStyle = 'rgba(255,210,63,.45)'; c.lineWidth = 1; c.beginPath(); c.moveTo(px, y + 18); c.lineTo(px, y + ph - 16); c.stroke(); c.fillStyle = 'rgba(255,210,63,.9)'; c.textAlign = 'center'; c.fillText(String(m), px, y + ph - 4); }
  c.textAlign = 'left'; c.strokeStyle = CREME; c.lineWidth = 1.6; c.beginPath();
  for (let i = 0; i < n; i++) { const px = wx(-90 + 180 * i / (n - 1)), py = vy(f[i]); i ? c.lineTo(px, py) : c.moveTo(px, py); } c.stroke();
  c.fillStyle = GELB; for (const m of S.fernMax) { const i = Math.round((m + 90) / 180 * (n - 1)); if (f[i] < .06) continue; c.beginPath(); c.arc(wx(m), vy(f[i]), 3, 0, 7); c.fill(); }
  c.fillStyle = 'rgba(246,241,231,.45)'; c.fillText('−90°', x + 6, y + ph - 4); c.textAlign = 'right'; c.fillText('+90°', x + pw - 6, y + ph - 4); c.textAlign = 'left';
  c.restore();
}
function beschrift(c, t, x, y) { c.setLineDash([]); c.font = '600 11.5px "Cascadia Mono",Consolas,monospace'; const w = c.measureText(t).width; c.fillStyle = 'rgba(2,6,20,.7)'; c.fillRect(x - 6, y - 14, w + 12, 20); c.fillStyle = 'rgba(255,210,63,.95)'; c.fillText(t, x, y); }
function beobachter(c, x, y, wo, f, sg) {
  const [px, py] = zuPx(x, y); c.setLineDash([]);
  c.fillStyle = CREME; c.beginPath(); c.arc(px, py, 6, 0, 7); c.fill(); c.strokeStyle = CREME; c.lineWidth = 1.5;
  for (let i = 1; i <= 2; i++) { c.beginPath(); c.arc(px, py, 6 + i * 6, sg > 0 ? -.6 : Math.PI - .6, sg > 0 ? .6 : Math.PI + .6); c.stroke(); }
  c.font = '700 12px "Cascadia Mono",Consolas,monospace'; c.textAlign = sg > 0 ? 'left' : 'right';
  const tx = px + sg * 8, ty = py - 34; c.fillStyle = 'rgba(2,6,20,.72)'; const w = Math.max(c.measureText(f).width, c.measureText('hört ' + wo).width) + 10; c.fillRect(sg > 0 ? tx - 5 : tx - w + 5, ty - 30, w, 38);
  c.fillStyle = CREME; c.fillText('hört ' + wo, tx, ty - 14); c.fillStyle = GELB; c.fillText(f, tx, ty + 2); c.textAlign = 'left';
}

// ---------------------------------------------------------------- Zeichnen: Seil
function zeichneSeil() {
  const c = S.g, k = S.k, s = S.seil, Fd = k.seilFelder(), n = Fd.u.length - 1;
  c.clearRect(0, 0, S.w, S.h);
  const schmal = S.w < 560, rand = schmal ? 34 : 70, x0 = rand, x1 = S.w - rand, ys = S.h * (schmal ? .36 : .4), m = (x1 - x0) / s.l; // m: Pixel pro Meter, massstaeblich
  // Boden-Raster (10 cm)
  c.strokeStyle = 'rgba(246,241,231,.06)'; c.lineWidth = 1; for (let i = 0; i <= 20; i++) { const x = x0 + i * .1 * m; c.beginPath(); c.moveTo(x, ys - .3 * m); c.lineTo(x, ys + .3 * m); c.stroke(); }
  // Huellkurve (amax): Knoten und Baeuche
  c.fillStyle = 'rgba(110,160,190,.16)'; c.beginPath();
  for (let i = 0; i <= n; i++) { const x = x0 + i / n * (x1 - x0), y = ys - Fd.amax[i] * m; i ? c.lineTo(x, y) : c.moveTo(x, y); }
  for (let i = n; i >= 0; i--) c.lineTo(x0 + i / n * (x1 - x0), ys + Fd.amax[i] * m); c.closePath(); c.fill();
  // Ruhelage
  c.strokeStyle = 'rgba(246,241,231,.18)'; c.setLineDash([4, 6]); c.beginPath(); c.moveTo(x0, ys); c.lineTo(x1, ys); c.stroke(); c.setLineDash([]);
  // Seil
  c.strokeStyle = CREME; c.lineWidth = 3.2; c.lineCap = 'round'; c.lineJoin = 'round'; c.shadowColor = 'rgba(246,241,231,.35)'; c.shadowBlur = 10; c.beginPath();
  for (let i = 0; i <= n; i++) { const x = x0 + i / n * (x1 - x0), y = ys - Fd.u[i] * m; i ? c.lineTo(x, y) : c.moveTo(x, y); } c.stroke(); c.shadowBlur = 0;
  // Erreger links
  const ye = ys - Fd.u[0] * m; c.fillStyle = GELB; c.fillRect(x0 - 26, ye - 4, 26, 8); c.beginPath(); c.arc(x0, ye, 6, 0, 7); c.fill();
  c.fillStyle = 'rgba(255,210,63,.35)'; c.fillRect(x0 - 34, ys - 40, 8, 80);
  // Ende rechts
  c.fillStyle = '#41465f';
  if (s.lose) { c.fillRect(x1 + 8, ys - .32 * m, 4, .64 * m); c.strokeStyle = CREME; c.lineWidth = 2.5; const yl = ys - Fd.u[n] * m; c.beginPath(); c.ellipse(x1 + 10, yl, 7, 4, 0, 0, 7); c.stroke(); }
  else { c.fillRect(x1, ys - .3 * m, 16, .6 * m); c.fillStyle = CREME; c.beginPath(); c.arc(x1, ys, 4, 0, 7); c.fill(); }
  // Knoten markieren, wenn eingeschwungen (Huellkurve mit deutlichem Bauch)
  const amax = Math.max(...Fd.amax);
  if (s.erreger && amax > 4 * s.amp) {
    c.fillStyle = GELB; c.font = '600 11px "Cascadia Mono",Consolas,monospace'; c.textAlign = 'center';
    for (let i = 2; i < n; i++) if (Fd.amax[i] < Fd.amax[i - 1] && Fd.amax[i] <= Fd.amax[i + 1] && Fd.amax[i] < .25 * amax) { const x = x0 + i / n * (x1 - x0); c.beginPath(); c.arc(x, ys, 3.5, 0, 7); c.fill(); c.fillText('Knoten', x, ys + 22); }
    c.textAlign = 'left';
  }
  c.fillStyle = 'rgba(246,241,231,.7)'; c.font = '600 11px "Cascadia Mono",Consolas,monospace'; c.fillText('Erreger ±' + de(s.amp * 100, 0) + ' cm', x0 - 30, ys + 58); c.textAlign = 'right'; c.fillText((s.lose ? 'loses' : 'festes') + ' Ende · L = 2 m · maßstäblich', x1 + 14, ys + 58); c.textAlign = 'left';
  // Resonanzkurve
  resonanzkurve(c, x0, S.h * (schmal ? .62 : .66), x1 - x0, S.h * (schmal ? .3 : .27));
}
function resonanzkurve(c, x, y, w, h) {
  const k = S.k, s = S.seil, fmax = 6.5, N = 260;
  if (!S.seilKurve) { S.seilKurve = []; for (let i = 0; i <= N; i++) S.seilKurve.push(k.seilTheorie(.05 + i / N * (fmax - .05))); }
  const vmax = Math.max(...S.seilKurve) * 1.08, fx = f => x + f / fmax * w, vy = v => y + h - Math.min(1, v / vmax) * h;
  c.fillStyle = 'rgba(2,6,20,.55)'; c.fillRect(x - 10, y - 26, w + 20, h + 50);
  c.strokeStyle = 'rgba(246,241,231,.25)'; c.lineWidth = 1; c.beginPath(); c.moveTo(x, y + h); c.lineTo(x + w, y + h); c.stroke();
  c.fillStyle = 'rgba(246,241,231,.75)'; c.font = '600 11px "Cascadia Mono",Consolas,monospace'; c.fillText(w < 420 ? 'Resonanz: Auslenkung/Erreger (Rechnung)' : 'Resonanzkurve: größte Auslenkung / Erreger (Rechnung)', x, y - 10);
  for (let nn = 1; nn < 9; nn++) { const f = k.seilEigen(nn); if (f > fmax) break; const px = fx(f); c.strokeStyle = 'rgba(246,241,231,.14)'; c.beginPath(); c.moveTo(px, y); c.lineTo(px, y + h); c.stroke(); c.fillStyle = 'rgba(246,241,231,.7)'; c.textAlign = 'center'; c.fillText('f' + String.fromCharCode(8320 + nn), px, y + h + 15); }
  for (let f = 1; f <= 6; f++) { c.fillStyle = 'rgba(246,241,231,.35)'; c.textAlign = 'center'; c.fillText(f + ' Hz', fx(f), y + h + 28); }
  c.textAlign = 'left';
  c.strokeStyle = CREME; c.lineWidth = 1.8; c.beginPath(); S.seilKurve.forEach((v, i) => { const px = fx(.05 + i / N * (fmax - .05)), py = vy(v); i ? c.lineTo(px, py) : c.moveTo(px, py); }); c.stroke();
  if (s.erreger) {
    const px = fx(s.f); c.strokeStyle = 'rgba(255,210,63,.6)'; c.setLineDash([3, 4]); c.beginPath(); c.moveTo(px, y); c.lineTo(px, y + h); c.stroke(); c.setLineDash([]);
    const g = k.seilInfo().verstaerkung; c.fillStyle = GELB; c.beginPath(); c.arc(px, vy(g), 5, 0, 7); c.fill();
    c.font = '700 11px "Cascadia Mono",Consolas,monospace'; c.textAlign = px > x + w - 120 ? 'right' : 'left'; c.fillText(' gemessen ' + de(g, 1) + '× ', px, vy(g) - 9); c.textAlign = 'left';
  }
}

// ---------------------------------------------------------------- zum Pruefen (Pane evtl. versteckt: rAF steht)
window.atomwerkWanne = {
  S, vorlage: id => vorlage(id), messen: () => { messen(); return { mess: S.mess, info: S.k.wanneInfo() }; },
  /** n Bilder rechnen und zeichnen (je 1/60 s) */
  bilder: (n = 1) => { for (let i = 0; i < n; i++) { schritt(1 / 60); if (S.vorlage === 'seil') zeichneSeil(); else zeichneWanne(performance.now()); } messen(); if (S.vorlage !== 'seil') zeichneWanne(performance.now()); return S.root.querySelector('.wa-mess').innerText; },
  /** Bild der Buehne als JPEG (data-URL); mitText: Titel und Messwerte wie in der Oberflaeche dazuschreiben */
  bild: (q = .85, mitText = false) => {
    const c = document.createElement('canvas'); c.width = S.cv.width; c.height = S.cv.height; const g = c.getContext('2d'); g.fillStyle = '#02061a'; g.fillRect(0, 0, c.width, c.height); g.drawImage(S.cv, 0, 0);
    if (mitText) {
      const d = c.width / S.w; g.scale(d, d); const v = V(S.vorlage);
      const gr = g.createLinearGradient(0, 0, S.w * .6, S.h * .5); gr.addColorStop(0, 'rgba(2,6,20,.8)'); gr.addColorStop(1, 'rgba(2,6,20,0)'); g.fillStyle = gr; g.fillRect(0, 0, S.w, S.h);
      g.fillStyle = GELB; g.font = '700 11.5px "Cascadia Mono",Consolas,monospace'; g.fillText((v.nr + ' / 0' + VORLAGEN.length + ' · WELLENWANNE'), 28, 40);
      const [a, b] = v.titel.split('<em>'); const gross = Math.min(110, Math.max(44, S.w * .085));
      g.fillStyle = CREME; g.font = `800 ${gross}px Bahnschrift,"Segoe UI",sans-serif`; g.fillText(a, 26, 48 + gross * .86); const wa = g.measureText(a).width;
      g.fillStyle = '#9fc3d8'; g.font = `italic 400 ${gross}px Georgia,serif`; g.fillText((b || '').replace('</em>', ''), 26 + wa, 48 + gross * .86);
      g.fillStyle = '#e4e8ef'; g.font = '16px "Segoe UI",sans-serif'; g.fillText(v.kurz, 28, 76 + gross);
      const zeilen = S.root.querySelector('.wa-mess').innerText.split('\n').filter(z => z.includes('\t')).slice(0, 4);
      g.font = '600 12.5px "Cascadia Mono",Consolas,monospace'; let y = 104 + gross; for (const z of zeilen) { g.fillStyle = 'rgba(2,6,20,.7)'; g.fillRect(22, y - 15, 420, 21); g.fillStyle = CREME; g.fillText(z.replace(/\t/g, '   '), 28, y); y += 22; }
    }
    return c.toDataURL('image/jpeg', q);
  },
};

einbinden();
