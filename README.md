# Rust Solar System

A small N-body simulation modeling the Solar System: the Sun, Mercury, Venus, Earth, Mars and Jupiter, moved by gravity. Everything is drawn with a minimal version of my [software renderer](https://github.com/DAN0550/software_renderer_rust). Written in June 2025 while learning Rust.

The simulation uses Newtonian gravity, and doesn't account for relativistic effects, because I made it before we covered that in physics class.

The masses, positions and velocities of celestial bodies are from NASA JPL's [Horizons System](https://ssd.jpl.nasa.gov/horizons), for 9 June 2025 at 00:00 TDB, relative to the Solar System's barycenter.

As a test, I timed Venus' orbital period with a stopwatch. Venus' orbital period is about 225 days, so at 30 days per second it should take about 7.5 seconds for a full orbit around the Sun, which matches my measurements.

## Running it

You need [Rust](https://rustup.rs).

```bash
cargo run --release
```

On Linux you may need these packages first:

```bash
sudo apt install libxkbcommon-dev libwayland-cursor0 libwayland-dev
```

Tested on Linux with stable Rust 1.98.1.

## Controls

Starts paused. Press 2, 3 or 4 to start.

| Keys | Action |
|---|---|
| 1 | Pause |
| 2 | 1 day per second |
| 3 | 30 days per second |
| 4 | 1 year per second |
| 5 - 9 | Each 10 times faster than the last |
| W A S D | Move |
| E / Q | Up / down |
| I J K L | Look around |
| Esc | Quit |

From 5 upwards, the time step is so long that the planets literally get thrown out of their orbits.

## Notes

The Sun and planets are drawn much larger than they actually are to make them easier to see.

The code that builds the spheres, in `src/shapemaker.rs`, is not mine. I copied it from online to get spheres quickly, but I don't remember from where.

## Changes since then

In December 2026 I renamed the project, removed a build setting that needed nightly Rust, and changed the number keys to match the window title.
