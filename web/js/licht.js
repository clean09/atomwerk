// Licht: Farbe aus Photonenenergie, Lampe und Spektrometer
export const HC = 1239.84198; // h·c in eV·nm
export const nmAusEv = ev => HC / ev;
export const evAusNm = nm => HC / nm;

export function bereich(nm) {
  return nm < 0.01 ? 'Gammastrahlung' : nm < 10 ? 'Röntgenstrahlung' : nm < 380 ? 'Ultraviolett' : nm <= 750 ? 'sichtbares Licht' : nm < 1e6 ? 'Infrarot' : 'Mikrowelle/Radio';
}
// Farbe einer Wellenlaenge (sichtbar nach Bruton, ausserhalb Ersatzfarben). Rueckgabe [r,g,b] 0..255
export function rgb(nm) {
  if (nm < 10) return [158, 240, 255];          // Roentgen
  if (nm < 380) return [185, 160, 255];         // UV: unsichtbar, hier lavendel
  if (nm > 750) return [214, 70, 78];           // IR: unsichtbar, hier dunkelrot
  let r = 0, g = 0, b = 0;
  if (nm < 440) { r = (440 - nm) / 60; b = 1; } else if (nm < 490) { g = (nm - 440) / 50; b = 1; } else if (nm < 510) { g = 1; b = (510 - nm) / 20; }
  else if (nm < 580) { r = (nm - 510) / 70; g = 1; } else if (nm < 645) { r = 1; g = (645 - nm) / 65; } else r = 1;
  const f = nm < 420 ? .35 + .65 * (nm - 380) / 40 : nm > 700 ? .35 + .65 * (750 - nm) / 50 : 1;
  return [r, g, b].map(v => Math.round(255 * Math.pow(Math.max(0, v * f), .8) * .85 + 38)); // etwas aufgehellt fuer den dunklen Grund
}
export const farbe = (nm, a = 1) => { const [r, g, b] = rgb(nm); return a === 1 ? `rgb(${r},${g},${b})` : `rgba(${r},${g},${b},${a})`; };
// Photonenfarbe aus Energie in MeV; null = Gamma (bisheriger Stil)
export function photonFarbe(eMeV) { const nm = nmAusEv(eMeV * 1e6); return nm < 0.01 ? null : farbe(nm); }

// bekannte Linien (Vakuum-Wellenlaengen in nm, NIST)
export const LINIEN = [
  [97.25, 'Ly-γ'], [102.57, 'Ly-β'], [121.57, 'Ly-α'], [184.95, 'Hg'], [253.73, 'Hg'], [410.29, 'H-δ'], [434.17, 'H-γ'], [486.27, 'H-β'],
  [589.3, 'Na-D'], [656.47, 'H-α'], [1005.2, 'Pa-δ'], [1094.1, 'Pa-γ'], [1282.2, 'Pa-β'], [1875.6, 'Pa-α'],
];
export function linienName(nm) { const l = LINIEN.find(([w]) => Math.abs(w - nm) / w < .006); return l ? l[1] : null; }
export const nmText = nm => nm >= 1000 ? (nm / 1000).toLocaleString('de-DE', { maximumFractionDigits: 2 }) + ' µm' : nm.toLocaleString('de-DE', { maximumFractionDigits: nm < 100 ? 1 : 0 }) + ' nm';

// ---------- Spektrometer ----------
const LMIN = 80, LMAX = 2000, BINS = 300, SCAN_E0 = .62, SCAN_DE = .04, SCAN_N = 330;
const binVon = nm => Math.floor(Math.log(nm / LMIN) / Math.log(LMAX / LMIN) * BINS);
const nmVonX = (x, w) => LMIN * Math.pow(LMAX / LMIN, x / w);
const xVonNm = (nm, w) => Math.log(nm / LMIN) / Math.log(LMAX / LMIN) * w;

