# Contributing to Atomwerk

Thanks for helping. Small, clear changes are the easiest to review. Look for issues labelled `good first issue` or `help wanted`, and say in the issue that you want to take it.

## Rules of the project

- **Physics first.** Conservation of energy, momentum, charge, baryon and lepton number must hold exactly in every reaction. Use measured values (IAEA, PDG, NIST, NUBASE) and name the source in a comment.
- **Say when it is a model.** Any simplification is labelled "Modell" or "Darstellungstrick" in the interface and listed in `DOKU/PHYSIK.md`.
- **No external crates** and no JavaScript framework. The project builds with plain Rust and runs as plain web files.
- **Keep it readable for school students.** Explanations in the interface aim at the upper grades of a German Gymnasium.

## Set up

```sh
git clone https://github.com/clean09/atomwerk.git
cd atomwerk
rustup target add wasm32-unknown-unknown
```

## Check your change

```sh
cargo test -p kern --release
```

All tests must pass. The full run takes about 15 minutes; while you work, run only the file you touched, for example `cargo test -p kern --release --test radar`.

If you changed the interface, rebuild the wasm (see README), serve `web/` and look at the view you changed, also at a phone width of 375 px. Animations must respect `prefers-reduced-motion`.

Please leave `web/atomwerk.wasm` out of your pull request. It is a compiled file that nobody can review, so the maintainer rebuilds it after merging (`git restore web/atomwerk.wasm` undoes your local build).

GitHub runs all tests on every pull request, so you do not have to wait for the full suite on your computer.

## Pull requests

Describe what changed and why, which tests you ran, and for physics changes the source of your numbers.
