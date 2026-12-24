// Atomwerk: Bruecke zum WASM-Kern (ES-Modul). Alle Aufrufe als saubere JS-Funktionen.
// Einheiten: Energie MeV, Laengen fm, Bewegungszeit fm/c, Zerfallszeit s.
// Koerperarten (`art`): [z, n] fuer einen Kern (z. B. [6, 8] = 14C, [1,0] = Proton) oder ein
// Katalogschluessel als Text (z. B. "e-", "pi+", "gamma", "mu-", "nu_e~", "Lambda").
const KODIERER = new TextEncoder();
const DEKODIERER = new TextDecoder();

export async function ladeKern(url = new URL('../atomwerk.wasm', import.meta.url)) {
  const antwort = await fetch(url);
  const quelle = antwort.headers.get('content-type')?.includes('wasm')
    ? await WebAssembly.instantiateStreaming(antwort, {})
    : await WebAssembly.instantiate(await antwort.arrayBuffer(), {});
  return new Atomwerk(quelle.instance.exports);
}

export class Atomwerk {
  constructor(w) {
    this.w = w;
    this._ids = new Map();
    this.INTS = w.aw_ints_je_koerper();
    this.FLOATS = w.aw_floats_je_koerper();
  }
  // ---- Hilfen ----
  _text(len) {
    if (len === 0) return '';
    return DEKODIERER.decode(new Uint8Array(this.w.memory.buffer, this.w.aw_ausgabe_ptr(), len));
  }
  _json(len) { return JSON.parse(this._text(len)); }
  /** Meldung des letzten Absturzes im Kern (leer, wenn keiner). Liest nur Speicher, ruft den Kern nicht auf. */
  panik() { const n = this.w.aw_panik_len ? this.w.aw_panik_len() : 0; return n ? DEKODIERER.decode(new Uint8Array(this.w.memory.buffer, this.w.aw_panik_ptr(), n)) : ''; }
  _eingabe(s) {
    const b = KODIERER.encode(s);
    const p = this.w.aw_eingabe(b.length);
    new Uint8Array(this.w.memory.buffer, p, b.length).set(b);
    return b.length;
  }
  /** Optik-Tisch: Aufbau rechnen. elemente = Liste von Datensaetzen [typ, id, x, y, w, a, b, c, d, e] (mm, rad). */
  optik(breite, hoehe, elemente) {
    if (!this.w.aw_optik) return { fehler: 'Optik-Kern fehlt' };
    const f = new Float64Array(3 + elemente.length * 10); f[0] = breite; f[1] = hoehe; f[2] = elemente.length;
    elemente.forEach((e, i) => { for (let k = 0; k < 10; k++) f[3 + i * 10 + k] = e[k] ?? 0; });
    const p = this.w.aw_eingabe(f.byteLength);
    new Uint8Array(this.w.memory.buffer, p, f.byteLength).set(new Uint8Array(f.buffer));
    return this._json(this.w.aw_optik(f.byteLength));
  }
  /** Brechzahl eines Glases (0 BK7, 1 F2, 2 SF11, 3 Wasser, 4 Diamant, 5 Quarzglas) bei nm */
  glasN(glas, nm) { return this.w.aw_optik_n ? this.w.aw_optik_n(glas, nm) : NaN; }
  /** Katalogschluessel -> Teilchen-Id */
  teilchenId(key) {
    if (!this._ids.has(key)) this._ids.set(key, this.w.aw_teilchen_id(this._eingabe(key)));
    return this._ids.get(key);
  }
  _art(a) {
    if (Array.isArray(a)) return [0, a[0], a[1]];
    const id = this.teilchenId(a);
    if (id < 0) throw new Error('Unbekanntes Teilchen: ' + a);
    return [1, id, 0];
  }
  _seed(s) { const b = BigInt(s) & 0xFFFFFFFFFFFFFFFFn; return [Number(b >> 32n), Number(b & 0xFFFFFFFFn)]; }

  // ---- Lebenszyklus und Zeit ----
  /** Neuer Kern-Zustand mit Startwert (gleicher Startwert -> gleicher Verlauf) */
  neu(startwert = 1) { this.w.aw_neu(...this._seed(startwert)); }
  startwert(s) { this.w.aw_startwert(...this._seed(s)); }
  /** n Schritte rechnen. Ereignisse sammeln sich bis zum Abruf mit ereignisse(). */
  schritt(n = 1) { this.w.aw_schritt(n); }
  leeren() { this.w.aw_leeren(); }
  /** dtFm = Bewegungsschritt in fm/c (1 fm/c = 3,34e-24 s); zerfallSProSchritt = Zerfallsuhr, Sekunden pro Schritt (0 .. 1e18) */
  zeitfaktoren(dtFm, zerfallSProSchritt) { this.w.aw_zeitfaktoren(dtFm, zerfallSProSchritt); }

