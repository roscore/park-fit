![park-fit demo](docs/park-fit-demo.gif)

# 파크핏 · park-fit v0.2

▶ **바로 써 보기 / Try it now:** 저장소 오른쪽 About 링크 (GitHub Pages)

**KO** 추정 결과입니다. 실제 차량 치수와 현장 확인을 대체하지 않아요.
**EN** Estimates only; they do not replace measuring the real car and checking the site.

## 한국어

차 사기 전(대형 SUV·전기차)이나 이사할 집 지하주차장·기계식 주차·좁은 골목이 걱정될 때, "이 차로 돌아 들어갈 수 있을까?"를 미리 보는 3D 주차 시뮬레이터예요. 모든 계산은 브라우저 안에서만 하고 서버·계정·추적이 없어요.

1. **차량**: 경차·준중형 세단·중형/대형 SUV·대형 전기 SUV·1톤 트럭 (근사 제원, 전장·전폭·축거·전고·오버행·최소 회전 반경 cm로 수정).
2. **장소**: 지하 램프+직각 주차, 기계식 팔레트(폭·길이·높이 제한), 좁은 골목 직각 진입, 평행 주차. 벽·기둥을 추가·이동·크기 수정.
3. **3D 보기**: 회전 궤적(민트)과 충돌 구간(빨강), 3D/탑뷰/운전석 시점, 자동 주행 재생·타임라인, 방향키·화면 버튼으로 직접 운전.
4. **판정**: 한 번에 됨 / 꺾어서 됨(N번) / 안 됨 + 이유 하나(예: "천장 공간 23 cm 부족")와 해결책 하나.
5. **차량 비교**: 지금 차를 A로 고정하고 다른 차와 최소 여유·전환 횟수를 비교.
6. **장소 저장**: 장소를 JSON 파일로 내보내고 다시 불러오기.

자전거 모델 기반 추정이라, 탐색하지 않은 다른 경로로는 들어갈 수도 있어요. 경사 변화·하부 간섭·타이어 미끄러짐·움직이는 물체는 반영하지 않아요.

**주차 게임**에서 차량과 코스를 골라 12개 주차 미션에 도전해 보세요. 판매 순위에 오른 국산차 8종과 수입차 10종 외에 **선생님 추천** 차량인 아반떼 N도 고를 수 있어요. 시도 횟수와 최고 기록은 이 브라우저에만 저장돼요.

## English

A Korean-first, browser-only parking simulator. The Rust core runs locally in WebAssembly. The app needs only its own static files. It has no backend, remote assets, leaderboard or telemetry. The calculator remains the default and keeps its settings in memory. Only the game writes to localStorage.

## 내 차로 이 주차장 몇 번 만에?

Choose **주차 게임** for 12 challenges, from a supermarket bay to apartment pillars, a narrow ramp, mechanical lifts, a T-junction and parallel parking. Choose a stage and a car. The first pedal input starts the clock and counts one attempt. Use arrows or WASD, or hold a pedal and drag the steering wheel left or right with a second finger. Release steering to straighten. The yellow tracks preview the path at the current steering angle. Red means contact. Back away to continue.

Release the pedal inside the mint bay with the car within 10° of parallel to the bay, nose in or out. The body and mirrors must fit. An oversized car cannot start. Each completed run gets at least one star. For higher scores meet **all** limits in a row.

| Stars | Contacts | Direction changes | Game time | Distance from centre | Angle |
| --- | ---: | ---: | ---: | ---: | ---: |
| ★★★ | 0 | 2 | 30 s | 15 cm | 3° |
| ★★ | 1 | 5 | 60 s | 30 cm | 6° |

The timer includes stops and uses the simulation clock, capped at 80 ms per update. Best results favour stars, then fewer contacts, fewer changes, lower time, smaller offset and smaller angle. Attempts and best scores are per car and stage on this browser. Clearing site data clears them. Storage restrictions can prevent saving. **PNG 저장** downloads a local result card. **공유 링크** selects a URL to copy. Its fragment includes the car ID, stage, attempts and score inputs. Anyone with the link can read or edit the record. Opening it sets up a challenge without writing the shared score to local storage.

The [roster](data/cars/v0.2.json) includes 18 ranked model families and one extra playable Hyundai Avante N (Elantra N) marked **선생님 추천**. Domestic ranks use Korean passenger-car sales. Import ranks use KAIDA new registrations grouped by family. See [coverage and measurement notes](UNVERIFIED.md) and the [v0.3 guide](tools/add_cars.md). Source links open external sites only when clicked.

