# Data sources

Atomwerk uses measured data wherever it can. Nothing here is invented: where a value is a model or a
display trick, the program and `DOKU/PHYSIK.md` say so.

| Data | Source | Where |
| --- | --- | --- |
| Nuclide ground states: masses, half-lives, decay modes, spins | IAEA Nuclear Data Section, LiveChart of Nuclides (`ground_states.csv`, extracted 2023-10-18), which compiles ENSDF, AME2020 and NUBASE2020 | `daten/roh/ground_states.csv`, generated into `kern/src/daten/` by `daten/werkzeug` |
| Particle masses, lifetimes, branching ratios, cross sections | Particle Data Group, Review of Particle Physics | `kern/src/teilchen.rs`, `kern/src/beschleuniger.rs` |
| Atomic spectral lines and levels | NIST Atomic Spectra Database (U.S. government work) | `kern/src/niveaus.rs`, `kern/src/optik/` |
| Solar r-process residuals | Goriely 1999 (A&A 342, 881), tabulated in Arnould, Goriely & Takahashi 2007 (Phys. Rep. 450, 97) | `kern/src/nukleosynthese.rs` |
| Element discovery criterion (lifetime of at least 1e-14 s) | IUPAC/IUPAP, Pure Appl. Chem. 63 (1991) 879 | `web/js/jagd.js` |

The IAEA Nuclear Data Services provide their data free of charge; please cite the original
evaluations (ENSDF, AME2020: Chinese Physics C 45 (2021) 030003, NUBASE2020: Chinese Physics C 45 (2021) 030001)
when you reuse them. The data files keep their original terms; the MIT License of this repository covers only
the code written for Atomwerk.