  // ---- Zustand fuer die Zeichnung (geteilter Speicher, kein Kopieren) ----
  /**
   * Gibt {anzahl, ints, floats} zurueck. Views zeigen direkt in den WASM-Speicher und
   * gelten bis zum naechsten Aufruf von schritt()/exportiere(); danach neu holen.
   * ints   je Koerper (8): id, art(1=Kern,0=Teilchen), z, n, teilchenId(-1 bei Kern), ladung(in Dritteln e), elektronen, flags(bit0 virtuell, bit1 angeregt)
   * floats je Koerper (8): x, y, vx, vy (in c), radius(fm), anregung(MeV), masse(MeV), energie(MeV)
   */
  exportiere() {
    const n = this.w.aw_exportiere();
    const mem = this.w.memory.buffer;
    return {
      anzahl: n,
      ints: new Int32Array(mem, this.w.aw_ints_ptr(), n * this.INTS),
      floats: new Float32Array(mem, this.w.aw_floats_ptr(), n * this.FLOATS),
    };
  }

  // ---- Befehle ----
  /** Koerper hinzufuegen; Rueckgabe = Kennung. opt: {px, py, anregung, elektronen} */
  hinzu(art, x, y, opt = {}) {
    const [t, a, b] = this._art(art);
    return this.w.aw_hinzu(t, a, b, x, y, opt.px ?? 0, opt.py ?? 0, opt.anregung ?? 0, opt.elektronen ?? 0);
  }
  /** Mit kinetischer Energie ekin (MeV) in Richtung winkel (rad) schiessen */
  schiesse(art, x, y, winkel, ekin, elektronen = 0) {
    const [t, a, b] = this._art(art);
    return this.w.aw_schiesse(t, a, b, x, y, winkel, ekin, elektronen);
  }
  entferne(id) { return this.w.aw_entferne(id) === 1; }
  /** Greifen und bewegen */
  bewege(id, x, y) { return this.w.aw_bewege(id, x, y) === 1; }
  /** Temperatur in keV (0 = aus). Kelvin = keV * 1.1604518e7. Setzt Maxwell-Boltzmann-Impulse, Wand reflektiert. */
  temperatur(kev) { this.w.aw_temperatur(kev); }
  /** Homogenes Magnetfeld senkrecht zur Ebene, in MeV/(e*fm) (1 T = 3e-13 MeV/(e*fm)) */
  magnetfeld(b) { this.w.aw_magnetfeld(b); }
  kammer(breite, hoehe) { this.w.aw_kammer(breite, hoehe); }
  zustand() { return this._json(this.w.aw_zustand()); }
  /** Darstellungstrick: Faktor auf Reaktionswahrscheinlichkeiten (1 = echt) */
  verstaerkung(v) { this.w.aw_verstaerkung(v); }
  /** Virtuelles W-Boson im Betazerfall als eigenen Koerper zeigen */
  /** Geschlossene Kammer: massive Teilchen prallen an der Wand ab; Photonen und Neutrinos fliegen hinaus. */
  wand(an) { this.w.aw_wand(an ? 1 : 0); }
  /** Neutronenreflektor: nur freie Neutronen prallen an der Wand ab. */
  /** Roehrenspannung in Volt (Anode rechts); 0 = Elektroden aus */
  feld(volt) { if (this.w.aw_feld) this.w.aw_feld(volt); }
  /** Soll-Zahl freier Elektronen in der Roehre (fehlende kommen an der Kathode dazu) */
  roehreElektronen(n) { if (this.w.aw_roehre_elektronen) this.w.aw_roehre_elektronen(n); }
  reflektor(an) { this.w.aw_reflektor(an ? 1 : 0); }
  wSichtbar(an) { this.w.aw_w_sichtbar(an ? 1 : 0); }
  kraefte(an) { this.w.aw_kraefte(an ? 1 : 0); }
  /** Prozess an-/abschalten (Namen aus prozesse()) */
  schaltProzess(name, an) { return this.w.aw_prozess(this._eingabe(name), an ? 1 : 0) === 1; }

  // ---- Abfragen ----
  /** Ereignisse seit dem letzten Abruf (Liste von Objekten mit gleichung, q, austausch, herkunft ...) */
  ereignisse() { return this._json(this.w.aw_ereignisse()); }
  /** Photonen, die seit dem letzten Abruf die Kammer verlassen haben (fuer das Spektrometer). */
  detektor() { return this.w.aw_detektor ? this._json(this.w.aw_detektor()) : []; }
  /** Bilanz der Erhaltungsgroessen der ganzen Kammer (inkl. entwichener Teilchen) */
  bilanz() { return this._json(this.w.aw_bilanz()); }
  katalog() { return this._json(this.w.aw_katalog()); }
  nuklid(z, n) { return this._json(this.w.aw_nuklid(z, n)); }
  /** Nuklidkarte in einem Rutsch: Liste [z, n, log10(T1/2 in s) (99 = stabil, -99 = unbekannt), Hauptzerfall, stabil] */
  karte() { return this._json(this.w.aw_karte()); }
  /** Vorschau: moegliche Kanaele fuer zwei Koerperarten bei Energie ecm (MeV, Schwerpunktsystem ab Unendlich) */
  vorschau(a, b, ecm) {
    const [ta, a1, a2] = this._art(a), [tb, b1, b2] = this._art(b);
    return this._json(this.w.aw_vorschau(ta, a1, a2, tb, b1, b2, ecm));
  }
  /** Atomhuelle: Konfiguration, Ionisierungsenergien, Spektrallinien */
  huelle(z, n, elektronen = z) { return this._json(this.w.aw_huelle(z, n, elektronen)); }
  /** Punktwolke fuer |psi_nlm|^2 (n<=5): {punkte: [x,y,z,...] in pm} */
  orbital(z, n, l, m, anzahl = 5000, startwert = 1) { return this._json(this.w.aw_orbital(z, n, l, m, anzahl, ...this._seed(startwert))); }
  /** Kettenreaktion: Vermehrungsfaktor k (Spaltneutronen naechster Generation / dieser Generation), laufend gemessen */
  kettenreaktion() { return this._json(this.w.aw_kettenreaktion()); }
  prozesse() { return this._json(this.w.aw_prozesse()); }
  szenen() { return this._json(this.w.aw_szenen()); }
  /** Szene laden (alte Koerper werden ersetzt). Antwort: {ok, typ:'welt'|'quark', kammer, dt, ...} */
  ladeSzene(id) { return this._json(this.w.aw_szene_laden(this._eingabe(id))); }
  /** Gefuehrte Schrittfolge (pp_kette, cno, triple_alpha): Schritte mit Teilchen, Reaktion, Q und Erklaerung */
  fuehrung(id) { return this._json(this.w.aw_fuehrung(this._eingabe(id))); }
  /** Bindungsenergie je Nukleon gegen Massenzahl (stabilster Kern je A) */
  bindungskurve() { return this._json(this.w.aw_bindungskurve()); }

