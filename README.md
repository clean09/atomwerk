# Atomwerk

[![Live demo](https://img.shields.io/badge/demo-open%20in%20browser-e8c36a)](https://clean09.github.io/atomwerk/)
[![Tests](https://github.com/clean09/atomwerk/actions/workflows/test.yml/badge.svg)](https://github.com/clean09/atomwerk/actions/workflows/test.yml)
[![Demo build](https://github.com/clean09/atomwerk/actions/workflows/pages.yml/badge.svg)](https://github.com/clean09/atomwerk/actions/workflows/pages.yml)
[![Code: MIT](https://img.shields.io/badge/code-MIT-blue)](LICENSE)
[![Docs: CC BY 4.0](https://img.shields.io/badge/docs-CC%20BY%204.0-lightgrey)](LICENSE-DOCS.md)

**[▶ Try it in your browser](https://clean09.github.io/atomwerk/)**, no install needed.

An interactive physics playground, from quarks to supernovae. You place nuclei, particles and light in a chamber and watch what really happens: fusion, fission, decay, pair creation, spectral lines, waves, radar echoes. Every reaction keeps energy, momentum, charge, baryon and lepton number exactly, and the numbers come from measured data (IAEA, PDG, NIST). Wherever the program has to simplify, it says so and labels it **Modell** (model) or **Darstellungstrick** (display trick).

Made for the upper grades of school (German Oberstufe) and anyone curious. The interface is in German with English view names; code comments are in German.

![Critical mass: a chain reaction in uranium](DOKU/oberflaeche-kritische-masse.jpg)

## Jump straight in

| View | Open it |
| --- | --- |
| Chamber with ready-made experiments | [https://clean09.github.io/atomwerk/](https://clean09.github.io/atomwerk/) |
| Light Lab (rays and waves) | [#labor](https://clean09.github.io/atomwerk/#labor) |
| EM Spectrum | [#spektrum](https://clean09.github.io/atomwerk/#spektrum) |
| Ripple Tank | [#wanne](https://clean09.github.io/atomwerk/#wanne) |
| Radar Lab | [#radar](https://clean09.github.io/atomwerk/#radar) |
| Collider | [#collider](https://clean09.github.io/atomwerk/#collider) |
| Element Hunt | [#jagd](https://clean09.github.io/atomwerk/#jagd) |
| Nuclide Chart | [#karte](https://clean09.github.io/atomwerk/#karte) |

Needs a current browser with WebAssembly (tested in Chromium-based browsers, also at phone width). Your Element Hunt collection is stored only in your own browser.

## What you can do

- **Kammer (chamber):** drop in any nucleus up to Z = 118 and fire neutrons, protons, alphas, photons or electrons at it. Scenes include the pp chain, critical mass, a neon tube and a hot photon bath with pair plasma.
- **Light Lab:** ray optics with real dispersion (rainbow, prism, spectroscope), and a wave mode (FDTD) for double slits, edge diffraction, a Hertzian dipole and single photons.
- **EM Spectrum:** Planck radiation and the whole spectrum from radio to gamma rays.
- **Ripple Tank:** water waves with Doppler effect, refraction and gratings.
- **Radar Lab:** radar cross sections of plates, spheres, cones and more (physical optics, PTD, Mie).
- **Collider:** e⁺e⁻ and pp collisions from 1 MeV to 14 TeV, detector tracks, the Z peak and the R ratio.
- **Supernova and radiocarbon:** gold from the r-process, and dating a sample with C-14.
- **Element Hunt:** collect every element you really produce in the chamber.

| | |
| --- | --- |
| ![Collider event](DOKU/collider-ereignis.jpg) | ![Gold from the r-process](DOKU/supernova-gold.jpg) |
| ![White light as a wave through a prism](DOKU/wellen-prisma.jpg) | ![Radar polar plot](DOKU/radar-polar.jpg) |

## Run it

**In the browser:** open the [live demo](https://clean09.github.io/atomwerk/). It is built from the source in this repository on every change to `main`.

**Windows:** download `Atomwerk.exe` from the [latest release](https://github.com/clean09/atomwerk/releases/latest) and start it. It opens the app in your browser; nothing is installed.

**Any system:** the web app in `web/` already contains the compiled `atomwerk.wasm`. Serve the folder with any static web server and open it in a browser:

```sh
cd web
python -m http.server 8000
# then open http://localhost:8000
```

## Build it yourself

You need [Rust](https://rustup.rs) (stable) with the WebAssembly target. There are no external crates.

```sh
rustup target add wasm32-unknown-unknown
```

On Windows, `bauen.cmd` does everything: generates the nuclide table, runs all tests, builds the wasm into `web/` and builds `Atomwerk.exe`. On other systems run the same steps by hand:

```sh
cargo run -q -p werkzeug --release
cargo test -p kern --release
cargo build -p atomwerk_wasm --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/atomwerk_wasm.wasm web/atomwerk.wasm
```

The full test suite takes about 15 minutes; `cargo test -p kern --release --test wellen` and the other files in `kern/tests/` run on their own in seconds.

## How it is built

| Path | What is in it |
| --- | --- |
| `kern/` | The physics core in Rust: particles, nuclides, reactions, conservation laws, optics, waves, radar, collider |
| `wasm/` | Thin C ABI (`aw_*`) that exposes the core to the browser |
| `web/` | The interface: plain JavaScript, CSS and canvas, no framework |
| `starter/` | Small Windows program that embeds `web/` and serves it locally |
| `daten/` | Raw nuclide data and the tool that turns it into Rust tables |
| `DOKU/` | Physics notes with sources and limits (`PHYSIK.md`), architecture, interface, roadmap |

## Licenses

- Code: [MIT](LICENSE)
- Documentation and images in `DOKU/`: [CC BY 4.0](LICENSE-DOCS.md)
- Measured data: see [DATA-SOURCES.md](DATA-SOURCES.md), with credit to IAEA, PDG and NIST

## Contributing

Contributions are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md). A good start: check a number in `DOKU/PHYSIK.md` against its source, or open an issue when something in the chamber looks physically wrong.