[Avante N](docs/evidence/v0.2/special.png) · [Desktop](docs/evidence/v0.2/desktop.png) · [Touch](docs/evidence/v0.2/mobile.png) · [Gameplay](docs/evidence/v0.2/gameplay.gif) · [Result card](docs/evidence/v0.2/result.png)

## Try a maneuver

1. Choose a vehicle and edit the approximate dimensions in centimetres. Rear overhang is derived from length, wheelbase, and front overhang. The turning radius is measured at the outer front wheel.
2. Pick the basement ramp and stall, mechanical pallet, narrow corner, or parallel space. **예제 불러오기** loads a ramp with an extra wall and pillar. The default sedan needs a three-point maneuver there.
3. Use **벽 · 기둥 편집** to add, move, resize, or remove obstacles. In top view X increases to the right and Y increases upward. The origin is at the middle of the stall entrance or the near edge of the parallel space. Changing a space dimension adjusts the original boundaries while retaining custom blocks.
4. Press **자동 주행** to play or pause. Scrub the timeline or select a single pass or three-point route. The mechanical pallet uses straight entry. Hold arrow keys, WASD, or the on-screen arrows to steer and drive. Reset returns to the planned path.
5. Drag in 3D to orbit, scroll or use the zoom buttons, or choose top or driver view. Mint shows the sweep. Red marks contact. **A 고정** freezes the current vehicle for a comparison with the next vehicle on the same layout and route mode.
6. **내보내기** downloads the place as JSON. **가져오기** reads a local place file. The file contains the place kind, width, depth, height and a list of axis-aligned blocks, all distances in metres. Input is limited to 32 KiB and 48 blocks. Invalid files leave the current place unchanged.

## Reading the estimate

| Result | Meaning |
| --- | --- |
| 한 번에 됨 | One continuous forward or reverse run clears the sampled path. |
| 꺾어서 됨 (3번) | Three runs with two direction changes clear the sampled path. |
| 안 됨 | No tested route in the selected mode clears all limits. |

The solver integrates constant-curvature bicycle arcs about the rear axle. Ackermann wheel angles assume a track 16 cm narrower than the body. The model adds 13 cm for each mirror. It samples at most 3.5 cm of rear-axle travel per step. The renderer traces four corners and both mirrors. The collision test projects the full body and mirror rectangles onto vehicle and obstacle axes. The reported clearance is the minimum signed separating gap across these tests, overhead clearance and the centred target margins. Touching counts as collision. Manual mode reports the current pose.

Recommended mode tries single runs before multi-point routes. It searches a finite selection of arc radii and reversal angles, with straight segments solved for the target. A failed search cannot rule out other paths. The ramp is a level plan with a uniform height limit. The simulation omits grade transitions, underbody clearance, tyre slip, moving objects, pallet weight and gaps between samples.

## Build and verify

Use current stable Rust with Clippy and rustfmt, Trunk 0.22.2, Python 3, and Bash. The Trunk post-build hook hashes its generated bootstrap into the CSP. The only JavaScript is generated as part of the WASM build.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
trunk build --release
bash tools/privacy_check.sh
```

Serve the contents of `dist` as static files mounted at `/park-fit/` with the WASM MIME type. For a local preview use `trunk serve --release --no-autoreload` and open the configured public path. The development reload script is excluded by the release CSP.

To exercise the release without a running server, install Python Playwright and its Chromium build, then run the browser check. Set `PARK_FIT_CHROMIUM` to use an existing Chromium executable. The check intercepts requests and serves the built files in memory. It tests desktop and touch layouts at 1280×800 and 390×844, WebGL2 and the Canvas2D software renderer, controls, collision feedback, and JSON transfers.

```sh
python -m pip install playwright
python -m playwright install chromium
python tools/browser_check.py
python tools/game_check.py
```

The game checks drive the built WASM with Playwright, including a simultaneous two-finger gesture. To regenerate the evidence run `python tools/game_check.py --evidence` after a release build with FFmpeg on PATH. It steps the browser clock between keyboard inputs and encodes screenshots of the actual game. No audio is played or recorded.

The privacy check allows HTTPS citations from reviewed hosts only in the roster source fields. The privacy check uses Git's tracked and non-ignored untracked file list. It runs a positive probe in a temporary repository. Pages checks run on pushes to main, pull requests, and manual dispatch. Publishing requires a successful main-branch run with Pages configured for GitHub Actions. Non-public repositories skip artifact upload and deployment unless the repository variable `ALLOW_PRIVATE_PAGES` is explicitly set to `true`. Check the site's access settings before opting in.

## License

MIT © park-fit contributors. See [LICENSE](LICENSE).
