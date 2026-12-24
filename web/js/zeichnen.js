// Atomwerk: Zeichnen im flachen Zwei-Ton-Stil. Alles wird selbst gezeichnet, keine Bilder.
export const F = {
  nacht: '#0f1033', fleck1: '#1b1650', fleck2: '#2a1a66', creme: '#f6f1e7', leise: '#a9a8d6', bedien: '#3ee6c1',
  proton: ['#ff5a5f', '#c22f45'], neutron: ['#8fa3c8', '#566a96'], elektron: ['#ffd23f', '#e0a400'],
  myon: ['#ff9a3c', '#d06a10'], tau: ['#e8742a', '#a84a10'], neutrino: '#3ee6c1', energie: '#fff4b8',
  wz: ['#e056fd', '#a22fc0'], higgs: ['#ffc857', '#d6962a'], meson: ['#b388ff', '#7d4fd6'], baryon: ['#ff8fa3', '#cf5670'],
  quark: { rot: ['#ff4d6d', '#c22a48'], gruen: ['#3ddc84', '#1f9d57'], blau: ['#4da3ff', '#2a6fc4'] }, wall: '#ff9a3c',
};
export const SYMBOLE = ['n','H','He','Li','Be','B','C','N','O','F','Ne','Na','Mg','Al','Si','P','S','Cl','Ar','K','Ca','Sc','Ti','V','Cr','Mn','Fe','Co','Ni','Cu','Zn','Ga','Ge','As','Se','Br','Kr','Rb','Sr','Y','Zr','Nb','Mo','Tc','Ru','Rh','Pd','Ag','Cd','In','Sn','Sb','Te','I','Xe','Cs','Ba','La','Ce','Pr','Nd','Pm','Sm','Eu','Gd','Tb','Dy','Ho','Er','Tm','Yb','Lu','Hf','Ta','W','Re','Os','Ir','Pt','Au','Hg','Tl','Pb','Bi','Po','At','Rn','Fr','Ra','Ac','Th','Pa','U','Np','Pu','Am','Cm','Bk','Cf','Es','Fm','Md','No','Lr','Rf','Db','Sg','Bh','Hs','Mt','Ds','Rg','Cn','Nh','Fl','Mc','Lv','Ts','Og'];
const HOCH = '⁰¹²³⁴⁵⁶⁷⁸⁹';
export const hoch = n => String(n).split('').map(c => HOCH[+c]).join('');
export const kernName = (z, n) => z === 0 && n === 1 ? 'n' : z === 1 && n === 0 ? 'p' : hoch(z + n) + (SYMBOLE[z] || '?');

// ---------- Hintergrund in flachen Schichten ----------
let saat = 7; const zf = () => (saat = (saat * 16807) % 2147483647) / 2147483647;
const flecken = Array.from({ length: 7 }, (_, i) => ({ x: zf(), y: zf(), r: .18 + zf() * .28, f: i % 2 ? F.fleck1 : F.fleck2, t: .2 + zf() * .5 }));
const sterne = Array.from({ length: 150 }, () => ({ x: zf(), y: zf(), r: .6 + zf() * 1.8, t: .15 + zf() * .85, p: zf() * 6.28 }));
export function hintergrund(g, W, H, t, versatz = 0) {
  g.fillStyle = F.nacht; g.fillRect(0, 0, W, H);
  for (const f of flecken) {
    g.globalAlpha = .55; g.fillStyle = f.f; g.beginPath();
    g.ellipse((((f.x + t * .004 * f.t + versatz * .00004 * f.t) % 1.3 + 1.3) % 1.3 - .15) * W, f.y * H, f.r * W, f.r * W * .6, 0, 0, 7); g.fill();
  }
  for (const s of sterne) {
    g.globalAlpha = .25 + .55 * s.t * (.6 + .4 * Math.sin(t * 1.3 + s.p)); g.fillStyle = s.t > .7 ? F.energie : F.leise;
    g.beginPath(); g.arc((((s.x + t * .006 * s.t + versatz * .00008 * s.t) % 1) + 1) % 1 * W, s.y * H, s.r * s.t, 0, 7); g.fill();
  }
  g.globalAlpha = 1;
}

