// Atomwerk: Elemente-Jagd. Sammelt jedes Nuklid, das in der Kammer durch eine echte Reaktion oder einen Zerfall entsteht.
// Gezaehlt wird nur, was der Kern als Ereignis meldet (Ausgang einer Reaktion, der nicht schon als gleicher Kern im Eingang stand).
// Hingesetzte Kerne erzeugen kein Ereignis und zaehlen deshalb nicht.
import { SYMBOLE, hoch } from './zeichnen.js';

export const SCHLUESSEL = 'atomwerk.jagd.v1', VERSION = 1;
// Element-Kriterium von IUPAC/IUPAP (Pure Appl. Chem. 63 (1991) 879): ein neues Element gilt erst als entdeckt, wenn sein Kern
// mindestens 1e-14 s lebt (so lange braucht eine Elektronenhuelle). Kurzlebigere Kerne (z. B. 5Li, 8Be) kommen nur in die Nuklidsammlung.
export const MIN_LG = -14;
export const NAMEN = ['Neutron', 'Wasserstoff', 'Helium', 'Lithium', 'Beryllium', 'Bor', 'Kohlenstoff', 'Stickstoff', 'Sauerstoff', 'Fluor', 'Neon', 'Natrium', 'Magnesium', 'Aluminium', 'Silicium', 'Phosphor', 'Schwefel', 'Chlor', 'Argon', 'Kalium', 'Calcium', 'Scandium', 'Titan', 'Vanadium', 'Chrom', 'Mangan', 'Eisen', 'Cobalt', 'Nickel', 'Kupfer', 'Zink', 'Gallium', 'Germanium', 'Arsen', 'Selen', 'Brom', 'Krypton', 'Rubidium', 'Strontium', 'Yttrium', 'Zirconium', 'Niob', 'Molybdän', 'Technetium', 'Ruthenium', 'Rhodium', 'Palladium', 'Silber', 'Cadmium', 'Indium', 'Zinn', 'Antimon', 'Tellur', 'Iod', 'Xenon', 'Cäsium', 'Barium', 'Lanthan', 'Cer', 'Praseodym', 'Neodym', 'Promethium', 'Samarium', 'Europium', 'Gadolinium', 'Terbium', 'Dysprosium', 'Holmium', 'Erbium', 'Thulium', 'Ytterbium', 'Lutetium', 'Hafnium', 'Tantal', 'Wolfram', 'Rhenium', 'Osmium', 'Iridium', 'Platin', 'Gold', 'Quecksilber', 'Thallium', 'Blei', 'Bismut', 'Polonium', 'Astat', 'Radon', 'Francium', 'Radium', 'Actinium', 'Thorium', 'Protactinium', 'Uran', 'Neptunium', 'Plutonium', 'Americium', 'Curium', 'Berkelium', 'Californium', 'Einsteinium', 'Fermium', 'Mendelevium', 'Nobelium', 'Lawrencium', 'Rutherfordium', 'Dubnium', 'Seaborgium', 'Bohrium', 'Hassium', 'Meitnerium', 'Darmstadtium', 'Roentgenium', 'Copernicium', 'Nihonium', 'Flerovium', 'Moscovium', 'Livermorium', 'Tennessin', 'Oganesson'];
const HOCHZ = '⁰¹²³⁴⁵⁶⁷⁸⁹', SYM_Z = new Map(SYMBOLE.map((s, i) => [s, i]));
const nn = (z, n) => z === 0 && n === 1 ? 'n' : z === 1 && n === 0 ? 'p' : hoch(z + n) + SYMBOLE[z];
const nuk = (z, a) => hoch(a) + SYMBOLE[z];

/** Name aus dem Ereignisstrom -> [Z, N] oder null (kein Kern, freies Neutron). "²⁴Mg*", "¹H (Atom, n=3)", "p" */
export function zuKern(name) {
  if (typeof name !== 'string') return null;
  if (name === 'p' || name.startsWith('p*')) return [1, 0];
  let i = 0, a = '';
  while (i < name.length && HOCHZ.includes(name[i])) a += HOCHZ.indexOf(name[i++]);
  if (!a) return null;
  const m = /^[A-Z][a-z]?/.exec(name.slice(i)); if (!m) return null;
  const z = SYM_Z.get(m[0]); if (!z) return null; // z = 0 (Neutron) oder unbekannt
  const n = +a - z; return n >= 0 ? [z, n] : null;
}