export class Spektrometer {
  constructor() { this.leeren(); }
  leeren() { this.aus = new Float32Array(BINS); this.lampe = new Float32Array(BINS); this.durch = new Float32Array(BINS); this.zahl = 0; this.neu = true; this.scanG = new Float32Array(SCAN_N); this.scanD = new Float32Array(SCAN_N); this.scanI = 0; }
  // Scan-Lampe (Monochromator): faehrt die Energien 0,62 ... 13,8 eV in 0,04-eV-Schritten durch
  scanNaechste() { const i = this.scanI; this.scanI = (i + 1) % SCAN_N; return { i, e: (SCAN_E0 + i * SCAN_DE) * 1e-6 }; }
  scanGesendet(i) { this.scanG[i]++; }
  scanDurch(eMeV) { const i = Math.round((eMeV * 1e6 - SCAN_E0) / SCAN_DE); if (i >= 0 && i < SCAN_N && Math.abs(eMeV * 1e6 - SCAN_E0 - i * SCAN_DE) < .004) { this.scanD[i]++; this.neu = true; } }
  // art: 'aus' (vom Gas ausgesandt), 'lampe' (von der Lampe abgeschickt), 'durch' (hat die Kammer verlassen)
  zaehle(eMeV, art = 'aus') {
    const nm = nmAusEv(eMeV * 1e6), i = binVon(nm); if (i < 0 || i >= BINS) return false;
    this[art][i]++; if (art === 'aus') this.zahl++; this.neu = true; return true;
  }
  zeichne(canvas, modus) {
    const dpr = Math.min(devicePixelRatio || 1, 2), w = canvas.clientWidth, h = canvas.clientHeight; if (!w) return;
    if (canvas.width !== w * dpr) { canvas.width = w * dpr; canvas.height = h * dpr; }
    const g = canvas.getContext('2d'); g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, w, h);
    const unten = h - 22, oben = 14, hoch = unten - oben;
    // Regenbogenband und Bereiche
    for (let x = 0; x < w; x++) { const nm = nmVonX(x + .5, w); g.fillStyle = nm >= 380 && nm <= 750 ? farbe(nm, .9) : nm < 380 ? 'rgba(185,160,255,.16)' : 'rgba(214,70,78,.16)'; g.fillRect(x, unten + 2, 1, 6); }
    g.fillStyle = '#a9a8d6'; g.font = '10px "Cascadia Mono",Consolas,monospace'; g.textAlign = 'center';
    for (const nm of [100, 200, 400, 700, 1000, 2000]) { const x = xVonNm(nm, w); g.fillText(nm < 1000 ? nm + '' : nm / 1000 + 'µ', Math.min(w - 10, Math.max(10, x)), h - 2); }
    g.textAlign = 'left'; g.fillText('UV', 4, oben - 3); g.textAlign = 'right'; g.fillText('IR', w - 4, oben - 3); g.textAlign = 'center'; g.fillText('sichtbar', xVonNm(530, w), oben - 3);
    if (modus === 'durch') return this._durch(g, w, oben, hoch, unten);
    let max = 0; for (let i = 0; i < BINS; i++) max = Math.max(max, this.aus[i]);
    if (!max) { g.fillStyle = '#a9a8d6'; g.font = '12px "Segoe UI",sans-serif'; g.fillText('noch kein Licht angekommen', w / 2, oben + hoch / 2); return; }
    const marken = [];
    for (let i = 0; i < BINS; i++) {
      const c = this.aus[i]; if (!c) continue;
      const nm = LMIN * Math.pow(LMAX / LMIN, (i + .5) / BINS), x = (i + .5) / BINS * w, hh = Math.max(3, hoch * Math.sqrt(c / max));
      const gr = g.createLinearGradient(0, unten - hh, 0, unten); gr.addColorStop(0, farbe(nm, .15)); gr.addColorStop(1, farbe(nm, 1));
      g.fillStyle = gr; g.fillRect(x - 1.5, unten - hh, 3, hh);
      const n = linienName(nm); if (n && c / max > .08) marken.push([x, unten - hh, n, c]);
    }
    g.font = '600 10.5px "Segoe UI",sans-serif'; g.fillStyle = '#f6f1e7';
    marken.sort((a, b) => b[3] - a[3]).slice(0, 7).forEach(([x, y, n]) => g.fillText(n, Math.min(w - 16, Math.max(16, x)), Math.max(oben + 9, y - 4)));
  }
  _durch(g, w, oben, hoch, unten) {
    // Durchgelassener Anteil je Scan-Energie, bezogen auf den typischen Wert (Median): Einbrueche = Absorptionslinien
    const v = [], pts = [];
    for (let i = 0; i < SCAN_N; i++) if (this.scanG[i] >= 2) v.push(this.scanD[i] / this.scanG[i]);
    if (v.length < 20) { g.fillStyle = '#a9a8d6'; g.font = '12px "Segoe UI",sans-serif'; g.fillText(v.length ? 'Lampe fährt die Farben durch …' : 'Schalte die Lampe ein (alle Farben)', w / 2, oben + hoch / 2); }
    const med = v.length ? [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)] || 1 : 1;
    for (let i = 0; i < SCAN_N; i++) { if (this.scanG[i] < 2) continue; const ev = SCAN_E0 + i * SCAN_DE, nm = HC / ev; pts.push([xVonNm(nm, w), Math.min(1.15, this.scanD[i] / this.scanG[i] / med), nm, this.scanG[i]]); }
    pts.sort((a, b) => a[0] - b[0]);
    for (let k = 1; k < pts.length; k++) { const [x0, v0] = pts[k - 1], [x1, v1, nm] = pts[k]; g.strokeStyle = farbe(nm); g.lineWidth = 2; g.beginPath(); g.moveTo(x0, unten - hoch * .85 * v0); g.lineTo(x1, unten - hoch * .85 * v1); g.stroke(); }
    g.font = '600 10.5px "Segoe UI",sans-serif'; g.fillStyle = '#f6f1e7'; const gesetzt = [];
    for (const [x, vv, nm, n] of pts) { const ln = linienName(nm); if (ln && vv < .55 && n >= 4 && !gesetzt.some(gx => Math.abs(gx - x) < 22)) { gesetzt.push(x); g.fillText(ln, Math.min(w - 16, Math.max(16, x)), unten - hoch * .85 * vv + 13); } }

  }
}
