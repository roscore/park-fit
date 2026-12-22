use super::*;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{
    Event, EventTarget, HtmlCanvasElement, HtmlDialogElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, KeyboardEvent, PointerEvent, WheelEvent,
};

mod play;
mod render;

fn window() -> web_sys::Window {
    web_sys::window().unwrap()
}
fn doc() -> web_sys::Document {
    window().document().unwrap()
}
fn el(id: &str) -> HtmlElement {
    doc().get_element_by_id(id).unwrap().unchecked_into()
}
fn input(id: &str) -> HtmlInputElement {
    el(id).unchecked_into()
}
fn select(id: &str) -> HtmlSelectElement {
    el(id).unchecked_into()
}
fn modal(id: &str) -> HtmlDialogElement {
    el(id).unchecked_into()
}
fn text(id: &str, s: &str) {
    el(id).set_text_content(Some(s));
}
fn active(id: &str, on: bool) {
    el(id).set_class_name(if on { "active" } else { "" });
    let _ = el(id).set_attribute("aria-pressed", if on { "true" } else { "false" });
}
fn options(id: &str, values: &[&str]) {
    let s = select(id);
    s.set_length(0);
    for value in values {
        let option = doc().create_element("option").unwrap();
        option.set_text_content(Some(value));
        s.append_child(&option).unwrap();
    }
}
fn set(id: &str, val: f64) {
    input(id).set_value_as_number((val * 1000.).round() / 10.);
}
fn get(id: &str) -> f64 {
    input(id).value_as_number() / 100.
}
fn now() -> f64 {
    window().performance().unwrap().now()
}
fn listen(target: &EventTarget, name: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::<dyn FnMut(Event)>::new(f);
    target
        .add_event_listener_with_callback(name, cb.as_ref().unchecked_ref())
        .unwrap();
    cb.forget();
}
struct App {
    game: Option<play::Game>,
    canvas: HtmlCanvasElement,
    renderer: render::Renderer,
    v: Vehicle,
    class: usize,
    place: Place,
    mode: Mode,
    plan: Plan,
    pinned: Option<(usize, Vehicle)>,
    editing: Option<usize>,
    view: usize,
    az: f32,
    alt: f32,
    zoom: f32,
    drag: Option<(i32, i32)>,
    cursor: f64,
    playing: bool,
    last: f64,
    manual: Option<Vec<Frame>>,
    keys: [bool; 4],
    toast_until: f64,
    dirty: bool,
}
impl App {
    fn init() -> Self {
        let canvas = el("world").unchecked_into();
        let renderer = render::Renderer::new(&canvas);
        let v = Vehicle::preset(1);
        let place = Place::preset(Kind::Ramp);
        let plan = search(&place, v, Mode::Auto).unwrap();
        Self {
            game: None,
            canvas,
            renderer,
            v,
            class: 1,
            place,
            mode: Mode::Auto,
            plan,
            pinned: None,
            editing: None,
            view: 0,
            az: 0.46,
            alt: 0.91,
            zoom: 1.,
            drag: None,
            cursor: 0.,
            playing: false,
            last: now(),
            manual: None,
            keys: [false; 4],
            toast_until: 0.,
            dirty: true,
        }
    }
    fn frame(&self) -> Frame {
        self.manual
            .as_ref()
            .and_then(|path| path.last())
            .copied()
            .unwrap_or_else(|| self.plan.frames[self.cursor as usize])
    }
    fn toast(&mut self, msg: &str) {
        text("toast", msg);
        el("toast").set_hidden(false);
        self.toast_until = now() + 3000.;
    }
    fn recalc(&mut self) {
        if self.place.kind == Kind::Pallet {
            self.mode = Mode::Auto;
        }
        select("mode").set_disabled(self.place.kind == Kind::Pallet);
        select("mode").set_selected_index(self.mode as i32);
        self.plan = search(&self.place, self.v, self.mode).unwrap();
        self.reset();
        self.sync();
        self.compare();
    }
    fn reset(&mut self) {
        self.keys = [false; 4];
        self.playing = false;
        self.cursor = 0.;
        self.manual = None;
        self.dirty = true;
        self.report();
    }
    fn sync(&self) {
        let v = self.v;
        for (id, value) in [
            ("length", v.length),
            ("width", v.width),
            ("base", v.base),
            ("front", v.front),
            ("radius", v.radius),
            ("height", v.height),
            ("pw", self.place.width),
            ("pd", self.place.depth),
            ("ph", self.place.height),
        ] {
            set(id, value);
        }
        el("scene").set_class_name(if self.view == 0 { "" } else { "fixed" });
        let index = self.place.kind as usize;
        text("rear", &format!("{:.0} cm", 100. * v.rear()));
        text("count", &format!("{}개", self.place.blocks.len()));
        select("car").set_selected_index(self.class as i32);
        select("place").set_selected_index(index as i32);
        text("car-name", CLASSES[self.class]);
        text("place-name", PLACES[index]);
        for (id, i) in [("orbit", 0), ("top", 1), ("driver", 2)] {
            active(id, self.view == i);
        }
    }
    fn report(&self) {
        let manual = self.manual.is_some();
        let gap = if manual {
            self.frame().gap
        } else {
            self.plan.gap
        };
        let (object, remedy) = match gap.cause {
            Cause::Height => ("천장", "제한 높이가 더 높은 장소를 선택하세요."),
            Cause::Depth => ("앞뒤", "더 긴 주차 공간을 선택하세요."),
            Cause::Width => ("사이드미러 옆", "더 넓은 주차 공간을 선택하세요."),
            Cause::Obstacle(i, mirror) => {
                let name = if mirror {
                    "사이드미러 옆"
                } else if self.place.blocks[i].pillar {
                    "기둥 옆"
                } else {
                    "벽 옆"
                };
                (
                    name,
                    if self.mode == Mode::Direct {
                        "3점 전환 경로로 다시 확인하세요."
                    } else {
                        "장애물과의 간격을 넓혀 보세요."
                    },
                )
            }
            Cause::Route => ("회전 반경", "회전 반경이 작은 차량을 선택하세요."),
        };
        let ok = gap.clear();
        el("summary").set_class_name(if ok { "" } else { "fail" });
        let status = if manual {
            if ok { "직접 운전" } else { "충돌" }
        } else {
            &self.plan.verdict()
        };
        text("verdict", status);
        let cm = (gap.value.abs() * 1000.).round() / 10.;
        let reason = if gap.cause == Cause::Route {
            format!("필요한 뒷축 회전 반경 {cm} cm")
        } else if gap.value.abs() <= 1e-9 {
            format!("{object} 여유 0 cm · 접촉")
        } else if !ok {
            format!("{object} 공간 {cm} cm 부족")
        } else if manual {
            format!("{object} 여유 {cm} cm")
        } else {
            format!("{object} 최소 여유 {cm} cm")
        };
        text("reason", &reason);
        text(
            "remedy",
            if ok && !manual && self.plan.turns > 1 {
                "방향 전환 지점에서 멈춘 뒤 기어를 바꾸세요."
            } else if ok && gap.cause == Cause::Width {
                "주차선 중앙에 맞춰 양쪽 간격을 유지하세요."
            } else if ok && gap.cause == Cause::Height {
                "진입 전 루프 적재물을 제거하세요."
            } else if ok {
                "가장 좁은 구간에서 속도를 낮추세요."
            } else {
                remedy
            },
        );
    }
    fn compare(&self) {
        el("compare").set_hidden(self.pinned.is_none());
        active("pin", self.pinned.is_some());
        if let Some((id, v)) = self.pinned {
            let p = search(&self.place, v, self.mode).unwrap();
            let line = |label: &str, id: usize, plan: &Plan| {
                format!(
                    "{label}   {}   {:+.1} cm  ·  {}번{}",
                    CLASSES[id],
                    plan.gap.value * 100.,
                    plan.turns,
                    if plan.gap.clear() { "" } else { " · 안 됨" }
                )
            };
            text(
                "comparison",
                &format!(
                    "{}\n{}",
                    line("A", id, &p),
                    line("B", self.class, &self.plan)
                ),
            );
        }
    }
    fn show_editor(&mut self, index: usize) {
        let names: Vec<_> = self
            .place
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| {
                format!(
                    "{} {}  ·  ({:.0}, {:.0})",
                    if b.pillar { "기둥" } else { "벽" },
                    i + 1,
                    b.x * 100.,
                    b.y * 100.
                )
            })
            .collect();
        options(
            "block",
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let empty = names.is_empty();
        self.editing = if empty {
            None
        } else {
            Some(index.min(names.len() - 1))
        };
        select("block").set_hidden(empty);
        el("block-fields").set_hidden(empty);
        el("delete").set_hidden(empty);
        if let Some(i) = self.editing {
            select("block").set_selected_index(i as i32);
            let b = self.place.blocks[i];
            for (id, value) in [("bx", b.x), ("by", b.y), ("bw", b.w), ("bd", b.d)] {
                set(id, value);
            }
        }
        self.dirty = true;
    }
    fn change(&mut self, id: &str) {
        if self.game.is_some() {
            self.action(id);
            return;
        }
        match id {
            "car" => {
                self.class = select(id).selected_index() as usize;
                self.v = Vehicle::preset(self.class);
            }
            "place" => {
                self.place = Place::preset(KINDS[select(id).selected_index() as usize]);
                self.fit();
            }
            "mode" => {
                self.mode =
                    [Mode::Auto, Mode::Direct, Mode::Three][select(id).selected_index() as usize]
            }
            "block" => {
                self.show_editor(select(id).selected_index() as usize);
                return;
            }
            "bx" | "by" | "bw" | "bd" => {
                if let Some(i) = self.editing {
                    let b = Block::new(
                        self.place.blocks[i].pillar,
                        get("bx"),
                        get("by"),
                        get("bw"),
                        get("bd"),
                    );
                    if b.valid() {
                        self.place.blocks[i] = b;
                    } else {
                        let _ = window().alert_with_message(
                            "좌표는 ±2500 cm, 크기는 5~4000 cm 안에서 입력하세요.",
                        );
                    }
                    self.show_editor(i);
                }
            }
            "pw" | "pd" | "ph" => {
                let mut p = self.place.clone();
                p.resize(get("pw"), get("pd"));
                p.height = get("ph");
                if p.valid() {
                    self.place = p;
                } else {
                    self.toast("폭 150~700, 깊이 300~1200, 높이 100~600 cm 범위입니다.");
                }
            }
            "length" | "width" | "base" | "height" | "radius" | "front" => {
                let v = Vehicle {
                    length: get("length"),
                    width: get("width"),
                    base: get("base"),
                    height: get("height"),
                    radius: get("radius"),
                    front: get("front"),
                };
                if v.valid() {
                    self.v = v;
                } else {
                    self.toast("제원 범위와 축거·오버행 합계, 회전 반경을 확인하세요.");
                }
            }
            _ => return,
        }
        self.recalc();
    }
    fn fit(&mut self) {
        self.az = 0.46;
        self.alt = 0.91;
        self.zoom = 1.;
        self.view = 0;
    }
    fn open_challenge(&mut self) {
        let hash = window().location().hash().unwrap_or_default();
        if hash.starts_with("#game/") && game::decode(&hash, &game::roster()).is_some() {
            modal("editor").close();
            modal("guide").close();
            self.game = None;
            self.toggle(&hash);
        }
    }
    fn toggle(&mut self, hash: &str) {
        self.keys = [false; 4];
        self.drag = None;
        self.dirty = true;
        self.playing = false;
        if self.game.take().is_some() {
            text("toggle", "주차 게임");
            text("subtitle", "주차 시뮬레이터");
            doc().body().unwrap().set_class_name("");
        } else {
            text("toggle", "계산기로 돌아가기");
            text("subtitle", "내 차로 이 주차장 몇 번 만에?");
            doc().body().unwrap().set_class_name("gaming");
            self.game = Some(play::Game::open(hash));
        }
    }
    fn action(&mut self, id: &str) {
        if id == "toggle" {
            self.toggle("");
            return;
        }
        if let Some(g) = &mut self.game {
            if g.action(id) {
                self.keys = [false; 4];
                self.dirty = true;
            }
            return;
        }
        match id {
            "play" => {
                if self.manual.is_some() || self.cursor >= self.end() {
                    self.reset();
                }
                self.playing = !self.playing;
            }
            "restart" => self.reset(),
            "pin" | "unpin" => {
                self.pinned = if self.pinned.is_none() {
                    Some((self.class, self.v))
                } else {
                    None
                };
                self.compare();
            }
            "example" => {
                self.place = Place::example();
                self.mode = Mode::Auto;
                self.fit();
                self.recalc();
                self.toast("램프와 추가 기둥이 있는 예제를 불러왔습니다.");
            }
            "export" => {
                if export(&self.place).is_err() {
                    self.toast("장소 파일을 저장하지 못했습니다.");
                }
            }
            "help" => {
                self.playing = false;
                let _ = modal("guide").show_modal();
            }
            "dismiss" => modal("guide").close(),
            "open-car" => el("settings").set_class_name("car"),
            "open-place" => el("settings").set_class_name("place"),
            "close-car" | "close-place" | "settings" => el("settings").set_class_name(""),
            "edit" => {
                self.playing = false;
                el("settings").set_class_name("");
                self.show_editor(0);
                let _ = modal("editor").show_modal();
            }
            "wall" | "pillar" => {
                if self.place.blocks.len() < 48 {
                    let post = id == "pillar";
                    self.place.blocks.push(Block::new(
                        post,
                        0.,
                        0.,
                        if post { 0.5 } else { 2. },
                        if post { 0.5 } else { 0.25 },
                    ));
                    self.show_editor(self.place.blocks.len() - 1);
                    self.recalc();
                } else {
                    let _ = window().alert_with_message("장애물은 최대 48개입니다.");
                }
            }
            "delete" => {
                if let Some(i) = self.editing {
                    self.place.blocks.remove(i);
                    self.show_editor(i);
                    self.recalc();
                }
            }
            "done" | "finish" => modal("editor").close(),
            "orbit" => self.view = 0,
            "top" => self.view = 1,
            "driver" => self.view = 2,
            "in" => self.zoom = (self.zoom * 1.18).min(3.),
            "out" => self.zoom = (self.zoom / 1.18).max(0.4),
            "fit" => self.fit(),
            _ => return,
        }
        self.sync();
        self.dirty = true;
    }
    fn end(&self) -> f64 {
        (self.plan.frames.len() - 1) as f64
    }
    fn key(&mut self, k: usize, down: bool) {
        self.keys[k] = down;
        if self.game.is_some() {
            self.dirty = true;
            return;
        }
        if down {
            self.playing = false;
            if self.manual.is_none() {
                self.manual = Some(vec![self.frame()]);
            }
            self.report();
        }
        self.dirty = true;
    }
    fn tick(&mut self) {
        let t = now();
        let dt = ((t - self.last) / 1000.).clamp(0., 0.08);
        self.last = t;
        if self.toast_until > 0. && t > self.toast_until {
            el("toast").set_hidden(true);
            self.toast_until = 0.;
        }
        if let Some(g) = &mut self.game {
            if g.tick(dt, self.keys, self.dirty) {
                self.renderer.draw(self);
            }
            self.dirty = false;
            return;
        }
        if self.playing {
            self.cursor = (self.cursor + dt * 52.).min(self.end());
            if self.cursor >= self.end() {
                self.playing = false;
            }
            self.dirty = true;
        }
        if self.manual.is_some() && self.keys.iter().any(|k| *k) {
            let [l, r, b, f] = self.keys.map(|k| if k { 1. } else { 0. });
            let steering = self.v.max_steer() * (l - r);
            let distance = (f - b) * dt * 2.2;
            let mut pose = self.frame().pose;
            let steps = ((distance.abs() / 0.035).ceil() as usize).max(1);
            for _ in 0..steps {
                pose = pose.drive(self.v, steering, distance / steps as f64);
                let gap = self.place.check(self.v, pose);
                let frame = Frame {
                    pose,
                    gap,
                    reverse: distance < 0.,
                    steering,
                };
                if let Some(path) = &mut self.manual {
                    if distance != 0. {
                        path.push(frame);
                    } else {
                        *path.last_mut().unwrap() = frame;
                    }
                    if path.len() > 1200 {
                        path.drain(..300);
                    }
                }
            }
            self.report();
            self.dirty = true;
        }
        if self.dirty {
            let fraction = self.cursor / self.end().max(1.);
            input("progress").set_value_as_number(fraction * 1000.);
            text("percent", &format!("{:.0}%", fraction * 100.));
            el("play").set_class_name(if self.playing { "playing" } else { "" });
            let label = if self.playing {
                "일시 정지"
            } else {
                "자동 주행"
            };
            text("play-text", label);
            let _ = el("play").set_attribute("aria-label", label);
            el("play").set_title(label);
            let f = self.frame();
            el("badge").set_hidden(!self.playing && self.manual.is_none() && self.cursor == 0.);
            text(
                "badge",
                if !f.gap.clear() {
                    "충돌"
                } else if f.reverse {
                    "R  ·  후진"
                } else {
                    "D  ·  전진"
                },
            );
            for (id, on) in DIRECTIONS.iter().zip(self.keys) {
                el(id).set_class_name(if on { "held" } else { "" });
            }
            self.renderer.draw(self);
            self.dirty = false;
        }
    }
}
const DIRECTIONS: [&str; 4] = ["left", "right", "down", "up"];
fn export(place: &Place) -> Result<(), JsValue> {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(
        &serde_json::to_string_pretty(place).unwrap(),
    ));
    let props = web_sys::BlobPropertyBag::new();
    props.set_type("application/json");
    let file = web_sys::Blob::new_with_str_sequence_and_options(&parts, &props)?;
    let url = web_sys::Url::create_object_url_with_blob(&file)?;
    let a: web_sys::HtmlAnchorElement = doc().create_element("a")?.dyn_into()?;
    a.set_href(&url);
    a.set_download("park-fit.json");
    a.click();
    web_sys::Url::revoke_object_url(&url)
}
type Shared = Rc<RefCell<App>>;
fn read_file(app: Shared) {
    let chooser = input("file");
    let Some(file) = chooser.files().and_then(|list| list.get(0)) else {
        return;
    };
    chooser.set_value("");
    if file.size() > 32768. {
        app.borrow_mut()
            .toast("32 KB 이하의 장소 파일을 선택하세요.");
        return;
    }
    let reader = web_sys::FileReader::new().unwrap();
    let r = reader.clone();
    let cb = Closure::once_into_js(move || {
        let data = r
            .result()
            .ok()
            .and_then(|s| s.as_string())
            .unwrap_or_default();
        let mut a = app.borrow_mut();
        if let Some(p) = Place::parse(&data) {
            a.place = p;
            a.fit();
            a.recalc();
            a.toast("장소 파일을 불러왔습니다.");
        } else {
            a.toast("장소 파일의 형식과 치수를 확인하세요.");
        }
    });
    reader.set_onloadend(Some(cb.unchecked_ref()));
    let _ = reader.read_as_text(&file);
}
fn id_of(event: &Event) -> String {
    event
        .target()
        .and_then(|o| o.dyn_into::<web_sys::Element>().ok())
        .map(|e| e.id())
        .unwrap_or_default()
}

