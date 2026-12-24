// Rechenhelfer fuer das Radar Lab (Web Worker, eigene WASM-Instanz): rechnet Polardiagramme σ(Azimut) im Hintergrund,
// damit die Oberflaeche fluessig bleibt (der runde Rumpf hat bis zu 40 000 Rechenfacetten, ~3 ms je Richtung).
// Gestaffelt: erst 45 Richtungen, dann jeweils doppelt so fein bis zur Zielaufloesung; nach jedem Durchgang ein Zwischenstand.
import { ladeKern } from './kern.js';

let k = null, auftrag = null, laeuft = false, koerperJetzt = '';
const cache = new Map(); // fertige Kurven nach Schluessel
const bereit = ladeKern().then(x => { k = x; });

onmessage = async e => {
  await bereit;
  const A = e.data; if (A.typ !== 'auftrag') return;
  A.kurven.forEach(c => { c.key = [c.v, c.g, A.mat, A.wert, A.ghz, A.pol, A.el, c.n].join('|'); c.st = null; });
  auftrag = A;
  if (!laeuft) { laeuft = true; setTimeout(arbeit, 0); }
};

function strides(n, billig) {
  const s = []; let st = n / 45; // 45 Richtungen als erster Blick
  if (billig) st = n / 360;
  while (Number.isInteger(st) && st >= 1) { s.push(st); if (st === 1) break; st /= 2; }
  if (s.at(-1) !== 1) s.push(1);
  return s;
}
function melden(A, c, fertig) {
  const st = c.st, db = st.db, d = st.fertigStride, m = db.length / d, kompakt = new Float64Array(m);
  for (let i = 0; i < m; i++) kompakt[i] = db[i * d];
  postMessage({ typ: 'kurve', gen: A.gen, name: c.name, key: c.key, n: db.length, db: kompakt, fertig, prozent: st.gemacht / db.length, ms: st.ms, facetten: st.facetten }, [kompakt.buffer]);
}
function arbeit() {
  const A = auftrag; if (!A) { laeuft = false; return; }
  const c = A.kurven.find(c => !c.fertig);
  if (!c) { laeuft = false; postMessage({ typ: 'fertig', gen: A.gen }); return; }
  if (cache.has(c.key)) { const db = cache.get(c.key); c.st = { db, fertigStride: 1, gemacht: db.length, ms: 0, facetten: 0 }; c.fertig = true; melden(A, c, true); setTimeout(arbeit, 0); return; }
  const t0 = performance.now();
  if (!c.st) {
    const kk = [c.v, c.g, A.ghz].join('|');
    k.radarFrequenz(A.ghz); // vor dem Koerper: das Netz gekruemmter Koerper haengt von λ ab
    if (koerperJetzt !== kk) { k.radarKoerper(c.v, c.g); koerperJetzt = kk; }
    k.radarMaterial(A.mat, A.wert); k.radarPol(A.pol);
    const facetten = k.radarInfo().facetten, billig = facetten < 3000;
    const db = new Float64Array(c.n).fill(NaN), ss = strides(c.n, billig);
    c.st = { db, ss, pass: 0, i: 0, fertigStride: 0, gemacht: 0, ms: 0, facetten };
    if (billig) { // erster Durchgang in einem Aufruf ueber die Schnittstelle radarPolar
      const p = k.radarPolar(A.el, 360), st = c.n / 360;
      for (let i = 0; i < 360; i++) db[i * st] = p[i];
      c.st.gemacht = 360; c.st.fertigStride = st; c.st.pass = 1; c.st.ms += performance.now() - t0;
      melden(A, c, c.n === 360); if (c.n === 360) { c.fertig = true; cache.set(c.key, db); }
      setTimeout(arbeit, 0); return;
    }
  } else {
    const kk = [c.v, c.g, A.ghz].join('|');
    if (koerperJetzt !== kk) { k.radarFrequenz(A.ghz); k.radarKoerper(c.v, c.g); koerperJetzt = kk; k.radarMaterial(A.mat, A.wert); k.radarPol(A.pol); }
  }
  const st = c.st, db = st.db;
  while (performance.now() - t0 < 30) {
    const s = st.ss[st.pass];
    if (s === undefined) break;
    if (st.i >= c.n) { st.fertigStride = s; st.pass++; st.i = 0; melden(A, c, st.pass >= st.ss.length); if (st.pass >= st.ss.length) { c.fertig = true; cache.set(c.key, db); if (cache.size > 24) cache.delete(cache.keys().next().value); break; } continue; }
    if (Number.isNaN(db[st.i])) { db[st.i] = 10 * Math.log10(Math.max(k.radarRcs(st.i * 360 / c.n, A.el), 1e-15)); st.gemacht++; }
    st.i += s;
  }
  st.ms += performance.now() - t0;
  setTimeout(arbeit, 0);
}