/** Sammlung mit austauschbarem Speicher (localStorage oder Attrappe fuer die Pruefung) */
export function neueJagd(speicher, schluessel = SCHLUESSEL) {
  let lgT = null; // (z, n) -> log10(T1/2 in s); 99 stabil, -99 bzw. fehlend = unbekannt (zaehlt dann)
  const lebtLange = (z, n) => { const l = lgT ? lgT(z, n) : null; return l == null || l <= -99 || l >= MIN_LG; };
  const leer = () => ({ v: VERSION, nuklide: {}, elemente: {} });
  const laden = () => {
    try { const o = JSON.parse(speicher?.getItem(schluessel) || 'null'); if (o && o.v === VERSION && o.nuklide && o.elemente) return o; } catch (e) { /* kaputt: neu anfangen */ }
    return leer();
  };
  let d = laden(); const hoerer = [];
  const speichern = () => { try { speicher?.setItem(schluessel, JSON.stringify(d)); } catch (e) { /* Speicher voll oder gesperrt */ } };
  return {
    /** Ereignisse aus A.k.ereignisse() einspeisen. Gibt die neuen Funde zurueck. */
    ereignisse(evs, info = {}) {
      const neu = [];
      for (const e of evs || []) {
        if (!e || !e.eingaenge?.length || !e.ausgaenge?.length) continue; // ohne Eingang kein Vorgang (Setzen erzeugt keins)
        const ein = new Set(e.eingaenge.map(x => zuKern(x.name)).filter(Boolean).map(k => k.join('_')));
        for (const x of e.ausgaenge) {
          const k = zuKern(x.name); if (!k) continue;
          const key = k.join('_'); if (ein.has(key) || d.nuklide[key]) continue; // gleicher Kern wie vorher: nichts Neues (Streuung, Abregung, Huelle)
          const rec = { t: info.zeit ?? Date.now(), gl: String(e.gleichung || '').slice(0, 140), p: e.prozess || '', s: String(info.szene || '').slice(0, 60) };
          d.nuklide[key] = rec; const elementNeu = !d.elemente[k[0]] && lebtLange(k[0], k[1]);
          if (elementNeu) d.elemente[k[0]] = { k: key, ...rec };
          neu.push({ z: k[0], n: k[1], key, elementNeu, ...rec });
        }
      }
      if (neu.length) { speichern(); for (const f of hoerer) f(neu, info); }
      return neu;
    },
    stand() { return { elemente: Object.keys(d.elemente).length, nuklide: Object.keys(d.nuklide).length }; },
    hatElement: z => !!d.elemente[z], element: z => d.elemente[z] || null, nuklid: key => d.nuklide[key] || null,
    nuklidSet: () => new Set(Object.keys(d.nuklide)),
    isotope: z => Object.keys(d.nuklide).filter(k => +k.split('_')[0] === z).map(k => +k.split('_')[1]).sort((a, b) => a - b),
    neuestes() { let b = null; for (const [z, r] of Object.entries(d.elemente)) if (!b || r.t > b.t) b = { z: +z, ...r }; return b; },
    zuruecksetzen() { d = leer(); try { speicher?.removeItem(schluessel); } catch (e) { /* egal */ } },
    neuLaden() { d = laden(); },
    lebtLange,
    /** Halbwertszeiten aus A.k.karte() setzen und alte Element-Funde nach dem 1e-14-s-Kriterium nachpruefen */
    setzeKarte(daten) {
      const m = new Map(); for (const [z, n, lg, , stabil] of daten || []) m.set(z + '_' + n, stabil ? 99 : lg);
      lgT = (z, n) => m.has(z + '_' + n) ? m.get(z + '_' + n) : null;
      let geaendert = false;
      for (const [z, e] of Object.entries(d.elemente)) {
        const [ez, en] = e.k.split('_').map(Number); if (lebtLange(ez, en)) continue;
        let b = null; for (const [key, r] of Object.entries(d.nuklide)) { const [kz, kn] = key.split('_').map(Number); if (kz === +z && lebtLange(kz, kn) && (!b || r.t < b.r.t)) b = { key, r }; }
        if (b) d.elemente[z] = { k: b.key, ...b.r }; else delete d.elemente[z]; geaendert = true;
      }
      if (geaendert) speichern();
    },
    hatKarte: () => !!lgT,
    beiFund(f) { hoerer.push(f); },
  };
}
const lokal = (() => { try { return localStorage; } catch (e) { return null; } })();
export const jagd = neueJagd(lokal);