// ---------- Grundformen ----------
export function kugel(g, x, y, r, hell, dunkel, zeichen, zfarbe) {
  g.save(); g.beginPath(); g.arc(x, y, r, 0, 7); g.fillStyle = hell; g.fill(); g.clip();
  g.beginPath(); g.arc(x + r * .34, y + r * .38, r * .98, 0, 7); g.fillStyle = dunkel; g.globalAlpha = .55; g.fill();
  g.globalAlpha = 1; g.beginPath(); g.arc(x - r * .12, y - r * .14, r * .9, 0, 7); g.fillStyle = hell; g.fill();
  g.globalAlpha = .5; g.fillStyle = '#fff'; g.beginPath(); g.ellipse(x - r * .36, y - r * .42, r * .2, r * .13, -.6, 0, 7); g.fill();
  g.restore();
  if (zeichen && r > 4.2) {
    g.fillStyle = zfarbe || '#fff'; g.font = `700 ${r * (zeichen.length > 1 ? .82 : 1.05)}px Bahnschrift,sans-serif`;
    g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(zeichen, x, y + r * .05); g.textBaseline = 'alphabetic';
  }
}
export function streifen(g, x, y, r) { // Kennzeichen fuer Antiteilchen
  g.save(); g.beginPath(); g.arc(x, y, r, 0, 7); g.clip(); g.strokeStyle = 'rgba(15,16,51,.5)'; g.lineWidth = Math.max(1.2, r * .16);
  for (let i = -3; i <= 3; i++) { g.beginPath(); g.moveTo(x + i * r * .45 - r, y + r); g.lineTo(x + i * r * .45 + r, y - r); g.stroke(); }
  g.restore();
}
export function schein(g, x, y, r, f, a) {
  g.globalCompositeOperation = 'lighter'; g.globalAlpha = a; g.fillStyle = f;
  for (let i = 3; i > 0; i--) { g.beginPath(); g.arc(x, y, r * i / 3, 0, 7); g.fill(); }
  g.globalAlpha = 1; g.globalCompositeOperation = 'source-over';
}
export function photon(g, x, y, wx, wy, R, a = 1, f = F.energie, wellen = 12) {
  g.save(); g.translate(x, y); g.rotate(Math.atan2(wy, wx)); schein(g, 0, 0, R * 1.4, f, a * (f === F.energie ? .12 : .22));
  g.globalAlpha = a; g.strokeStyle = f; g.lineWidth = Math.max(1.6, R * .2); g.lineCap = 'round'; g.lineJoin = 'round'; g.beginPath();
  for (let i = -16; i <= 16; i++) { const u = i / 16, px = u * R * 2, py = Math.sin(u * wellen) * R * .55 * Math.exp(-u * u * 3.2); i === -16 ? g.moveTo(px, py) : g.lineTo(px, py); }
  g.stroke(); g.restore(); g.globalAlpha = 1;
}

// ---------- Kerne als Haufen aus Nukleonen (als Bild zwischengespeichert) ----------
const FEST = { 2: [[-.5, 0], [.5, 0]], 3: [[0, -.58], [-.5, .29], [.5, .29]], 4: [[-.5, 0], [.5, 0], [0, -.87], [0, .87]] };
const lager = new Map();
export function kernBild(z, n, R) {
  const A = z + n, Rk = Math.max(3, Math.round(R)), key = z + '_' + n + '_' + Rk;
  let c = lager.get(key); if (c) return c;
  if (lager.size > 900) lager.clear();
  const rand = 3, dpr = Math.min(devicePixelRatio || 1, 2), gr = (Rk + rand) * 2;
  c = document.createElement('canvas'); c.width = c.height = gr * dpr; c.halb = gr / 2;
  const g = c.getContext('2d'); g.scale(dpr, dpr);
  const m = gr / 2; let pos = [], rn;
  if (A === 1) { pos = [[0, 0]]; rn = Rk; }
  else if (FEST[A]) { rn = Rk / (A === 2 ? 1.86 : 1.92); pos = FEST[A].map(p => [p[0] * rn * 1.72, p[1] * rn * 1.72]); }
  else { rn = Math.min(Rk, Rk * 1.12 / Math.sqrt(A)); for (let i = 0; i < A; i++) { const rr = Math.sqrt((i + .5) / A) * (Rk - rn * .92), w = i * 2.39996 + z; pos.push([Math.cos(w) * rr, Math.sin(w) * rr]); } }
  const teile = pos.map((p, i) => ({ x: p[0], y: p[1], p: Math.floor((i + 1) * z / A) > Math.floor(i * z / A) }));
  if (FEST[A]) { let rest = z; teile.forEach(t => t.p = false); for (const i of (A === 4 ? [0, 1, 2, 3] : A === 3 ? (z === 1 ? [0, 1, 2] : [1, 2, 0]) : [0, 1])) if (rest-- > 0) teile[i].p = true; }
  teile.sort((a, b) => a.y - b.y);
  for (const t of teile) t.p ? kugel(g, m + t.x, m + t.y, rn, F.proton[0], F.proton[1], rn > 5.5 ? '+' : '') : kugel(g, m + t.x, m + t.y, rn, F.neutron[0], F.neutron[1]);
  lager.set(key, c); return c;
}
// Anzeigeradius eines Kerns in Pixeln: maßstäblich, aber nie zu klein zum Erkennen
export const kernRadius = (A, rFm, massstab) => Math.max(rFm * massstab * 1.1, 6.5 * Math.pow(A, .34));

