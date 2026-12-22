"""Pass --evidence to record the release, adding --special-only to keep ranked captures."""
import json
import os
import sys
import subprocess
from pathlib import Path
from urllib.parse import urlunsplit

from playwright.sync_api import expect, sync_playwright

ROOT = urlunsplit(("https", "park-fit.invalid", "/park-fit/", "", ""))
MIME = {".css": "text/css", ".html": "text/html; charset=utf-8",
        ".wasm": "application/wasm", ".js": "application/javascript"}
OUT = Path("docs/evidence/v0.2")
CAPTURE = "--evidence" in sys.argv
CAPTURE_RANKED = CAPTURE and "--special-only" not in sys.argv
CARS = json.loads(Path("data/cars/v0.2.json").read_text(encoding="utf8"))


def visit(browser, mobile=False, hash_="", blocked=False, clock=False):
    w, h = (390, 844) if mobile else (1280, 800)
    page = browser.new_page(viewport={"width": w, "height": h}, has_touch=mobile)
    page.set_default_timeout(7000)
    errors = []

    def serve(route):
        name = route.request.url.removeprefix(ROOT) or "index.html"
        file = Path("dist") / name
        if name != file.name or not file.is_file() or file.suffix not in MIME:
            errors.append(route.request.url)
            route.abort()
        else:
            route.fulfill(path=file, content_type=MIME[file.suffix])

    page.route("**/*", serve)
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    if blocked:
        page.add_init_script("Object.defineProperty(window,'localStorage',{get(){throw Error()}})")
    if clock:
        page.clock.install(time="2026-12-22T01:00:00Z")
        page.clock.pause_at("2026-12-22T01:00:02Z")
    page.goto(ROOT + hash_)
    expect(page.locator("#verdict")).to_have_text("한 번에 됨")
    if not hash_:
        page.click("#toggle")
    expect(page.locator("#game")).to_be_visible()
    assert page.evaluate("[document.documentElement.scrollWidth,document.documentElement.scrollHeight]") == [w, h]
    for selector in ["#steer", "#go", "#back", "#arena", "#rank", "#stage"]:
        expect(page.locator(selector)).to_be_in_viewport(ratio=0.98)
    return page, errors


def navigation(browser):
    page, errors = visit(browser, clock=True)
    page.click("#toggle")
    page.select_option("#car", index=3)
    page.fill("#width","201")
    page.press("#width","Tab")
    page.click("#toggle")
    page.click("#tile-1")
    page.keyboard.down("ArrowUp")
    page.clock.run_for(512)
    page.keyboard.up("ArrowUp")
    page.clock.run_for(64)
    timer = page.inner_text("#timer")
    page.dispatch_event("#stage", "click")
    page.clock.run_for(64)
    assert timer != "00.0" and page.inner_text("#timer") != "00.0", "opening the selector reset the game"
    page.click("#toggle")
    expect(page.locator("#width")).to_have_value("201")
    page.goto(ROOT + "#game/dolphin/3/6/24000/1/0/12/80")
    expect(page.locator("#challenge")).to_contain_text("6번째")
    expect(page.locator("#model")).to_have_value("BYD 돌핀")
    assert page.evaluate("localStorage.length") == 1
    assert not errors, errors
    page.close()
    print("navigation: calculator state, selector and same-tab challenge passed")