// ---------------------------------------------------------------- Reaktionswege (echt), je Element bis zu zwei
export const WEGE = {
  fusion: { name: 'Sternfeuer', kammer: 'In der Kammer: Spiel „Stern füttern“ oder heiße Kammer. Die Ausgangskerne darfst du hinsetzen, zählen tut nur, was daraus entsteht.' },
  pfang: { name: 'Protoneneinfang', kammer: 'In der Kammer: Zielkern setzen und ein Proton mit etwas Schwung darauf schießen (oder heiße Kammer mit Wasserstoff).' },
  einfang: { name: 'Neutroneneinfang + β⁻', kammer: 'In der Kammer: Zielkern setzen, ein langsames Neutron darauf schießen und die Zeit laufen lassen, bis der neue Kern β⁻-zerfällt (s-Prozess wie in Riesensternen).' },
  spaltung: { name: 'Spaltprodukt', kammer: 'In der Kammer: Spiel „Kritische Masse“. Jedes Bruchstück und jede β⁻-Tochter zählt.' },
  zerfall: { name: 'Zerfallsreihe', kammer: 'In der Kammer: Mutterkern setzen und die Zeit schnell laufen lassen. Die Mutter zählt nicht, ihre Töchter schon.' },
  alpha: { name: 'Alpha-Beschuss', kammer: 'In der Kammer: Zielkern setzen und einen Heliumkern mit einigen 10 MeV darauf schießen, damit er über den Coulombwall kommt.' },
  schwer: { name: 'Schwerionen-Fusion', kammer: 'In der Kammer: Zielkern setzen und das Ion mit rund 5 MeV pro Nukleon abschießen. In echt ist das extrem selten (Wirkungsquerschnitt Pikobarn und weniger): In Wochen Strahlzeit entstehen nur wenige Atome.' },
};
const r = (weg, gl, text) => ({ weg, gl, text });
const SPEZ = {
  1: [r('zerfall', 'n → p + e⁻ + ν̄ₑ', 'Ein freies Neutron zerfällt mit rund 10 Minuten Halbwertszeit in ein Proton. Auch jedes Proton, das bei einer Reaktion herausfliegt, ist neuer Wasserstoff.'), r('fusion', 'p + p → ²H + e⁺ + νₑ', 'Erster Schritt der pp-Kette: Zwei Protonen werden zu Deuterium.')],
  2: [r('fusion', '²H + p → ³He + γ', 'Zweiter Schritt der pp-Kette. Danach ³He + ³He → ⁴He + 2p.'), r('zerfall', '²³⁸U → ²³⁴Th + ⁴He', 'Jeder Alphazerfall macht einen Heliumkern. So entsteht fast alles Helium in der Erde.')],
  3: [r('zerfall', '⁷Be + e⁻ → ⁷Li + νₑ', 'Beryllium-7 fängt ein Elektron aus seiner Hülle ein (Halbwertszeit 53 Tage, pp-II-Zweig der Sonne).')],
  4: [r('fusion', '³He + ⁴He → ⁷Be + γ', 'pp-II-Zweig: Helium-3 und Helium-4 verschmelzen. Braucht heißes Gas aus beiden Heliumsorten.')],
  5: [r('fusion', '⁷Be + p → ⁸B + γ', 'pp-III-Zweig. ⁸B zerfällt nach 0,77 s und liefert die energiereichsten Neutrinos der Sonne.')],
  6: [r('fusion', '⁸Be + ⁴He → ¹²C + γ', 'Drei-Alpha-Prozess: Zwei Heliumkerne bilden kurz ⁸Be, ein dritter muss in diesem Augenblick dazukommen. Erst ab rund 100 Millionen Kelvin.')],
  7: [r('fusion', '¹²C + p → ¹³N + γ', 'Erster Schritt des CNO-Zyklus. ¹³N ist radioaktiv (10 Minuten) und wird zu ¹³C.')],
  8: [r('fusion', '¹²C + ⁴He → ¹⁶O + γ', 'Heliumbrennen: Kohlenstoff fängt einen weiteren Heliumkern ein.')],
  9: [r('fusion', '¹⁴N + ⁴He → ¹⁸F + γ', 'Heliumbrennen in Riesensternen. ¹⁸F lebt 110 Minuten (in der Medizin der PET-Marker).')],
  11: [r('fusion', '¹²C + ¹²C → ²³Na + p', 'Kohlenstoffbrennen in schweren Sternen ab rund 600 Millionen Kelvin.')],
  26: [r('fusion', '⁴⁸Cr + ⁴He → ⁵²Fe + γ', 'Siliziumbrennen: die Alpha-Leiter direkt bis zum Eisen.'), r('zerfall', '⁵⁶Co → ⁵⁶Fe + e⁺ + νₑ', 'Fast alles Eisen kommt anders: Die Alpha-Leiter endet bei ⁵⁶Ni, das über ⁵⁶Co (77 Tage) zu ⁵⁶Fe zerfällt.')],
  27: [r('zerfall', '⁵⁶Ni + e⁻ → ⁵⁶Co + νₑ', 'Nickel-56 aus der Supernova fängt ein Elektron ein (β⁺ ist hier praktisch verboten) und wird in 6 Tagen zu Cobalt-56. Dessen Zerfall lässt Supernovae wochenlang leuchten.')],
  81: [r('zerfall', '²¹²Bi → ²⁰⁸Tl + ⁴He', 'Thorium-Reihe: Bismut-212 zerfällt zu gut einem Drittel per Alpha zu Thallium-208.')],
  82: [r('zerfall', '²¹⁰Po → ²⁰⁶Pb + ⁴He', 'Ende der Uran-Reihe: Jedes ²³⁸U wird über 14 Schritte zu stabilem Blei-206.')],
  83: [r('zerfall', '²¹⁴Pb → ²¹⁴Bi + e⁻ + ν̄ₑ', 'Uran-Reihe, kurz nach dem Radon.')],
  84: [r('zerfall', '²²²Rn → ²¹⁸Po + ⁴He', 'Radon in der Luft zerfällt zu Polonium. Marie und Pierre Curie fanden Polonium 1898 im Uranerz.')],
  85: [r('alpha', '²⁰⁹Bi + ⁴He → ²¹¹At + 2n', 'So wurde Astat 1940 in Berkeley entdeckt. In der Natur gibt es zu jedem Zeitpunkt weniger als ein Gramm davon.')],
  86: [r('zerfall', '²²⁶Ra → ²²²Rn + ⁴He', 'Radium zerfällt zu dem Edelgas Radon (Halbwertszeit 3,8 Tage).')],
  87: [r('zerfall', '²²⁷Ac → ²²³Fr + ⁴He', 'Nebenzweig der Actinium-Reihe (1,4 % der Zerfälle). Marguerite Perey fand so 1939 das Francium.')],
  88: [r('zerfall', '²³⁰Th → ²²⁶Ra + ⁴He', 'Uran-Reihe: Thorium-230 zerfällt zu Radium-226.')],
  89: [r('einfang', '²²⁶Ra + n → ²²⁷Ra → ²²⁷Ac + e⁻ + ν̄ₑ', 'Radium fängt ein Neutron ein und wird nach 42 Minuten zu Actinium. So stellt man Actinium heute her.'), r('zerfall', '²³¹Pa → ²²⁷Ac + ⁴He', 'Actinium-Reihe (aus ²³⁵U).')],
  90: [r('zerfall', '²³⁸U → ²³⁴Th + ⁴He', 'Der erste Schritt der Uran-Reihe. Setz Uran hin und lass die Zeit laufen.')],
  91: [r('zerfall', '²³⁴Th → ²³⁴Pa + e⁻ + ν̄ₑ', 'Zweiter Schritt der Uran-Reihe (24 Tage).')],
  92: [r('einfang', '²³⁵U + n → ²³⁶U + γ', 'Ein Uran-235 fängt ein Neutron ein, ohne sich zu spalten (in etwa jedem siebten Fall). Das neue ²³⁶U ist erzeugt, nicht hingesetzt.'), r('zerfall', '²³⁴Pa → ²³⁴U + e⁻ + ν̄ₑ', 'Dritter Schritt der Uran-Reihe.')],
  93: [r('einfang', '²³⁸U + n → ²³⁹U → ²³⁹Np + e⁻ + ν̄ₑ', 'Uran-238 fängt ein Neutron ein, ²³⁹U zerfällt nach 23 Minuten zu Neptunium (McMillan und Abelson, 1940).')],
  94: [r('zerfall', '²³⁹Np → ²³⁹Pu + e⁻ + ν̄ₑ', 'Neptunium-239 zerfällt in 2,4 Tagen zu Plutonium-239. So entsteht Plutonium in jedem Uranreaktor.')],
  95: [r('einfang', '²³⁹Pu + 2n → ²⁴¹Pu → ²⁴¹Am + e⁻ + ν̄ₑ', 'Plutonium fängt zwei Neutronen ein, ²⁴¹Pu zerfällt mit 14 Jahren zu Americium (im Rauchmelder).')],
  96: [r('alpha', '²³⁹Pu + ⁴He → ²⁴²Cm + n', 'Entdeckung 1944 durch Seaborg, James und Ghiorso mit Heliumkernen aus dem Zyklotron.')],
  97: [r('alpha', '²⁴¹Am + ⁴He → ²⁴³Bk + 2n', 'Berkeley 1949.')],
  98: [r('alpha', '²⁴²Cm + ⁴He → ²⁴⁵Cf + n', 'Berkeley 1950.')],
  99: [r('einfang', '²³⁸U + 15n → ²⁵³U → ²⁵³Es + 7e⁻ + 7ν̄ₑ', 'Gefunden 1952 im Staub der ersten Wasserstoffbombe: Uran hatte in Sekundenbruchteilen 15 Neutronen eingefangen, danach sieben β⁻-Zerfälle (r-Prozess im Kleinen).')],
  100: [r('einfang', '²³⁸U + 17n → ²⁵⁵U → ²⁵⁵Fm + 8e⁻ + 8ν̄ₑ', 'Ebenfalls im Bombenstaub 1952. Mit Neutroneneinfang ist bei Fermium Schluss: ²⁵⁸Fm spaltet sich sofort.')],
  101: [r('alpha', '²⁵³Es + ⁴He → ²⁵⁶Md + n', 'Berkeley 1955: 17 Atome Mendelevium, einzeln gezählt.')],
  102: [r('schwer', '²³⁸U + ²²Ne → ²⁵⁴No + 6n', 'Dubna 1966. Ab hier geht es nur noch mit Ionenstrahlen.')],
  103: [r('schwer', '²⁵²Cf + ¹¹B → ²⁵⁸Lr + 5n', 'Berkeley 1961, Bor-Ionen auf Californium.')],
  104: [r('schwer', '²⁴⁹Cf + ¹²C → ²⁵⁷Rf + 4n', 'Berkeley 1969 (Dubna fand es fast gleichzeitig mit ²⁴²Pu + ²²Ne).')],
  105: [r('schwer', '²⁴⁹Cf + ¹⁵N → ²⁶⁰Db + 4n', 'Berkeley 1970.')],
  106: [r('schwer', '²⁴⁹Cf + ¹⁸O → ²⁶³Sg + 4n', 'Berkeley 1974.')],
  107: [r('schwer', '²⁰⁹Bi + ⁵⁴Cr → ²⁶²Bh + n', '„Kalte Fusion“ an der GSI Darmstadt 1981: Bleinahe Ziele, nur ein Neutron dampft ab.')],
  108: [r('schwer', '²⁰⁸Pb + ⁵⁸Fe → ²⁶⁵Hs + n', 'GSI Darmstadt 1984. Benannt nach Hessen.')],
  109: [r('schwer', '²⁰⁹Bi + ⁵⁸Fe → ²⁶⁶Mt + n', 'GSI Darmstadt 1982: ein einziges Atom.')],
  110: [r('schwer', '²⁰⁸Pb + ⁶²Ni → ²⁶⁹Ds + n', 'GSI Darmstadt 1994.')],
  111: [r('schwer', '²⁰⁹Bi + ⁶⁴Ni → ²⁷²Rg + n', 'GSI Darmstadt 1994.')],
  112: [r('schwer', '²⁰⁸Pb + ⁷⁰Zn → ²⁷⁷Cn + n', 'GSI Darmstadt 1996.')],
  113: [r('schwer', '²⁰⁹Bi + ⁷⁰Zn → ²⁷⁸Nh + n', 'RIKEN (Japan): drei Atome in neun Jahren Strahlzeit.')],
  114: [r('schwer', '²⁴⁴Pu + ⁴⁸Ca → ²⁸⁹Fl + 3n', '„Heiße Fusion“ in Dubna 1998: Das doppelt magische ⁴⁸Ca bringt viele Neutronen mit.')],
  115: [r('schwer', '²⁴³Am + ⁴⁸Ca → ²⁸⁸Mc + 3n', 'Dubna 2003.')],
  116: [r('schwer', '²⁴⁸Cm + ⁴⁸Ca → ²⁹²Lv + 4n', 'Dubna 2000.')],
  117: [r('schwer', '²⁴⁹Bk + ⁴⁸Ca → ²⁹⁴Ts + 3n', 'Dubna 2010, mit Berkelium aus dem Oak-Ridge-Reaktor.')],
  118: [r('schwer', '²⁴⁹Cf + ⁴⁸Ca → ²⁹⁴Og + 3n', 'Dubna 2002/2005. Das schwerste bekannte Element.')],
};