// ---------- Stil eines Katalog-Teilchens ----------
export function stilVon(t) {
  const k = t.key, anti = k.includes('~');
  if (k === 'gamma') return { form: 'photon', r: 9 };
  if (k === 'g') return { form: 'kugel', f: ['#d9f99d', '#84cc16'], r: 6, z: 'g', zf: '#1a2e05' };
  if (k.startsWith('nu_')) return { form: 'geist', r: 3.5, anti };
  if (k === 'e-') return { form: 'kugel', f: F.elektron, r: 5.5, z: '−', zf: '#5a4300', spur: F.elektron[0] };
  if (k === 'e+') return { form: 'kugel', f: F.elektron, r: 5.5, z: '+', zf: '#d6293a', spur: F.elektron[0] };
  if (k.startsWith('mu')) return { form: 'kugel', f: F.myon, r: 6.5, z: 'μ', zf: '#3d1d00', spur: F.myon[0], anti: k === 'mu+' };
  if (k.startsWith('tau')) return { form: 'kugel', f: F.tau, r: 7.5, z: 'τ', zf: '#fff', anti: k === 'tau+' };
  if (k === 'W+' || k === 'W-' || k === 'Z') return { form: 'blase', f: F.wz, r: 13, z: t.symbol };
  if (k === 'H') return { form: 'blase', f: F.higgs, r: 14, z: 'H' };
  if (t.klasse === 'quark') { const f = [F.quark.rot, F.quark.gruen, F.quark.blau][t.generation % 3]; return { form: 'kugel', f, r: 6, z: t.symbol[0], anti }; }
  if (k === 'p~') return { form: 'kugel', f: F.proton, r: 9, z: '−', anti: true };
  if (k === 'n~') return { form: 'kugel', f: F.neutron, r: 9, z: '', anti: true };
  if (Math.abs(t.baryonenzahl) > .5) return { form: 'kugel', f: F.baryon, r: 9.5, z: t.symbol.replace(/[⁺⁻⁰~̄]/g, '').slice(0, 1), anti: t.baryonenzahl < 0 };
  return { form: 'kugel', f: F.meson, r: 7.5, z: t.symbol.replace(/[⁺⁻⁰~̄]/g, '').slice(0, 1), anti };
}
export function zeichneTeilchen(g, st, x, y, r, vx, vy, t, virtuell) {
  if (st.form === 'photon') { photon(g, x, y, vx || 1, vy || 0, r); return; }
  if (st.form === 'geist') { schein(g, x, y, r * 2.6, F.neutrino, .1); g.globalAlpha = .6; g.fillStyle = F.neutrino; g.beginPath(); g.arc(x, y, r, 0, 7); g.fill(); g.globalAlpha = 1; if (st.anti) streifen(g, x, y, r); return; }
  if (st.form === 'blase') {
    const rr = r * (1 + .08 * Math.sin(t * 26)); schein(g, x, y, rr * 2.3, st.f[0], .14);
    g.globalAlpha = virtuell ? .7 : .9; g.fillStyle = st.f[0]; g.beginPath(); g.arc(x, y, rr, 0, 7); g.fill(); g.globalAlpha = 1;
    g.fillStyle = '#fff'; g.font = `700 ${rr * .95}px Bahnschrift,sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(st.z, x, y); g.textBaseline = 'alphabetic'; return;
  }
  kugel(g, x, y, r, st.f[0], st.f[1], st.z, st.zf); if (st.anti) streifen(g, x, y, r);
}
// kleines Vorschaubild fuer Baukasten und Tafeln
export function vorschau(canvas, zeichner) {
  const dpr = Math.min(devicePixelRatio || 1, 2), w = canvas.clientWidth || 44, h = canvas.clientHeight || 44;
  canvas.width = w * dpr; canvas.height = h * dpr; const g = canvas.getContext('2d'); g.scale(dpr, dpr); zeichner(g, w / 2, h / 2, Math.min(w, h) / 2);
}