def desktop(browser):
    page, errors = visit(browser, clock=True)
    expect(page.locator("#stage option")).to_have_count(12)
    expect(page.locator("#model option")).to_have_count(len(CARS))
    for i, car in enumerate(CARS):
        page.select_option("#model", index=i)
        expect(page.locator("#spec")).to_have_attribute("href", car["spec_url"])
        if car.get("special"):
            expect(page.locator("#rank")).to_have_text("선생님 추천")
            assert page.get_attribute("#rank", "href") is None
            expect(page.locator("#market")).to_have_text("국산")
            expect(page.locator("#turn-spec")).to_be_visible()
            expect(page.locator("#turn-spec")).to_have_attribute("href", car["radius_url"])
            expect(page.locator("#dimensions")).to_contain_text("회전 반경 5.85 m")
            page.clock.run_for(64)
            if CAPTURE:
                page.screenshot(path=OUT / "special.png")
            page.keyboard.down("w")
            page.clock.run_for(320)
            page.keyboard.up("w")
            expect(page.locator("#timer")).not_to_have_text("00.0")
            assert page.evaluate("!!localStorage.getItem('park-fit.02.avante-n.0')")
        else:
            expect(page.locator("#rank")).to_have_text(f"2026년 1~11월 판매 {car['rank']}위 · 출처")
            expect(page.locator("#rank")).to_have_attribute("href", car["sales_url"])
    page.select_option("#model", index=0)
    expect(page.locator("#rank")).to_have_attribute("href", CARS[0]["sales_url"])
    page.select_option("#stage", index=9)
    expect(page.locator("#cue")).to_contain_text("제원")
    page.select_option("#stage", index=1)
    page.clock.run_for(32)
    before = page.screenshot()
    page.keyboard.down("w")
    page.clock.run_for(464)
    page.keyboard.down("a")
    page.clock.run_for(160)
    expect(page.locator("#steer")).not_to_have_attribute("data-lock", "0")
    assert before != page.screenshot()
    page.keyboard.up("a")
    page.keyboard.up("w")
    page.keyboard.down("ArrowDown")
    page.clock.run_for(64)
    expect(page.locator("#changes")).to_have_text("1")
    page.keyboard.up("ArrowDown")
    page.select_option("#stage", index=0)
    page.keyboard.down("ArrowUp")
    page.clock.run_for(4208)
    expect(page.locator("#hits")).to_have_text("1", timeout=15000)
    page.keyboard.up("ArrowUp")
    page.click("#retry")
    page.keyboard.down("w")
    page.clock.run_for(3328)
    expect(page.locator("#cue")).to_contain_text("지금 멈추", timeout=15000)
    page.keyboard.up("w")
    page.clock.run_for(32)
    expect(page.locator("#result")).to_be_visible()
    expect(page.locator("#result")).to_contain_text("내 차로 이 주차장 몇 번 만에?")
    expect(page.locator("#result")).to_contain_text("2번째")
    with page.expect_download() as dl:
        page.click("#png")
    assert dl.value.path().read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
    if CAPTURE_RANKED:
        dl.value.save_as(OUT / "result.png")
    page.click("#share")
    link = page.input_value("#link")
    assert link.startswith(ROOT+"#game/sorento/1/2/")
    guest, guest_errors = visit(browser, hash_=link[len(ROOT):])
    expect(guest.locator("#challenge")).to_contain_text("2번째")
    assert guest.evaluate("localStorage.length")==0
    guest.close()
    page.reload()
    page.clock.run_for(64)
    expect(page.locator("#verdict")).to_have_text("한 번에 됨")
    page.click("#toggle")
    expect(page.locator("#best")).to_contain_text("★")
    page.select_option("#model", index=1)
    expect(page.locator("#best")).not_to_contain_text("★")
    page.click("#toggle")
    expect(page.locator("#verdict")).to_have_text("한 번에 됨")
    assert not errors + guest_errors, errors + guest_errors
    page.close()
    print("desktop: driving, contact, scores, storage, PNG, challenge and calculator passed")


def touch(browser):
    page, errors = visit(browser, True, blocked=True)
    page.select_option("#model", label="현대 아반떼 N")
    expect(page.locator("#rank")).to_have_text("선생님 추천")
    expect(page.locator("#rank")).to_be_in_viewport(ratio=1)
    expect(page.locator("#turn-spec")).to_be_visible()
    page.select_option("#model", index=0)
    page.select_option("#stage", index=1)
    points = []
    for name in ["#steer", "#go"]:
        b = page.locator(name).bounding_box()
        points.append(dict(x=b["x"]+b["width"]/2, y=b["y"]+b["height"]/2, id=len(points)))
    session = page.context.new_cdp_session(page)
    def send(kind):
        session.send("Input.dispatchTouchEvent", dict(type=kind, touchPoints=points))
    send("touchStart")
    page.wait_for_timeout(700)
    points[0]["x"] -= 45
    send("touchMove")
    expect(page.locator("#steer")).not_to_have_attribute("data-lock", "0")
    expect(page.locator("#timer")).not_to_have_text("00.0")
    page.wait_for_timeout(550)
    if CAPTURE_RANKED:
        page.screenshot(path=OUT / "mobile.png")
    points.clear()
    send("touchEnd")
    expect(page.locator("#steer")).to_have_attribute("data-lock", "0")
    assert not errors, errors
    page.close()
    print("touch: simultaneous steering and pedal with storage disabled passed")


def gameplay(browser):
    # Drive through the real interval, keyboard handlers, WASM and renderer.
    page, errors = visit(browser, clock=True)
    page.select_option("#stage", index=1)
    frames = []

    def drive(ticks):
        for _ in range(ticks):
            page.clock.run_for(128)
            frames.append(page.screenshot())
        print(page.inner_text("#cue"), flush=True)

    key = page.keyboard
    drive(3)
    key.down("ArrowUp")
    drive(21)
    key.down("ArrowLeft")
    drive(12)
    if CAPTURE_RANKED:
        (OUT / "desktop.png").write_bytes(frames[-1])
    drive(18)
    assert page.inner_text("#hits") == "1"
    key.up("ArrowUp")
    drive(4)
    key.down("ArrowDown")
    drive(12)
    key.up("ArrowLeft")
    drive(8)
    key.up("ArrowDown")
    drive(3)
    assert page.inner_text("#changes") == "1" and not errors, errors
    assert len(set(frames)) > 50
    page.close()
    if not CAPTURE_RANKED:
        print(f"verified {len(frames)} gameplay frames")
        return
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "image2pipe", "-framerate", "8",
                    "-i", "-", "-an", "-filter_complex",
                    "scale=960:600:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse=dither=bayer",
                    "-loop", "0", str(OUT / "gameplay.gif")],
                   input=b"".join(frames), check=True)
    print(f"recorded {len(frames)} gameplay frames")


if __name__ == "__main__":
    if CAPTURE:
        OUT.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as runtime:
        browser = runtime.chromium.launch(args=["--enable-unsafe-swiftshader","--mute-audio"],
                                          executable_path=os.getenv("PARK_FIT_CHROMIUM") or None)
        navigation(browser)
        if CAPTURE:
            gameplay(browser)
        desktop(browser)
        touch(browser)
        browser.close()