/** Tabelle aus A.k.karte() einmal aufbereiten: je Z die Isotope mit Halbwertszeit, Zerfallsart, stabil */
export function isotopenIndex(daten) {
  const m = new Map();
  for (const [z, n, lg, art, stabil] of daten || []) { if (!m.has(z)) m.set(z, []); m.get(z).push({ n, lg: stabil ? 99 : lg, art, stabil }); }
  return m;
}
const betaMinus = d => d && typeof d.art === 'string' && d.art.startsWith('beta-');
function einfangWeg(z, idx) { // schwerster stabiler (sonst langlebigster) Kern von Z-1 + n, dessen Produkt per β⁻ zu Z wird
  const ziel = (idx.get(z - 1) || []).filter(d => d.lg > 2).sort((a, b) => (b.stabil - a.stabil) || (b.stabil ? b.n - a.n : b.lg - a.lg));
  for (const d of ziel) {
    const p = (idx.get(z - 1) || []).find(x => x.n === d.n + 1);
    if (betaMinus(p) && (idx.get(z) || []).some(x => x.n === d.n)) {
      const zeit = p.lg > -90 ? ' Der neue Kern ' + nn(z - 1, d.n + 1) + ' zerfällt per β⁻' + (p.lg < 2 ? ' nach Sekunden' : p.lg < 4 ? ' nach Minuten' : p.lg < 6 ? ' nach Stunden bis Tagen' : ' erst nach langer Zeit') + '.' : '';
      return r('einfang', `${nn(z - 1, d.n)} + n → ${nn(z - 1, d.n + 1)} → ${nn(z, d.n)} + e⁻ + ν̄ₑ`, `${NAMEN[z - 1]} fängt ein Neutron ein.${zeit} So entsteht rund die Hälfte aller Atomkerne schwerer als Eisen langsam in Riesensternen (s-Prozess).`);
    }
  }
  return null;
}
/** Bis zu zwei echte Wege zu Element z. idx aus isotopenIndex (fuer berechnete Wege). */
export function wegeZu(z, idx = new Map()) {
  const w = [...(SPEZ[z] || [])];
  if (!w.length && z % 2 === 0 && z >= 10 && z <= 28) w.push(r('fusion', `${nuk(z - 2, 2 * z - 4)} + ⁴He → ${nuk(z, 2 * z)} + γ`, `Alpha-Leiter: Ein Heliumkern lagert sich an. So bauen schwere Sterne beim Neon-, Sauerstoff- und Siliziumbrennen ihre Elemente auf.`));
  if (!w.length && z % 2 === 1 && z >= 9 && z <= 29) {
    const st = (idx.get(z - 1) || []).filter(d => d.stabil).sort((a, b) => a.n - b.n)[0], n0 = st ? st.n : z - 1;
    w.push(r('pfang', `${nn(z - 1, n0)} + p → ${nn(z, n0)} + γ`, `Elemente mit ungerader Protonenzahl entstehen oft, wenn der Nachbar ein Proton einfängt. In Sternen passiert das nebenbei beim Brennen.`));
  }
  if (z >= 34 && z <= 60 && w.length < 2) {
    const p = 92 - z;
    w.unshift(r('spaltung', `²³⁵U + n → ${SYMBOLE[z]} + ${SYMBOLE[p]} + Neutronen`, `Uran spaltet sich meist ungleich in zwei Bruchstücke. Weil die Ladung erhalten bleibt, ist der Partner von ${NAMEN[z]} (Z = ${z}) ${NAMEN[p]} (Z = ${p}). Bruchstücke sind neutronenreich und werden per β⁻ zu höheren Elementen.`));
  }
  if (w.length < 2 && z >= 29 && z <= 84) { const e = einfangWeg(z, idx); if (e) w.push(e); }
  if (!w.length && z >= 29 && z <= 66) w.push(r('spaltung', `²³⁵U + n → ${SYMBOLE[z]} + ${SYMBOLE[92 - z]} + Neutronen`, `Sehr seltenes Spaltprodukt: Die Ausbeute ist hier winzig, aber nicht null.`));
  return w.slice(0, 2);
}

