"""Exercise the release directly from dist, without starting a server."""
from pathlib import Path
from urllib.parse import urlunsplit
import json
import os
import tempfile

from playwright.sync_api import expect, sync_playwright

ROOT = urlunsplit(("https", "park-fit.invalid", "/park-fit/", "", ""))
MIME = {".css": "text/css", ".html": "text/html; charset=utf-8",
        ".wasm": "application/wasm", ".js": "application/javascript"}


def exercise(browser, mobile=False, fallback=False):
    w, h = (390, 844) if mobile else (1280, 800)
    page = browser.new_page(viewport={"width": w, "height": h}, has_touch=mobile)
    page.set_default_timeout(6000)
    errors = []

    def serve(route):
        url = route.request.url
        name = url.removeprefix(ROOT) or "index.html"
        file = Path("dist") / name
        if not url.startswith(ROOT) or name != file.name or not file.is_file():
            errors.append(url)
            route.abort()
            return
        route.fulfill(path=file, content_type=MIME[file.suffix])

    page.route("**/*", serve)
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    page.goto(ROOT)
    find = page.locator
    result = find("#verdict")
    expect(result).to_have_text("한 번에 됨")
    assert page.evaluate("[document.documentElement.scrollWidth,document.documentElement.scrollHeight]") == [w, h]
    canvas = find("#world")
    context = "2d" if fallback else "webgl2"
    assert canvas.evaluate("(node, kind) => !!node.getContext(kind)", context)
    start = canvas.screenshot()
    assert len(start) > 6000
    page.click("#top")
    assert canvas.screenshot() != start
    page.click("#driver")
    assert canvas.screenshot() != start
    page.click("#fit")
    page.click("#in")
    assert canvas.screenshot() != start
    page.click("#fit")
    if mobile:
        page.tap("#open-car")
        page.select_option("#car", index=2)
        page.tap("#close-car")
        page.tap("#open-place")
        page.select_option("#place", index=1)
        page.tap("#close-place")
        expect(result).to_have_text("안 됨")
        box = find("#up").bounding_box()
        touch = page.context.new_cdp_session(page)
        touch.send("Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [
            {"x": box["x"] + 8, "y": box["y"] + 8}]})
        page.wait_for_timeout(300)
        touch.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
        expect(result).to_have_text("충돌")
        page.tap("#restart")
    elif fallback:
        page.click("#play")
        expect(find("#percent")).not_to_have_text("0%")
        page.click("#play")
        assert canvas.screenshot() != start
    else:
        page.keyboard.down("ArrowUp")
        page.wait_for_timeout(250)
        page.keyboard.up("ArrowUp")
        expect(result).to_have_text("직접 운전")
        page.click("#restart")
        page.click("#pin")
        for index in range(6):
            page.select_option("#car", index=index)
            expect(find("#comparison")).to_contain_text("cm")
        page.select_option("#car", index=1)
        page.fill("#height", "180")
        page.press("#height", "Tab")
        page.select_option("#place", index=1)
        expect(result).to_have_text("안 됨")
        expect(find("#reason")).to_contain_text("25 cm")
        page.click("#unpin")
        page.click("#example")
        expect(result).to_have_text("꺾어서 됨 (3번)")
        page.select_option("#mode", index=1)
        expect(result).to_have_text("안 됨")
        page.select_option("#mode", index=2)
        page.click("#play")
        expect(find("#badge")).to_contain_text("후진", timeout=13000)
        expect(find("#percent")).to_have_text("100%", timeout=13000)
        page.click("#restart")
        page.click("#edit")
        page.click("#pillar")
        page.fill("#bx", "-600")
        page.press("#bx", "Tab")
        page.fill("#by", "-415")
        page.press("#by", "Tab")
        page.fill("#bw", "72")
        page.press("#bw", "Tab")
        page.click("#finish")
        expect(result).to_have_text("안 됨")
        with tempfile.TemporaryDirectory() as directory:
            with page.expect_download() as download:
                page.click("#export")
            path = Path(directory) / "place.json"
            download.value.save_as(path)
            assert json.loads(path.read_text())["blocks"][-1]["w"] == 0.72
            page.select_option("#place", index=3)
            page.set_input_files("#file", path)
            expect(find("#count")).to_have_text("10개")
            path.write_text('{"width":1e999}')
            page.set_input_files("#file", path)
            expect(find("#toast")).to_contain_text("형식")
            expect(find("#count")).to_have_text("10개")
        page.click("#edit")
        page.select_option("#block", index=9)
        page.click("#delete")
        page.click("#done")
        expect(result).to_have_text("꺾어서 됨 (3번)")
    assert not errors, errors
    print(f"{w}x{h} {context} passed")
    page.close()


with sync_playwright() as runtime:
    for disable in [False, True]:
        flags = ["--disable-webgl"] if disable else ["--enable-unsafe-swiftshader"]
        chromium = runtime.chromium.launch(args=flags, executable_path=os.getenv("PARK_FIT_CHROMIUM"))
        exercise(chromium, fallback=disable)
        if not disable:
            exercise(chromium, mobile=True)
        chromium.close()