  // ---- Quark-Innenleben (eigener Zustand) ----
  quarkNeu(hadronKey = 'p') { return this._json(this.w.aw_quark_neu(this.teilchenId(hadronKey))); }
  quarkGluon() { return this._json(this.w.aw_quark_gluon()); }
  /** Quark `index` um dx fm weiter herausziehen; reisst die Saite, entsteht ein Meson */
  quarkZiehe(index, dx = 0.05) { return this._json(this.w.aw_quark_ziehe(index, dx)); }
  quark() { return this._json(this.w.aw_quark()); }

  // ---- Wellenmodus des Optik-Tisches (FDTD, Maxwell-Gleichungen im Kern) ----
  /** Gibt es den Wellenkern? */
  wellenDa() { return !!this.w.aw_wellen_neu; }
  /** Neues Gitter: Tisch in mm, Zellgroesse in mm, Vergroesserung mmProNm (0,075 = 75 000-fach). Rueckgabe {nx, ny, rand} */
  wellenNeu(breite, hoehe, zelleMm, mmProNm = 0.075) { this.w.aw_wellen_neu(breite, hoehe, zelleMm, mmProNm); return { nx: this.w.aw_wellen_nx(), ny: this.w.aw_wellen_ny(), rand: this.w.aw_wellen_rand() }; }
  /** Bauteile (Datensaetze wie bei optik()) auf das Gitter malen; Felder laufen weiter. Rueckgabe: verworfene Elemente */
  wellenAufbau(breite, hoehe, elemente) {
    const f = new Float64Array(3 + elemente.length * 10); f[0] = breite; f[1] = hoehe; f[2] = elemente.length;
    elemente.forEach((e, i) => { for (let k = 0; k < 10; k++) f[3 + i * 10 + k] = e[k] ?? 0; });
    const p = this.w.aw_eingabe(f.byteLength);
    new Uint8Array(this.w.memory.buffer, p, f.byteLength).set(new Uint8Array(f.buffer));
    return this.w.aw_wellen_aufbau(f.byteLength);
  }
  wellenSchritt(n = 1) { this.w.aw_wellen_schritt(n); }
  /** Views direkt in den WASM-Speicher (nach jedem Aufruf neu holen, der Speicher kann wachsen):
   *  ez = Feld, iq = zeitlich gemitteltes Ez^2, art = Material (0 leer, 1 Glas, 2 Metall, 3 Schlucker, 4 Schirm, 5 Teiler), eps = n^2 */
  wellenFelder() {
    const w = this.w, nx = w.aw_wellen_nx(), ny = w.aw_wellen_ny(), n = nx * ny, m = w.memory.buffer;
    return { nx, ny, rand: w.aw_wellen_rand(), ez: new Float32Array(m, w.aw_wellen_ez_ptr(), n), iq: new Float32Array(m, w.aw_wellen_int_ptr(), n),
      art: new Uint8Array(m, w.aw_wellen_art_ptr(), n), eps: new Float32Array(m, w.aw_wellen_eps_ptr(), n) };
  }
  /** Schirmprofile: Liste {id, werte: Float32Array(BINS)} mit gemitteltem Ez^2 laengs des Schirms */
  wellenSchirme() {
    const k = this.w.aw_wellen_schirme(), b = this.w.aw_wellen_bins(), f = new Float32Array(this.w.memory.buffer, this.w.aw_wellen_schirm_ptr(), k * (b + 1)), aus = [];
    for (let i = 0; i < k; i++) aus.push({ id: f[i * (b + 1)], werte: f.slice(i * (b + 1) + 1, (i + 1) * (b + 1)) });
    return aus;
  }
  /** Farbkanaele (je Farbe ein eigenes Gitter, hoechstens 3): Liste {nm, ez, iq} als Views in den WASM-Speicher (nach jedem Aufruf neu holen).
   *  Ohne die neuen Exporte (alter Kern): ein Kanal aus wellenFelder(). */
  wellenKanaele() {
    const w = this.w;
    if (!w.aw_wellen_kanaele) { const F = this.wellenFelder(); return [{ nm: w.aw_wellen_nm(), ez: F.ez, iq: F.iq }]; }
    const k = w.aw_wellen_kanaele(), n = w.aw_wellen_nx() * w.aw_wellen_ny(), aus = [];
    for (let i = 0; i < k; i++) { const m = w.memory.buffer; aus.push({ nm: w.aw_wellen_nm_k(i), ez: new Float32Array(m, w.aw_wellen_ez_ptr_k(i), n), iq: new Float32Array(m, w.aw_wellen_int_ptr_k(i), n) }); }
    return aus;
  }
  /** Schirmprofile des Farbkanals k: Liste {id, werte} wie wellenSchirme() */
  wellenSchirmeK(k) {
    const w = this.w; if (!w.aw_wellen_schirme_k) return k ? [] : this.wellenSchirme();
    const z = w.aw_wellen_schirme_k(k), b = w.aw_wellen_bins(), f = new Float32Array(w.memory.buffer, w.aw_wellen_schirm_ptr_k(k), z * (b + 1)), aus = [];
    for (let i = 0; i < z; i++) aus.push({ id: f[i * (b + 1)], werte: f.slice(i * (b + 1) + 1, (i + 1) * (b + 1)) });
    return aus;
  }
  /** Kurzer Lichtpuls aus allen Quellen; wellenDauer() schaltet zurueck auf Dauerlicht */
  wellenPuls() { this.w.aw_wellen_puls(); }
  wellenDauer() { this.w.aw_wellen_dauer(); }
  wellenLeeren() { this.w.aw_wellen_leeren(); }
  /** {zeit (Schritte), energie, nm, lambda (Zellen), faktor (Vergroesserung)} */
  wellenInfo() { const w = this.w; return { zeit: w.aw_wellen_zeit(), energie: w.aw_wellen_energie(), nm: w.aw_wellen_nm(), lambda: w.aw_wellen_lambda(), faktor: w.aw_wellen_faktor() }; }
  /** Hertzscher Dipol (TE-Polarisation, Kanal 0): null ohne Dipol, sonst Views {hz, ex, ey, ib (<Hz^2>), psi (E-Feldlinien), p (Dipolmoment jetzt), i, j (Ort in Zellen)} */
  wellenTE() {
    const w = this.w; if (!w.aw_wellen_te || !w.aw_wellen_te()) return null;
    const n = w.aw_wellen_nx() * w.aw_wellen_ny(), m = w.memory.buffer, f = p => new Float32Array(m, p, n);
    return { hz: f(w.aw_wellen_hz_ptr()), ex: f(w.aw_wellen_ex_ptr()), ey: f(w.aw_wellen_ey_ptr()), ib: f(w.aw_wellen_ib_ptr()), psi: f(w.aw_wellen_psi_ptr()), p: w.aw_wellen_dipol_p(), i: w.aw_wellen_dipol_i(), j: w.aw_wellen_dipol_j() };
  }
  /** Abstrahlcharakteristik des Dipols: n Werte <B^2> auf dem Kreis mit Radius r (Zellen), Winkel ab der Dipolachse */
  wellenKennlinie(n, r) { const w = this.w; if (!w.aw_wellen_kennlinie) return []; const k = w.aw_wellen_kennlinie(n, r); return Array.from(new Float32Array(w.memory.buffer, w.aw_wellen_kennlinie_ptr(), k)); }
  /** n Photonen am Schirm id nachweisen (Born-Regel, Modell): Float32Array [Ort 0..1, Kanal, ...] (Kopie) */
  wellenPhotonen(id, n) { const w = this.w; if (!w.aw_wellen_photonen) return new Float32Array(0); const k = w.aw_wellen_photonen(id, n); return new Float32Array(w.memory.buffer, w.aw_wellen_photonen_ptr(), 2 * k).slice(); }
  /** Welcher-Weg-Modell aktiv? */
  wellenWeg() { return !!this.w.aw_wellen_weg?.(); }
}