// ---------------------------------------------------------------- Periodensystem: Lage von Z (Zeile, Spalte)
export function lage(z) {
  if (z === 1) return [1, 1]; if (z === 2) return [1, 18];
  const P = [[3, 10, 2], [11, 18, 3], [19, 36, 4], [37, 54, 5], [55, 86, 6], [87, 118, 7]];
  for (const [a, b, per] of P) if (z >= a && z <= b) {
    const i = z - a;
    if (per <= 3) return [per, i < 2 ? i + 1 : i + 11];
    if (per <= 5) return [per, i + 1];
    if (i < 2) return [per, i + 1];
    if (i < 17) return [per + 3, i + 1]; // Lanthanoide / Actinoide (La..Lu, Ac..Lr) in eigener Zeile, Spalten 3..17
    return [per, i - 14];
  }
  return [0, 0];
}

// ---------------------------------------------------------------- Ansicht
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const datum = t => { try { return new Date(t).toLocaleDateString('de-DE', { day: '2-digit', month: '2-digit', year: 'numeric' }); } catch (e) { return ''; } };
const PROZ = { fusion: 'Fusion', kernzerfall: 'Zerfall', abregung: 'Abregung', photodesintegration: 'Photodesintegration', teilchenzerfall: 'Teilchenzerfall', annihilation: 'Vernichtung' };
let idxCache = null;
export function bauJagd(el, c, hilfe = {}) {
  const A = c.A, daten = A.karteDaten || (A.karteDaten = A.k.karte()), idx = idxCache || (idxCache = isotopenIndex(daten));
  if (!jagd.hatKarte()) jagd.setzeKarte(daten);
  const st = jagd.stand(), neu = jagd.neuestes(), fehlt = []; for (let z = 1; z <= 118; z++) if (!jagd.hatElement(z)) fehlt.push(z);
  let zellen = '';
  for (let z = 1; z <= 118; z++) { const [zr, sp] = lage(z), hat = jagd.hatElement(z); zellen += `<button class="jg-z${hat ? ' hat' : ''}${neu && neu.z === z ? ' neu' : ''}" data-z="${z}" style="grid-row:${zr};grid-column:${sp}" aria-label="${esc(NAMEN[z])}, Z ${z}, ${hat ? 'gefunden' : 'fehlt noch'}"><i>${z}</i><b>${SYMBOLE[z]}</b></button>`; }
  zellen += '<span class="jg-platz" style="grid-row:6;grid-column:3">57–71</span><span class="jg-platz" style="grid-row:7;grid-column:3">89–103</span>';
  const band = Array.from({ length: 118 }, (_, i) => `<i class="${jagd.hatElement(i + 1) ? 'hat' : ''}"></i>`).join('');
  el.innerHTML = `<div class="jg">
    <section class="jg-kopf">
      <div class="jg-zahl" aria-label="${st.elemente} von 118 Elementen"><b>${st.elemente}</b><span>von 118<br>Elementen</span></div>
      <p class="jg-lead">Jeder Kern zählt, der in der Kammer <em>durch eine echte Reaktion oder einen Zerfall</em> entsteht. Hingesetzte Kerne zählen nicht, aber du darfst sie als Ausgangsmaterial nehmen. Ein Element zählt erst, wenn sein Kern mindestens 10⁻¹⁴ s lebt (Kriterium von IUPAC/IUPAP); kurzlebigere wie ⁵Li oder ⁸Be landen nur in der Nuklidsammlung. <span class="jg-mono">${st.nuklide} Nuklide gesammelt</span></p>
      <div class="jg-band" aria-hidden="true">${band}</div>
    </section>
    <div class="jg-haupt"><div class="jg-ps">${zellen}</div><aside class="jg-info" aria-live="polite"></aside></div>
    <div class="jg-fuss"><button class="klein akz" data-karte>Gesammelte Nuklide auf der Nuklidkarte</button><button class="klein jg-reset">Sammlung zurücksetzen</button>
      <span class="jg-quelle">Gezählt wird, was das Modell der Kammer als Reaktion oder Zerfall meldet. Reaktionswege: echte Herstellungs- und Entdeckungswege (für Z ≥ 101 nach den IUPAC/IUPAP-Berichten), berechnete Wege aus Halbwertszeiten und Zerfallsarten NUBASE2020.</span></div></div>`;
  const info = el.querySelector('.jg-info');
  const zeige = z => {
    el.querySelectorAll('.jg-z.an').forEach(b => b.classList.remove('an')); el.querySelector(`.jg-z[data-z="${z}"]`)?.classList.add('an');
    const e = jagd.element(z), iso = jagd.isotope(z);
    let h = `<div class="jg-karte${e ? ' hat' : ''}"><span class="jg-nr">${z}</span><b class="jg-sym">${SYMBOLE[z]}</b><span class="jg-name">${esc(NAMEN[z])}</span></div>`;
    if (e) {
      const [ez, en] = e.k.split('_').map(Number);
      h += `<p class="jg-stat">Gefunden am ${datum(e.t)}</p><dl class="jg-dl"><dt>Erstes Fundstück</dt><dd>${esc(ez === 1 && en === 0 ? '¹H' : nn(ez, en))}</dd><dt>Reaktion</dt><dd class="jg-gl">${esc(e.gl || PROZ[e.p] || e.p)}</dd>${e.s ? `<dt>Wo</dt><dd>${esc(e.s)}</dd>` : ''}</dl>`;
      h += `<p class="jg-klein">Deine Isotope (${iso.length}):</p><div class="jg-iso">${iso.map(n => `<span>${esc(z === 1 && n === 0 ? '¹H' : nn(z, n))}</span>`).join('')}</div>`;
    } else {
      h += '<p class="jg-stat fehlt">Fehlt noch. So könnte es gehen:</p>';
      if (iso.length) h += `<p class="jg-klein">Schon gesehen, aber zu kurzlebig (unter 10⁻¹⁴ s): ${iso.map(n => esc(nn(z, n))).join(', ')}</p>`;
      for (const w of wegeZu(z, idx)) h += `<div class="jg-weg"><span class="jg-wegname">${WEGE[w.weg].name}</span><code>${esc(w.gl)}</code><p>${esc(w.text)}</p><p class="jg-kammer">${esc(WEGE[w.weg].kammer)}</p></div>`;
    }
    info.innerHTML = h;
  };
  el.querySelector('.jg-ps').addEventListener('click', ev => { const b = ev.target.closest('.jg-z'); if (b) zeige(+b.dataset.z); });
  el.querySelector('[data-karte]').onclick = () => hilfe.karte && hilfe.karte();
  el.querySelector('.jg-reset').onclick = () => { if (confirm('Die ganze Sammlung löschen? Das lässt sich nicht rückgängig machen.')) { jagd.zuruecksetzen(); bauJagd(el, c, hilfe); } };
  zeige(neu ? neu.z : (fehlt[0] || 1));
}

