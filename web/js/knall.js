// Atomwerk: grosse Explosion ueber das ganze Fenster, wenn eine Kettenreaktion ueberkritisch wird (reine Darstellung)
const ease = t => 1 - Math.pow(1 - Math.min(1, Math.max(0, t)), 3);
export function explosion({ spaltungen, mev, k, nochmal, schliessen }) {
  const alt = document.getElementById('knall'); if (alt) alt.remove();
  const w = document.createElement('div'); w.id = 'knall'; w.className = 'knall';
  w.innerHTML = '<canvas></canvas><div class="knall-karte" hidden><div class="kk-kopf">Überkritisch</div><h2>Die Kettenreaktion ist außer Kontrolle.</h2><p class="kk-lead"></p><div class="kk-zahlen"></div><p class="kk-echt"></p><div class="kk-knoepfe"><button class="gross akz" data-k="nochmal">Nochmal bauen</button><button class="gross" data-k="zu">Zur freien Kammer</button></div></div>';
  document.body.append(w);
  const cv = w.firstChild, g = cv.getContext('2d'), karte = w.lastChild, dpr = Math.min(devicePixelRatio || 1, 2);
  let W = 0, H = 0; const mass = () => { W = innerWidth; H = innerHeight; cv.width = W * dpr; cv.height = H * dpr; g.setTransform(dpr, 0, 0, dpr, 0, 0); }; mass(); addEventListener('resize', mass);
  const zahl = (x, n = 0) => x.toLocaleString('de-DE', { minimumFractionDigits: n, maximumFractionDigits: n });
  karte.querySelector('.kk-lead').textContent = `Jede Spaltung hat im Schnitt mehr als eine weitere ausgelöst (k = ${zahl(k, 2)}). Dann wächst die Zahl der Spaltungen lawinenartig.`;
  karte.querySelector('.kk-zahlen').innerHTML = `<div><b>${zahl(spaltungen)}</b><span>Spaltungen in deiner Kammer</span></div><div><b>${zahl(mev)} MeV</b><span>frei geworden</span></div><div><b>≈ 200 MeV</b><span>pro Spaltung</span></div>`;
  karte.querySelector('.kk-echt').innerHTML = '<b>In echt:</b> In 1 kg Uran-235 stecken rund 2,5 · 10²⁴ Kerne. Werden alle gespalten, wird so viel Energie frei wie bei 20 000 Tonnen TNT. Dafür verdoppelt sich die Zahl der Spaltungen etwa 80-mal in einer Millionstel Sekunde. Ein Kernkraftwerk hält k dagegen genau bei 1.';
  const ende = f => { lauf = false; removeEventListener('resize', mass); w.remove(); f && f(); };
  karte.querySelector('[data-k=nochmal]').onclick = () => ende(nochmal); karte.querySelector('[data-k=zu]').onclick = () => ende(schliessen);
  const ruhig = matchMedia('(prefers-reduced-motion: reduce)').matches, t0 = performance.now(); let lauf = true;
  const funken = Array.from({ length: 70 }, (_, i) => ({ a: Math.random() * Math.PI, v: .3 + Math.random() * .9, r: 2 + Math.random() * 4, d: Math.random() * .4 }));
  const wolke = Array.from({ length: 16 }, (_, i) => ({ a: i / 16 * Math.PI * 2, r: .55 + Math.random() * .35, s: .5 + Math.random() }));
  function mal(jetzt) {
    if (!lauf) return;
    const t = ruhig ? 6 : (jetzt - t0) / 1000, S = Math.min(W, H), bx = W / 2, by = H * .62;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const zit = t < 2.2 && !ruhig ? (2.2 - t) * 7 : 0; g.translate((Math.random() - .5) * zit, (Math.random() - .5) * zit);
    // Himmel und Boden
    const glut = Math.max(0, 1 - t / 7), him = g.createLinearGradient(0, 0, 0, by);
    him.addColorStop(0, '#0f1033'); him.addColorStop(.55, `rgb(${Math.round(60 + 150 * glut)},${Math.round(28 + 50 * glut)},${Math.round(70 - 20 * glut)})`); him.addColorStop(1, `rgb(${Math.round(120 + 135 * glut)},${Math.round(60 + 110 * glut)},${Math.round(50 + 20 * glut)})`);
    g.fillStyle = him; g.fillRect(-20, -20, W + 40, H + 40); g.fillStyle = '#0a0b26'; g.fillRect(-20, by, W + 40, H);
    // Druckwelle am Boden und in der Luft
    const dw = ease((t - .15) / 2.4);
    if (t > .15 && dw < 1) { g.strokeStyle = '#fff4b8'; g.globalAlpha = (1 - dw) * .8; g.lineWidth = 6 + 20 * (1 - dw); g.beginPath(); g.ellipse(bx, by, dw * W * .75, dw * W * .09, 0, 0, 7); g.stroke(); g.lineWidth = 3; g.beginPath(); g.arc(bx, by, dw * S * 1.1, Math.PI, 0); g.stroke(); g.globalAlpha = 1; }
    // Pilz: Stiel, Kragen, Kappe
    const auf = ease((t - .9) / 3.6), kugel = ease(t / 1.1), R = S * (.1 + .12 * kugel + .05 * auf), cy = by - R * .6 - auf * S * .22;
    if (auf > 0) {
      const sb = R * (.34 - .08 * auf); g.fillStyle = '#b8472e'; g.beginPath(); g.moveTo(bx - sb * 1.9, by); g.quadraticCurveTo(bx - sb, by - (by - cy) * .35, bx - sb, cy); g.lineTo(bx + sb, cy); g.quadraticCurveTo(bx + sb, by - (by - cy) * .35, bx + sb * 1.9, by); g.fill();
      g.fillStyle = '#d9633a'; g.beginPath(); g.moveTo(bx - sb * .2, by); g.lineTo(bx - sb * .2, cy); g.lineTo(bx + sb * .55, cy); g.quadraticCurveTo(bx + sb * .6, by - (by - cy) * .3, bx + sb * 1.2, by); g.fill();
      g.fillStyle = '#b8472e'; g.beginPath(); g.ellipse(bx, by, R * (1 + auf * 1.2), R * .16, 0, Math.PI, 0); g.fill();
      g.strokeStyle = '#f2a65a'; g.lineWidth = R * .07; g.globalAlpha = auf * .9; g.beginPath(); g.ellipse(bx, cy + R * .75, R * .75, R * .13, 0, 0, 7); g.stroke(); g.globalAlpha = 1;
    }
    const heiss = Math.max(0, 1 - t / 3.2), kap = (dx, dy, f, farbe) => { g.fillStyle = farbe; for (const c of wolke) { const rr = R * c.r * f, wob = ruhig ? 0 : Math.sin(t * c.s * 1.3 + c.a * 3) * R * .03; g.beginPath(); g.ellipse(bx + dx + Math.cos(c.a) * R * .62 * f * (1 + auf * .35), cy + dy + Math.sin(c.a) * R * .3 * f + wob, rr * (1 + auf * .25), rr * (1 - auf * .22), 0, 0, 7); g.fill(); } };
    kap(0, R * .1, 1.06, '#8f3327'); kap(0, 0, 1, heiss > .5 ? '#ffd23f' : '#e8743b'); kap(-R * .1, -R * .12, .72, heiss > .5 ? '#fff4b8' : '#f2a65a'); if (heiss > 0) { g.globalAlpha = heiss; kap(-R * .08, -R * .1, .5, '#ffffff'); g.globalAlpha = 1; }
    // Funken
    if (!ruhig) for (const f of funken) { const ft = t - f.d; if (ft < 0 || ft > 3) continue; const d = ease(ft / 2.6) * S * f.v; g.globalAlpha = 1 - ft / 3; g.fillStyle = '#ffd23f'; g.beginPath(); g.arc(bx + Math.cos(f.a) * d, by - Math.sin(f.a) * d * .8 + ft * ft * 24, f.r, 0, 7); g.fill(); }
    g.globalAlpha = 1;
    // Blitz
    const blitz = t < .12 ? 1 : Math.max(0, 1 - (t - .12) / .9); if (blitz > 0) { g.fillStyle = `rgba(255,252,235,${blitz})`; g.fillRect(-20, -20, W + 40, H + 40); }
    if (t > 4.4 && karte.hidden) { karte.hidden = false; karte.querySelector('button').focus(); }
    if (!ruhig || karte.hidden) requestAnimationFrame(mal);
  }
  requestAnimationFrame(mal);
}