// === Wellenwanne ===
// Wellenwanne (2D-Wasserwellen) und Seilwelle (kern/src/wasserwellen.rs). Laengen in m, Zeiten in s.
Object.assign(Atomwerk.prototype, {
  wanneDa() { return !!this.w.aw_wanne_neu; },
  /** neue Wanne; Rueckgabe {nx, ny, rand, dx} */
  wanneNeu(breite, hoehe, dx = 0.0012, rand = 30) { const w = this.w; w.aw_wanne_neu(breite, hoehe, dx, rand); return { nx: w.aw_wanne_nx(), ny: w.aw_wanne_ny(), rand: w.aw_wanne_rand(), dx: w.aw_wanne_dx() }; },
  wanneParameter(f, tiefe) { this.w.aw_wanne_parameter(f, tiefe); },
  /** {schluckend, zaeh, bugwelle} */
  wanneSchalter(s) { this.w.aw_wanne_schalter((s.schluckend ? 1 : 0) | (s.zaeh ? 2 : 0) | (s.bugwelle ? 4 : 0)); },
  wanneInfo() { const w = this.w; return { c: w.aw_wanne_c(), lambda: w.aw_wanne_lambda(), dt: w.aw_wanne_dt(), courant: w.aw_wanne_courant(), zeit: w.aw_wanne_zeit(), gamma: w.aw_wanne_gamma() }; },
  wanneEnergie() { return this.w.aw_wanne_energie(); },
  /** echte Wasserwelle (ohne Gitter): {c, cgr, lambda} zu f (Hz), h (m) */
  wasser(f, h) { const w = this.w; return { c: w.aw_wasser_c(f, h), cgr: w.aw_wasser_cgr(f, h), lambda: w.aw_wasser_lambda(f, h) }; },
  wanneLeeren() { this.w.aw_wanne_leeren(); },
  wanneQuellenLeeren() { this.w.aw_wanne_quellen_leeren(); },
  wanneWaendeLeeren() { this.w.aw_wanne_waende_leeren(); },
  wanneQuelle(x, y, vx = 0, vy = 0, phase = 0) { return this.w.aw_wanne_quelle(x, y, vx, vy, phase); },
  wanneBalken(x, y, l) { return this.w.aw_wanne_balken(x, y, l); },
  /** Liste {x, y, an} der Quellen (aktuelle Lage) */
  wanneQuellen() { const w = this.w, n = w.aw_wanne_quellen(), a = []; for (let i = 0; i < n; i++) a.push({ x: w.aw_wanne_quelle_wert(i, 0), y: w.aw_wanne_quelle_wert(i, 1), an: w.aw_wanne_quelle_wert(i, 2) > 0 }); return a; },
  wanneTropfen(x, y, hoehe = 1e-3, sigma = 0.004) { this.w.aw_wanne_tropfen(x, y, hoehe, sigma); },
  wanneWand(x0, y0, x1, y1, an = true) { this.w.aw_wanne_wand(x0, y0, x1, y1, an ? 1 : 0); },
  wanneLaufe(sek, max = 60) { return this.w.aw_wanne_laufe(sek, max); },
  /** Views in den WASM-Speicher (nach jedem Schritt neu holen): u (Float64), amax (Float32), wand (Uint8) */
  wanneFelder() { const w = this.w, n = w.aw_wanne_nx() * w.aw_wanne_ny(), m = w.memory.buffer; return { nx: w.aw_wanne_nx(), ny: w.aw_wanne_ny(), rand: w.aw_wanne_rand(), u: new Float64Array(m, w.aw_wanne_u_ptr(), n), amax: new Float32Array(m, w.aw_wanne_amax_ptr(), n), wand: new Uint8Array(m, w.aw_wanne_wand_ptr(), n) }; },
  wanneAmaxTau(tau) { this.w.aw_wanne_amax_tau(tau); },
  wanneLambdaMessen(x, y, ux, uy, l) { return this.w.aw_wanne_lambda_messen(x, y, ux, uy, l); },
  /** Lage der Wellenberge (m ab Start) laengs eines Strahls */
  wanneKaemme(x, y, ux, uy, l) { const w = this.w, n = w.aw_wanne_kaemme(x, y, ux, uy, l); return new Float64Array(w.memory.buffer, w.aw_wanne_mess_ptr(), n).slice(); },
  wanneMach(i = 0) { return this.w.aw_wanne_mach(i); },
  // Flache Stelle (Brechung), Lock-in-Messung, Fernfeld (Gitter)
  wanneFlachKreis(x, y, r, h) { this.w.aw_wanne_flach_kreis(x, y, r, h); },
  wanneFlachHalbebene(x0, y0, nx, ny, h) { this.w.aw_wanne_flach_halbebene(x0, y0, nx, ny, h); },
  wanneFlachLeeren() { this.w.aw_wanne_flach_leeren(); },
  wanneTiefe() { const w = this.w; return w.aw_wanne_tiefe_ptr ? new Float32Array(w.memory.buffer, w.aw_wanne_tiefe_ptr(), w.aw_wanne_nx() * w.aw_wanne_ny()) : null; },
  wanneCBei(x, y) { return this.w.aw_wanne_c_bei(x, y); },
  wanneLockin(an) { this.w.aw_wanne_lockin(an ? 1 : 0); },
  wanneRichtung(x, y, r) { const w = this.w; return { winkel: w.aw_wanne_richtung(x, y, r, 0), lambda: w.aw_wanne_richtung(x, y, r, 1) }; },
  wanneFernfeld(x, n = 721) { const w = this.w, m = w.aw_wanne_fernfeld(x, n); return new Float64Array(w.memory.buffer, w.aw_wanne_fern_ptr(), m).slice(); },
  wanneFernMaxima(schwelle = 0.08) { const w = this.w, n = w.aw_wanne_fern_maxima(schwelle); return Array.from(new Float64Array(w.memory.buffer, w.aw_wanne_mess_ptr(), n)); },
  wanneFernBreite(winkel) { return this.w.aw_wanne_fern_breite(winkel); },
  seilNeu(l = 2, kraft = 8, mu = 0.5, n = 240) { this.w.aw_seil_neu(l, kraft, mu, n); },
  seilParameter(p) { this.w.aw_seil_parameter(p.f, p.amp, p.lose ? 1 : 0, p.gamma, p.kraft); },
  seilErreger(an) { this.w.aw_seil_erreger(an ? 1 : 0); },
  seilPuls() { this.w.aw_seil_puls(); },
  seilLeeren() { this.w.aw_seil_leeren(); },
  seilLaufe(sek, max = 400) { return this.w.aw_seil_laufe(sek, max); },
  seilFelder() { const w = this.w, n = w.aw_seil_n() + 1, m = w.memory.buffer; return { u: new Float64Array(m, w.aw_seil_u_ptr(), n), amax: new Float64Array(m, w.aw_seil_amax_ptr(), n) }; },
  seilInfo() { const w = this.w; return { c: w.aw_seil_c(), zeit: w.aw_seil_zeit(), energie: w.aw_seil_energie(), verstaerkung: w.aw_seil_verstaerkung() }; },
  seilEigen(n) { return this.w.aw_seil_eigen(n); },
  seilTheorie(f) { return this.w.aw_seil_theorie(f); },
});