// ---------------------------------------------------------------- Feier beim ersten Fund eines Elements (dezent)
const warte = []; let offen = null;
function feiere(f, oeffne) {
  if (offen) { if (warte.length < 6) warte.push([f, oeffne]); return; }
  const st = jagd.stand(), el = document.createElement('button');
  el.className = 'jg-fund'; el.type = 'button'; el.setAttribute('aria-live', 'polite');
  el.innerHTML = `<span class="jg-fsym"><svg viewBox="0 0 64 64" aria-hidden="true"><rect x="3" y="3" width="58" height="58" rx="16"/></svg><i>${f.z}</i><b>${SYMBOLE[f.z]}</b></span><span class="jg-ftext"><small>Neues Element · ${st.elemente} von 118</small><strong>${esc(NAMEN[f.z])}</strong><code>${esc(f.gl)}</code></span>`;
  document.body.append(el); offen = el;
  const zu = () => { if (!offen) return; el.classList.add('weg'); offen = null; setTimeout(() => { el.remove(); const n = warte.shift(); if (n) feiere(...n); }, 380); };
  el.onclick = () => { zu(); oeffne && oeffne(); };
  setTimeout(zu, 5200);
}
/** Aus app.js aufrufen: Ereignisse einspeisen, beim ersten Fund eines Elements kurz feiern */
export function jagdEreignisse(evs, info = {}) {
  if (!jagd.hatKarte() && info.karte) try { jagd.setzeKarte(info.karte()); } catch (e) { /* ohne Tabelle zaehlt jedes Nuklid */ }
  const neu = jagd.ereignisse(evs, info);
  if (typeof document !== 'undefined') for (const f of neu) if (f.elementNeu) feiere(f, info.oeffne);
  return neu;
}

