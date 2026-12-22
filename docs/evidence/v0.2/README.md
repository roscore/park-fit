# Release verification · 2026-12-23

Trunk 0.22.2 built park-fit 0.2.0 with the release profile and CSP post-build hook. The output `dist/park-fit-fc4d86b589ccddfc_bg.wasm` was 435,333 bytes. SHA-256 was `aa2bcb60f9c12ef5d73de3fcdd76d70dd995607bbd63074846d24cff62ca6ded`.

## Test-first log

| Command | RED | GREEN |
| --- | --- | --- |
| `cargo test --locked --test roster` | Roster file missing | 1 passed, 18 records validated |
| `cargo test --locked --test game` | Missing game module | 6 initial tests passed, including solver-to-input replay for 12 stages |
| `bash tools/privacy_check.sh` | Absolute roster citations flagged | Reviewed source fields allowed, positive probe passed |
| `python -B tools/game_check.py` | Missing mode switch on the calculator build | All game scenarios passed after rebuilding |
| `python -B tools/game_check.py --evidence` | One collision counted twice at variable intervals | One contact per bump, PNG and link passed |
| `cargo test --locked --test game` | Double bump and missing solid parked neighbors | 8 passed after contact and layout changes |
| `cargo test --locked --test game` | Exact-width lift accepted Model Y. Full-lock fixture stopped 171 mm off centre | 10 passed after fixing the width tolerance and driving six more ticks in the fixture |
| `python -B tools/game_check.py` | Opening a selector restarted the run. Same-tab hash navigation missed the challenge | Both regressions passed on the rebuilt release |
| `cargo test --locked --test roster` | Missing Avante N and schema rejected a special without sales fields | Three tests passed with 18 ranked cars and one sourced special |
| `python -B tools/game_check.py` | Touch selector could not find 현대 아반떼 N | Desktop and touch show 선생님 추천. The special starts with its own storage key and switching back restores the sales link |

The first browser stop check also matched the initial instruction. It now waits for the in-bay prompt and uses deterministic clock steps for the keyboard run. The touch run uses Chromium touch events.

## Final checks

- `cargo test --locked` passed 24 tests, comprising 11 calculator, 10 game and 3 roster tests. No failures or ignored tests.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings` and `git diff --check` passed.
- `trunk build --release` reported success. Both browser scripts intercepted requests and served static files from dist.
- `python -B tools/browser_check.py` passed WebGL2 at 1280×800 and 390×844 and Canvas2D at 1280×800.
- `bash tools/privacy_check.sh` passed the repository scan and positive probe.
- `python -B tools/game_check.py --evidence --special-only` passed navigation, desktop and touch scenarios and checked 81 stage 02 driving frames. The new stage 01 screenshot shows the Avante N, its recommendation label, separate Hyundai links and the 5.85 m radius. The ranked-car screens and result card were unchanged, so their 2026-12-22 captures were retained.

[Avante N 1280×800](special.png) · [Desktop 1280×800](desktop.png) · [Touch 390×844](mobile.png) · [Gameplay 960×600, 81 frames, 10.12 s](gameplay.gif) · [Result card 1080×640](result.png)

[Vehicle specifications and sales URLs](../../../data/cars/v0.2.json) · [Coverage, source reconciliation and omissions](../../../UNVERIFIED.md)