// === Radar ===
// Monostatischer Radarquerschnitt (kern/src/radar.rs): PO (Flaechen) + PTD (Kanten, Ufimzew) + SBR (Mehrfachreflexion).
// Koerper im Ursprung, x nach vorn, z nach oben; Azimut 0 = Radar von vorn (+x), Elevation > 0 = von oben. Winkel in Grad.
Object.assign(Atomwerk.prototype, {
  radarDa() { return !!this.w.aw_radar_koerper; },
  /** vorlage 0 Platte, 1 Kugel, 2 Zylinder, 3 Dieder, 4 Tripelspiegel, 5 Facetten-Tarnkoerper, 6 Rundkoerper, 7 Kegel; Rueckgabe Zahl der Rechenfacetten */
  radarKoerper(vorlage, groesse_m) { return this.w.aw_radar_koerper(vorlage, groesse_m); },
  /** Darstellungsnetz: Float32Array, je Dreieck 9 Zahlen x,y,z in m (Kopie) */
  radarFacetten() { const w = this.w, n = w.aw_radar_facetten(); return new Float32Array(w.memory.buffer, w.aw_radar_facetten_ptr(), 9 * n).slice(); },
  /** scharfe Kanten: Float32Array, je Kante 6 Zahlen (Kopie) */
  radarKanten() { const w = this.w, n = w.aw_radar_kanten(); return new Float32Array(w.memory.buffer, w.aw_radar_kanten_ptr(), 6 * n).slice(); },
  /** typ 0 Metall (PEC), 1 Radarabsorber (wert = Reflexionsfaktor in dB, z. B. -20), 2 Dielektrikum (wert = eps_r) */
  radarMaterial(typ, wert = 0) { this.w.aw_radar_material(typ, wert); },
  radarFrequenz(ghz) { this.w.aw_radar_frequenz(ghz); },
  /** 0 HH, 1 VV */
  radarPol(p) { this.w.aw_radar_pol(p); },
  /** RCS in m² (monostatisch) */
  radarRcs(azimut_grad, elevation_grad) { return this.w.aw_radar_rcs(azimut_grad, elevation_grad); },
  /** Float64Array(n): RCS in dBsm fuer Azimut 0..360 (Schritt 360/n) (Kopie) */
  radarPolar(elevation_grad, n = 360) { const w = this.w, k = w.aw_radar_polar(elevation_grad, n); return new Float64Array(w.memory.buffer, w.aw_radar_polar_ptr(), k).slice(); },
  /** Beitraege in m²: {flaechen, kanten, mehrfach, gesamt} (einzeln gerechnet; gesamt = kohaerente Summe) */
  radarAnteile(azimut, elevation) { const w = this.w; w.aw_radar_anteile(azimut, elevation); return { flaechen: w.aw_radar_anteil(0), kanten: w.aw_radar_anteil(1), mehrfach: w.aw_radar_anteil(2), gesamt: w.aw_radar_anteil(3) }; },
  /** Radargleichung Pr = Pt G² λ² σ / ((4π)³ R⁴) in dBm */
  radarEmpfang(pt_w, gewinn_db, ghz, r_m, sigma_m2) { return this.w.aw_radar_empfang(pt_w, gewinn_db, ghz, r_m, sigma_m2); },
  /** exakte Mie-Reihe der Metallkugel: σ/(π a²) bei ka */
  radarMie(ka) { return this.w.aw_radar_mie(ka); },
  /** {lambda, facetten, kanten, konvex, strahlen, netzBegrenzt, radius, vorlage, groesse, ghz} */
  radarInfo() { const i = (k) => this.w.aw_radar_info(k); return { lambda: i(0), facetten: i(1), kanten: i(2), konvex: i(3) > 0, strahlen: i(4), netzBegrenzt: i(5) > 0, radius: i(6), vorlage: i(7), groesse: i(8), ghz: i(9) }; },
  /** Strahlen je Seite des SBR-Gitters (Vorgabe 100) */
  radarStrahlen(n) { this.w.aw_radar_strahlen(n); },
});