fn events(app: &Shared) {
    let a = app.clone();
    listen(&doc(), "click", move |e| {
        let Some(t) = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let id = t.closest("button").ok().flatten().unwrap_or(t).id();
        if matches!(id.as_str(), "stage" | "model") {
            return;
        }
        if id == "import" {
            input("file").click();
        } else if let Ok(mut state) = a.try_borrow_mut() {
            state.action(&id);
        }
    });
    let a = app.clone();
    listen(&doc(), "change", move |e| {
        let id = id_of(&e);
        if id == "file" {
            read_file(a.clone());
        } else {
            a.borrow_mut().change(&id);
        }
    });
    let a = app.clone();
    listen(&el("progress"), "input", move |_| {
        let mut s = a.borrow_mut();
        let fraction = input("progress").value_as_number() / 1000.;
        s.reset();
        s.cursor = fraction * s.end();
        s.dirty = true;
    });
    let a = app.clone();
    listen(&el("editor"), "close", move |_| {
        let mut s = a.borrow_mut();
        s.editing = None;
        s.dirty = true;
    });
    for name in ["keydown", "keyup"] {
        let a = app.clone();
        listen(&doc(), name, move |e| {
            let event: KeyboardEvent = e.unchecked_into();
            let down = name == "keydown";
            if down
                && (modal("result").open()
                    || modal("editor").open()
                    || modal("guide").open()
                    || doc()
                        .active_element()
                        .is_some_and(|e| matches!(e.tag_name().as_str(), "INPUT" | "SELECT")))
            {
                return;
            }
            let k = match event.code().as_str() {
                "ArrowLeft" | "KeyA" => 0,
                "ArrowRight" | "KeyD" => 1,
                "ArrowDown" | "KeyS" => 2,
                "ArrowUp" | "KeyW" => 3,
                _ => return,
            };
            if down {
                event.prevent_default();
            }
            if !event.repeat() {
                a.borrow_mut().key(k, down);
            }
        });
    }
    for (i, id) in DIRECTIONS.iter().enumerate() {
        for name in [
            "pointerdown",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ] {
            let a = app.clone();
            listen(&el(id), name, move |e| {
                let event: PointerEvent = e.unchecked_into();
                if name == "pointerdown" {
                    let _ = el(id).set_pointer_capture(event.pointer_id());
                }
                a.borrow_mut().key(i, name == "pointerdown");
            });
        }
    }
    for name in [
        "pointerdown",
        "pointerup",
        "pointercancel",
        "pointermove",
        "lostpointercapture",
    ] {
        let a = app.clone();
        listen(&el("world"), name, move |e| {
            let event: PointerEvent = e.unchecked_into();
            let mut s = a.borrow_mut();
            if s.game.is_some() {
                return;
            }
            let pos = (event.client_x(), event.client_y());
            match name {
                "pointerdown" => {
                    let _ = s.canvas.set_pointer_capture(event.pointer_id());
                    s.drag = Some(pos);
                }
                "pointermove" => {
                    if let Some((x, y)) = s.drag {
                        if s.view == 0 {
                            s.az -= (pos.0 - x) as f32 * 0.009;
                            s.alt = (s.alt + (pos.1 - y) as f32 * 0.007).clamp(0.2, 1.55);
                            s.dirty = true;
                        }
                        s.drag = Some(pos);
                    }
                }
                _ => s.drag = None,
            }
        });
    }
    let a = app.clone();
    listen(&el("world"), "wheel", move |e| {
        let wheel: WheelEvent = e.unchecked_into();
        wheel.prevent_default();
        let mut s = a.borrow_mut();
        if s.game.is_some() {
            return;
        }
        s.zoom = (s.zoom * (-wheel.delta_y() as f32 * 0.001).exp()).clamp(0.4, 3.);
        s.dirty = true;
    });
    let a = app.clone();
    listen(&window(), "resize", move |_| a.borrow_mut().dirty = true);
    let a = app.clone();
    listen(&window(), "blur", move |_| {
        if let Ok(mut s) = a.try_borrow_mut() {
            if let Some(g) = &mut s.game {
                g.wheel = 0.;
            }
            s.keys = [false; 4];
            s.drag = None;
            s.dirty = true;
        }
    });
}
#[wasm_bindgen(start)]
pub fn start() {
    options("car", &CLASSES);
    options("place", &PLACES);
    let mut app = App::init();
    app.sync();
    app.report();
    app.open_challenge();
    app.tick();
    let state = Rc::new(RefCell::new(app));
    events(&state);
    play::controls(&state);
    let a = state.clone();
    listen(&window(), "hashchange", move |_| {
        a.borrow_mut().open_challenge()
    });
    let a = state.clone();
    listen(&el("result"), "cancel", move |e| {
        e.prevent_default();
        a.borrow_mut().action("again");
    });
    let callback = Closure::<dyn FnMut()>::new(move || state.borrow_mut().tick());
    window()
        .set_interval_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            16,
        )
        .unwrap();
    callback.forget();
}