// ---------------------------------------------------------------- Pruefung (nur zum Testen): simulierte Ereignisse einspeisen
export function pruefeJagd(daten) {
  const idx = daten ? isotopenIndex(daten) : new Map();
  const fehler = [], soll = (b, t) => { if (!b) fehler.push(t); };
  const mem = { m: new Map(), getItem(k) { return this.m.has(k) ? this.m.get(k) : null; }, setItem(k, v) { this.m.set(k, String(v)); }, removeItem(k) { this.m.delete(k); } };
  const j = neueJagd(mem, 'pruef');
  const ev = (prozess, ein, aus, gl) => ({ prozess, eingaenge: ein.map((name, id) => ({ id, name })), ausgaenge: aus.map((name, id) => ({ id: id + 10, name })), gleichung: gl || ein.join(' + ') + ' → ' + aus.join(' + ') });
  // Namen lesen
  const zk = (n, w) => soll(JSON.stringify(zuKern(n)) === JSON.stringify(w), `zuKern(${n}) = ${JSON.stringify(zuKern(n))}, soll ${JSON.stringify(w)}`);
  zk('²⁴Mg*', [12, 12]); zk('¹H (Atom, n=3)', [1, 0]); zk('p', [1, 0]); zk('n', null); zk('2n', null); zk('e⁻', null); zk('γ', null); zk('²³⁵U', [92, 143]); zk('²⁹⁴Og', [118, 176]); zk('⁴He', [2, 2]);
  // Hinsetzen erzeugt kein Ereignis; Ereignis ohne Eingang zaehlt nicht
  soll(j.ereignisse([{ prozess: 'x', eingaenge: [], ausgaenge: [{ id: 1, name: '²³⁸U' }] }]).length === 0, 'Ereignis ohne Eingang darf nicht zählen');
  const a = j.ereignisse([
    ev('fusion', ['p', 'p'], ['²H', 'e⁺', 'νₑ']),
    ev('elastisch', ['p', '¹²C'], ['p', '¹²C']),
    ev('kernzerfall', ['²³⁵U'], ['²³¹Th', '⁴He']),
    ev('abregung', ['¹⁶O*'], ['¹⁶O', 'γ']),
    ev('rekombination', ['p', 'e⁻'], ['¹H']),
    ev('fusion', ['¹²C', '⁴He'], ['¹⁶O*']),
    ev('kernzerfall', ['²³⁵U'], ['²³¹Th', '⁴He']),
    ev('photoeffekt', ['²³Na', 'γ'], ['²³Na', 'e⁻']),
  ], { zeit: 1766500000000, szene: 'Prüfung' });
  soll(a.length === 4, `4 neue Nuklide erwartet, ${a.length} gefunden`);
  soll(a.filter(f => f.elementNeu).map(f => f.z).sort((x, y) => x - y).join() === '1,2,8,90', 'neue Elemente sollen H, He, O, Th sein: ' + a.filter(f => f.elementNeu).map(f => f.z).join());
  soll(j.stand().elemente === 4 && j.stand().nuklide === 4, 'Stand ' + JSON.stringify(j.stand()));
  soll(!j.hatElement(11) && !j.hatElement(6), 'Na/C waren nur Eingang und dürfen nicht zählen');
  soll(j.element(90)?.gl === '²³⁵U → ²³¹Th + ⁴He' && j.element(90)?.s === 'Prüfung', 'Fundstück Th mit Reaktion und Ort');
  // ein zweites Isotop desselben Elements: Nuklid neu, Element nicht
  const b = j.ereignisse([ev('fusion', ['²H', 'p'], ['³He', 'γ'])]);
  soll(b.length === 1 && !b[0].elementNeu && j.stand().elemente === 4 && j.stand().nuklide === 5, 'zweites He-Isotop');
  // IUPAC-Kriterium: Kern unter 1e-14 s zaehlt als Nuklid, nicht als Element; spaeter ein langlebiges Isotop -> Element
  const jk = neueJagd(null, 'x'); jk.setzeKarte([[3, 2, -21.4, 'p', false], [3, 4, 99, 'stabil', true], [4, 4, -16.1, 'alpha', false]]);
  const k1 = jk.ereignisse([ev('fusion', ['p', '⁴He'], ['⁵Li*']), ev('fusion', ['⁴He', '⁴He'], ['⁸Be'])]);
  soll(k1.length === 2 && !k1.some(f => f.elementNeu) && jk.stand().elemente === 0 && jk.stand().nuklide === 2, 'kurzlebige ⁵Li/⁸Be dürfen kein Element geben');
  const k2 = jk.ereignisse([ev('kernzerfall', ['⁷Be'], ['⁷Li', 'νₑ'])]);
  soll(k2.length === 1 && k2[0].elementNeu && jk.element(3)?.k === '3_4', 'stabiles ⁷Li gibt das Element Lithium');
  const mk = { m: new Map(), getItem(k) { return this.m.get(k) ?? null; }, setItem(k, v) { this.m.set(k, v); }, removeItem(k) { this.m.delete(k); } };
  mk.setItem('alt5', JSON.stringify({ v: VERSION, nuklide: { '3_2': { t: 1 } }, elemente: { 3: { k: '3_2', t: 1 } } }));
  const ja = neueJagd(mk, 'alt5'); ja.setzeKarte([[3, 2, -21.4, 'p', false]]); soll(ja.stand().elemente === 0 && ja.stand().nuklide === 1, 'alter Fund aus ⁵Li wird nachträglich gestrichen');
  // Speicherung: neu laden aus demselben Speicher
  const roh = JSON.parse(mem.getItem('pruef')); soll(roh.v === VERSION && Object.keys(roh.nuklide).length === 5, 'Speicher mit Version und 5 Nukliden');
  const j2 = neueJagd(mem, 'pruef'); soll(j2.stand().nuklide === 5 && j2.hatElement(90), 'nach Neuladen gleicher Stand');
  // falsche Version und kaputter Inhalt werden verworfen
  mem.setItem('alt', JSON.stringify({ v: 0, nuklide: { '6_6': {} }, elemente: { 6: {} } })); soll(neueJagd(mem, 'alt').stand().elemente === 0, 'alte Version verwerfen');
  mem.setItem('kaputt', '{nicht json'); soll(neueJagd(mem, 'kaputt').stand().elemente === 0, 'kaputten Speicher verwerfen');
  // Zuruecksetzen
  j2.zuruecksetzen(); soll(j2.stand().elemente === 0 && mem.getItem('pruef') === null, 'Zurücksetzen leert Speicher');
  // Reaktionswege: Ladung und Nukleonenzahl muessen auf beiden Seiten stimmen
  const ZA = t => { t = t.trim(); let k = 1; const m = /^(\d+)\s*(\S.*)$/.exec(t); if (m && !HOCHZ.includes(t[0])) { k = +m[1]; t = m[2]; }
    const fest = { n: [0, 1], p: [1, 1], 'e⁻': [-1, 0], 'e⁺': [1, 0], 'νₑ': [0, 0], 'ν̄ₑ': [0, 0], 'γ': [0, 0] }; if (fest[t]) return fest[t].map(x => x * k);
    const q = zuKern(t); return q ? [q[0] * k, (q[0] + q[1]) * k] : null; };
  for (let z = 1; z <= 118; z++) {
    const w = wegeZu(z, idx); if (!w.length && (daten || !(z >= 29 && z <= 84))) fehler.push('kein Weg für Z ' + z);
    for (const x of w) {
      const seiten = x.gl.split('→').map(s => s.trim()).filter(s => s !== '…'); if (x.gl.includes('Neutronen')) continue; // Spaltung: Bruchstuecke ohne Massenzahl
      const sum = s => s.split(' + ').map(ZA).reduce((acc, v) => v && acc ? [acc[0] + v[0], acc[1] + v[1]] : null, [0, 0]);
      const S = seiten.map(sum); if (S.some(v => !v)) { fehler.push(`Z ${z}: Gleichung nicht lesbar: ${x.gl}`); continue; }
      for (let i = 1; i < S.length; i++) if (S[i][0] !== S[0][0] || S[i][1] !== S[0][1]) fehler.push(`Z ${z}: Erhaltung verletzt in ${x.gl}: ${S.map(v => v.join('/')).join(' → ')}`);
      if (!seiten[seiten.length - 1].split(' + ').some(t => { const q = zuKern(t.trim()); return q && q[0] === z; })) fehler.push(`Z ${z}: Produkt fehlt in ${x.gl}`);
    }
  }
  // Periodensystem: jede Zelle einmal
  const plaetze = new Set(); for (let z = 1; z <= 118; z++) { const p = lage(z).join(); if (plaetze.has(p) || p === '0,0') fehler.push('Platz doppelt ' + z); plaetze.add(p); }
  return { ok: fehler.length === 0, fehler, geprueft: { elemente: 118, mitKarte: !!daten } };
}
if (typeof window !== 'undefined') window.atomwerkJagd = { jagd, pruefe: pruefeJagd, wegeZu, isotopenIndex, zuKern };