/** Kleiner Jubel-Moment fuer die Spielwiese: Lichtblitz ueber das Fenster und eine Karte, die nach ein paar Sekunden verschwindet. */
const warteschlange = [];
/** Wartende Meilensteine einer Quelle (m.quelle) verwerfen, z. B. beim Verlassen eines Spielwiese-Modus */
export function meilensteineVerwerfen(quelle) { for (let i = warteschlange.length - 1; i >= 0; i--) if (warteschlange[i].quelle === quelle) warteschlange.splice(i, 1); }
export function meilenstein(m) {
  if (document.querySelector('.meilenstein:not(.weg)')) { warteschlange.push(m); return; }
  const { titel, text, echt, farbe = '#ffd23f' } = m;
  document.querySelectorAll('.meilenstein').forEach(x => x.remove());
  const el = document.createElement('div'); el.className = 'meilenstein'; el.style.setProperty('--glut', farbe);
  el.innerHTML = `<div class="ms-glut"></div><div class="ms-karte" role="status"><small>Meilenstein</small><h3></h3><p class="ms-text"></p><p class="ms-echt"><b>In echt:</b> <span></span></p></div>`;
  el.querySelector('h3').textContent = titel; el.querySelector('.ms-text').textContent = text; el.querySelector('.ms-echt span').textContent = echt;
  document.body.append(el);
  let zu = () => { el.classList.add('weg'); zu = () => {}; setTimeout(() => { el.remove(); if (warteschlange.length) meilenstein(warteschlange.shift()); }, 500); };
  el.querySelector('.ms-karte').onclick = () => zu();
  setTimeout(() => zu(), warteschlange.length ? 5500 : 8000);
}