// === Nukleosynthese ===
// Reaktionsnetz Fe…Pu (kern/src/nukleosynthese.rs): (n,γ), (γ,n), β⁻, α, Spaltung (Modell). Haeufigkeit je Saatkern, Zeit in s.
// Radiokarbon (kern/src/radiokarbon.rs): Zeiten in Jahren, Aktivitaet in Bq je g Kohlenstoff.
Object.assign(Atomwerk.prototype, {
  novaDa() { return !!this.w.aw_nova_neu; },
  /** Netz neu mit Saatkern [z, n] (Vorgabe ⁵⁶Fe) */
  novaNeu(z = 26, n = 30) { this.w.aw_nova_neu(z, n); },
  /** Bedingungen: lgNn = log10(n_n/cm⁻³), t9 in GK, tauStrom = mittlere Verweilzeit im Neutronenbad (s, 0 = kein Ausstroemen), an = Neutronen an */
  novaSetze(lgNn, t9, tauStrom, an = true) { this.w.aw_nova_setze(lgNn, t9, tauStrom, an ? 1 : 0); },
  /** anzahl Schritte zu dt Sekunden; Rueckgabe Zeit (s) */
  novaSchritt(dt, anzahl = 1) { return this.w.aw_nova_schritt(dt, anzahl); },
  /** Rueckzerfall-Schritt mit dt = faktor·t; Rueckgabe Zeit (s) */
  novaZerfallSchritt(faktor = 0.15, dtMin = 1e-3) { return this.w.aw_nova_zerfall_schritt(faktor, dtMin); },
  novaInfo() {
    const i = k => this.w.aw_nova_info(k);
    return { t: i(0), lgNn: i(1), t9: i(2), imBad: i(3), mittelA: i(4), neutronen: i(5), einfaenge: i(6), betas: i(7), spaltungen: i(8), alphas: i(9), energie: i(10),
      bilanz: { baryonen: i(11), ladung: i(12), energie: i(13) }, gold: i(14), goldEnde: i(15), aMax: i(16), kerne: i(17), an: i(18) > 0, platinEnde: i(19), tellurEnde: i(20), selenEnde: i(21) };
  },
  _novaF32(n, k) { return new Float32Array(this.w.memory.buffer, this.w.aw_nova_f32_ptr(), n * k).slice(); },
  _novaF64(n) { return new Float64Array(this.w.memory.buffer, this.w.aw_nova_f64_ptr(), n).slice(); },
  /** besetzte Kerne: Float32Array je [z, n, log10 Y] */
  novaKarte(min = 1e-9) { return this._novaF32(this.w.aw_nova_karte(min), 3); },
  /** Pfad (haeufigster Kern je Element im Bad): Float32Array je [z, n, Anteil] */
  novaPfad() { return this._novaF32(this.w.aw_nova_pfad(), 3); },
  /** stabile Kerne: Float32Array je [z, n] */
  novaTal() { return this._novaF32(this.w.aw_nova_tal(), 2); },
  /** Netzgrenzen: Float32Array je [z, n_lo, n_hi] */
  novaGrenzen() { return this._novaF32(this.w.aw_nova_grenzen(), 3); },
  /** Float64Array(301): Haeufigkeit je Massenzahl */
  novaA() { return this._novaF64(this.w.aw_nova_a()); },
  /** Float64Array(95): Haeufigkeit je Element jetzt */
  novaZ() { return this._novaF64(this.w.aw_nova_z()); },
  /** Sonnensystem r-Anteil log10 N_r (Si = 10⁶) je Isotop nach Goriely 1999, NaN ausserhalb 70…209 */
  novaSonne(a) { return this.w.aw_nova_sonne(a); },
  /** {sn, halb, halbGemessen, masseGemessen, sv, y} oder null */
  novaKern(z, n) { const f = k => this.w.aw_nova_kern(z, n, k); const sn = f(0); return Number.isNaN(sn) ? null : { sn, halb: f(1), halbGemessen: f(2) > 0, masseGemessen: f(3) > 0, sv: f(4), y: f(5) }; },
  c14Info() { const i = k => this.w.aw_c14_info(k); return { halb: i(0), halbFehler: i(1), qEntstehung: i(2), qZerfall: i(3), a0: i(4), atomeJeGramm: i(5), ausbeute: i(6), nulleffekt: i(7), verhaeltnis: i(8), libby: i(9) }; },
  /** Zaehlrohrmessung: {impulse, netto, nettoFehler, a, aFehler, alter, alterFehler, untergrenze, dauer, klicks: Float64Array (s)} */
  c14Messen(alterA, masseG, dauerS, seed = Date.now()) {
    const [hi, lo] = this._seed(seed); this.w.aw_c14_messen(alterA, masseG, dauerS, hi, lo); const m = k => this.w.aw_c14_mess(k);
    const r = { impulse: m(0), netto: m(1), nettoFehler: m(2), a: m(3), aFehler: m(4), alter: m(5), alterFehler: m(6), untergrenze: m(7) > 0, dauer: m(8) };
    r.klicks = this._novaF64(this.w.aw_c14_klicks()); return r;
  },
  c14Alter(a0, a) { return this.w.aw_c14_alter(a0, a); },
  /** Zerfallszeitpunkte (Jahre, sortiert) fuer n0 Kerne */
  c14Zerfall(n0, seed = 1) { const [hi, lo] = this._seed(seed); return this._novaF64(this.w.aw_c14_zerfall(n0, hi, lo)); },
  /** Proben: [{name, masse, von, bis}] */
  c14Proben() { const o = []; for (let i = 0; ; i++) { const m = this.w.aw_c14_probe(i, 0); if (Number.isNaN(m)) break; o.push({ name: this._text(this.w.aw_c14_probe(i, 3)), masse: m, von: this.w.aw_c14_probe(i, 1), bis: this.w.aw_c14_probe(i, 2) }); } return o; },
});

