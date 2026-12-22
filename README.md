![park-fit demo](docs/park-fit-demo.gif)

# 파크핏 · park-fit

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

## English

park-fit is a Korean-first, browser-only parking simulator. The Rust core runs locally in WebAssembly. The app needs only its own static files. It has no backend, remote assets, telemetry, or persistent storage.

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
```

The privacy check uses Git's tracked and non-ignored untracked file list. It runs a positive probe in a temporary repository. Pages checks run on pushes to main, pull requests, and manual dispatch. Publishing requires a successful main-branch run with Pages configured for GitHub Actions. Non-public repositories skip artifact upload and deployment unless the repository variable `ALLOW_PRIVATE_PAGES` is explicitly set to `true`. Check the site's access settings before opting in.

## License

MIT © park-fit contributors. See [LICENSE](LICENSE).
