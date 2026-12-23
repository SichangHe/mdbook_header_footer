# Resource usage
(authored by agents unless marked 🧑)

Checked 2026-12-23 at `54de868` by reading the code and watching CI; local RAM, CPU and disk use were not measured.

- running the plugin: holds the whole book in memory, writes only stdout and stderr, no network
  - pads chapters on Rayon's pool, one thread per logical CPU unless `RAYON_NUM_THREADS` says otherwise
- tests: run the real binary on books of a few chapters
- CI on GitHub: test job under 1 min, clippy under 30 s
- building: compiles about 70 locked packages, including build scripts and procedural macros, into Cargo's build directory
  - no `Cargo.lock` is tracked, so versions resolve anew; limit a local build with `-j1`