// === Beschleuniger ===
// Teilchenbeschleuniger (kern/src/beschleuniger.rs): Collider e+e-, pp, pp-quer; fester Strahl zum Vergleich.
// Einheiten GeV, m, nb. Detektor: Solenoid 2 T (r < 1,2 m), ECAL 1,25-1,55 m, HCAL 1,6-2,7 m, Myonkammern 3-5,5 m (Modell).
Object.assign(Atomwerk.prototype, {
  colDa() { return !!this.w.aw_col_einstellen; },
  /** maschine 0 e+e-, 1 pp, 2 pp-quer; energie = √s bzw. Strahlenergie (fest); Rueckgabe √s in GeV */
  colEinstellen(maschine, energie, fest = false) { return this.w.aw_col_einstellen(maschine, energie, fest ? 1 : 0); },
  colStartwert(s) { this.w.aw_col_startwert(Math.floor(s / 4294967296) >>> 0, s >>> 0); },
  colAnreichern(an) { this.w.aw_col_anreichern(an ? 1 : 0); },
  /** n Ereignisse erzeugen; das letzte bleibt fuer die Anzeige. Rueckgabe Zahl der erzeugten */
  colStoss(n = 1) { return this.w.aw_col_stoss(n); },
  colLeeren() { this.w.aw_col_leeren(); },
  /** letztes Ereignis: {teile: Float64Array (16 je Teilchen), n, punkte: Float32Array (x,y,z m), ecal, hcal} (Kopien) */
  colEreignisDaten() {
    const w = this.w, m = w.memory.buffer, n = w.aw_col_teile(), np = w.aw_col_punkte(), nk = w.aw_col_kalo_n();
    return { n, teile: new Float64Array(m, w.aw_col_teile_ptr(), 16 * n).slice(), punkte: new Float32Array(m, w.aw_col_punkte_ptr(), 3 * np).slice(),
      ecal: new Float64Array(m, w.aw_col_kalo_ptr(0), nk).slice(), hcal: new Float64Array(m, w.aw_col_kalo_ptr(1), nk).slice() };
  },
  /** {w, quelle, endzustand, gleichung, teilchen, final, geladen, hadronen, met:[x,y], neu:[...], entdeckt, abweichung, herkunft, anfang} */
  colEreignis() { return this._json(this.w.aw_col_json(0)); },
  /** {ereignisse, lumi_nb, endzustaende:[[name,n]], quellen:[[name,n]], r:[{w,r,fehler,n_had,n_mumu}], entdeckt, hist_summe} */
  colStatistik() { return this._json(this.w.aw_col_json(1)); },
  /** {w, sigma_tot_nb, kanaele:[{name, sigma_nb, anteil, hart, herkunft}]} */
  colKanaele() { return this._json(this.w.aw_col_json(2)); },
  /** [[code, symbol, key]] fuer die Teilchencodes (Katalog-ID, 1000 + Resonanz, 2000 + virtuell) */
  colNamen() { return this._json(this.w.aw_col_json(3)); },
  /** Histogramm der invarianten Masse: art 0 μμ, 1 ee, 2 γγ, 3 4ℓ; Uint32Array(300), log10(m/GeV) von -1 bis 3,5 (Kopie) */
  colHist(art) { const w = this.w; return new Uint32Array(w.memory.buffer, w.aw_col_hist_ptr(art), w.aw_col_hist_n()).slice(); },
  /** Kurve ueber √s: art 0 R, 1 σ_had, 2 σ_μμ, 3 σ gesamt, 4 σ(W), 5 σ(Z), 6 σ(tt̄), 7 σ(H), 8 σ_WW, 9 σ_ZH -> {x, y} */
  colKurve(art, n, lo, hi) { const w = this.w, k = w.aw_col_kurve(art, n, lo, hi), m = w.memory.buffer; return { x: new Float64Array(m, w.aw_col_kurve_x_ptr(), k).slice(), y: new Float64Array(m, w.aw_col_kurve_y_ptr(), k).slice() }; },
  /** {w, energie, eFest, sigmaTot, lumi, ereignisse, entdeckt, b, maschine, fest, wEreignis, mStrahl} */
  colInfo() { const i = k => this.w.aw_col_info(k); return { w: i(0), energie: i(1), eFest: i(2), sigmaTot: i(3), lumi: i(4), ereignisse: i(5), entdeckt: i(6), b: i(7), maschine: i(8), fest: i(9) > 0, wEreignis: i(10), mStrahl: i(11) }; },
  colSqrtsFest(e, maschine) { return this.w.aw_col_sqrts_fest(e, maschine); },
});
