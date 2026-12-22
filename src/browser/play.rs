use super::*;
use crate::game::*;

#[derive(Default, Serialize, Deserialize)]
struct Progress {
    attempts: u32,
    best: Option<Record>,
}
fn key(id: &str, i: usize) -> String {
    format!("park-fit.02.{id}.{i}")
}
fn load(id: &str, i: usize) -> Progress {
    window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(&key(id, i)).ok().flatten())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
fn stars(r: Record) -> String {
    let n = r.stars() as usize;
    format!("{}{}", "★".repeat(n), "☆".repeat(3 - n))
}
fn seconds(r: Record) -> String {
    format!("{:04.1}", f64::from(r.millis) / 1000.)
}
fn attr(id: &str, name: &str, value: &str) {
    let _ = el(id).set_attribute(name, value);
}
pub struct Game {
    cars: Vec<Car>,
    car: usize,
    stage: usize,
    progress: Progress,
    pub run: Run,
    pub wheel: f64,
}
impl Game {
    pub fn open(hash: &str) -> Self {
        let cars = roster();
        let shared = decode(hash, &cars);
        let (car, stage) = shared.map(|(c, s, _, _)| (c, s)).unwrap_or_default();
        let labels: Vec<_> = cars
            .iter()
            .map(|c| format!("{} {}", c.brand, c.name))
            .collect();
        options(
            "model",
            &labels.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let labels: Vec<_> = STAGES
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{:02}  {}", i + 1, s.name))
            .collect();
        options(
            "stage",
            &labels.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        el("tiles").set_text_content(None);
        for (i, stage) in STAGES.iter().enumerate() {
            let button = doc().create_element("button").unwrap();
            button.set_id(&format!("tile-{i}"));
            button.set_attribute("title", stage.name).unwrap();
            el("tiles").append_child(&button).unwrap();
        }
        let run = Run::new(stage, cars[car].vehicle());
        let mut g = Self {
            cars,
            stage,
            car,
            run,
            wheel: 0.,
            progress: Progress::default(),
        };
        g.reset();
        if let Some((_, _, tries, r)) = shared {
            text(
                "challenge",
                &format!("공유 기록  ·  {tries}번째  {}  {}초", stars(r), seconds(r)),
            );
            el("challenge").set_hidden(false);
        }
        g
    }
    fn save(&self) {
        let data = serde_json::to_string(&self.progress).unwrap();
        let saved = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| {
                s.set_item(&key(&self.cars[self.car].id, self.stage), &data)
                    .ok()
            })
            .is_some();
        if !saved {
            text("local", "저장소를 사용할 수 없어 기록이 저장되지 않습니다.");
        }
    }
    fn reset(&mut self) {
        modal("result").close();
        el("challenge").set_hidden(true);
        self.wheel = 0.;
        let c = &self.cars[self.car];
        self.run = Run::new(self.stage, c.vehicle());
        self.progress = load(&c.id, self.stage);
        let p = &self.run.place;
        select("model").set_selected_index(self.car as i32);
        select("stage").set_selected_index(self.stage as i32);
        text("level", &format!("STAGE  {:02} / 12", self.stage + 1));
        text(
            "limits",
            &format!(
                "폭 {:.2}  ×  길이 {:.2}  ·  높이 {:.2} m",
                p.width, p.depth, p.height
            ),
        );
        let market = if c.market == "domestic" {
            "국산"
        } else {
            "수입"
        };
        match &c.listing {
            Listing::Ranked {
                rank,
                count,
                sales_url,
                ..
            } => {
                text("market", &format!("{market}  ·  {count}대"));
                text("rank", &format!("2026년 1~11월 판매 {rank}위 · 출처"));
                attr("rank", "href", sales_url);
            }
            Listing::Special { .. } => {
                text("market", market);
                text("rank", "선생님 추천");
                let _ = el("rank").remove_attribute("href");
            }
        }
        attr("spec", "href", &c.spec_url);
        attr("turn-spec", "href", &c.radius_url);
        el("turn-spec").set_hidden(c.spec_url == c.radius_url);
        text(
            "dimensions",
            &format!(
                "{}\n{} × {} × {} mm\n축거 {} mm  ·  회전 반경 {} m",
                c.trim, c.length_mm, c.width_mm, c.height_mm, c.wheelbase_mm, self.run.v.radius
            ),
        );
        let mut sum = 0;
        for i in 0..STAGES.len() {
            let id = format!("tile-{i}");
            let best = load(&c.id, i).best;
            sum += best.map_or(0, Record::stars);
            text(
                &id,
                &format!("{:02}\n{}", i + 1, best.map_or_else(|| "☆☆☆".into(), stars)),
            );
            active(&id, i == self.stage);
            if best.is_some() && i != self.stage {
                el(&id).set_class_name("cleared");
            }
        }
        text("total", &format!("★  {sum} / 36"));
        text(
            "best",
            &self.progress.best.map_or_else(
                || "아직 완료 기록이 없어요".into(),
                |r| format!("최고 기록   {}   {}초", stars(r), seconds(r)),
            ),
        );
        el("best").set_class_name(if self.progress.best.is_some() {
            "won"
        } else {
            ""
        });
        self.hud(0);
    }
    pub fn action(&mut self, id: &str) -> bool {
        match id {
            "stage" | "model" => {
                self.stage = select("stage").selected_index() as usize;
                self.car = select("model").selected_index() as usize;
                let _ = el(id).blur();
            }
            "retry" | "again" => {}
            "next" => self.stage = (self.stage + 1) % STAGES.len(),
            "share" | "png" => {
                if let Some(r) = self.run.result {
                    if id == "png" {
                        let _ = self.card(r);
                    } else {
                        let loc = window().location().href().unwrap_or_default();
                        let hash =
                            r.hash(&self.cars[self.car].id, self.stage, self.progress.attempts);
                        input("link")
                            .set_value(&format!("{}{hash}", loc.split('#').next().unwrap()));
                        el("link").set_hidden(false);
                        input("link").select();
                    }
                }
                return false;
            }
            _ => {
                if let Some(i) = id
                    .strip_prefix("tile-")
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|i| *i < STAGES.len())
                {
                    self.stage = i;
                } else {
                    return false;
                }
            }
        }
        self.reset();
        true
    }
    fn hud(&self, dir: i8) {
        let r = &self.run;
        let stats = r.stats;
        text(
            "attempt",
            &self
                .progress
                .attempts
                .saturating_add(u32::from(!r.started()))
                .to_string(),
        );
        text("timer", &seconds(stats));
        text("changes", &stats.changes.to_string());
        text("hits", &stats.contacts.to_string());
        for (id, d) in [("go", 1), ("back", -1)] {
            el(id).set_class_name(if d == dir { "held" } else { "" });
        }
        let lock = (100. * r.frame.steering / r.v.max_steer()).round() as i32;
        attr("steer", "data-lock", &lock.to_string());
        let _ = doc()
            .get_element_by_id("rim")
            .unwrap()
            .set_attribute("transform", &format!("rotate({} 12 12)", -lock));
        let cue = if !r.fits() {
            "차량 제원 초과 · 다른 차를 선택하세요".into()
        } else if !r.frame.gap.clear() {
            "접촉!  반대 방향으로 이동하세요".into()
        } else if r.parked() {
            "지금 멈추세요 · 페달 놓기".into()
        } else if !r.started() {
            match r.place.kind {
                Kind::Parallel => "후진으로 민트색 칸에 평행 주차",
                Kind::Pallet => "민트색 칸 안에 똑바로 멈추세요",
                _ => "왼쪽으로 돌아 민트색 칸에 멈추세요",
            }
            .into()
        } else {
            let gear = match dir {
                1 => "D  전진",
                -1 => "R  후진",
                _ => "정지",
            };
            format!(
                "{gear}   ·   중심 거리 {:.2} m   ·   각도 {:.1}°",
                f64::from(stats.offset_mm) / 1000.,
                f64::from(stats.angle_tenths) / 10.
            )
        };
        el("cue").set_class_name(if r.fits() && r.frame.gap.clear() {
            "game-only"
        } else {
            "game-only danger"
        });
        text("cue", &cue);
    }
    pub fn tick(&mut self, dt: f64, keys: [bool; 4], dirty: bool) -> bool {
        let [l, r, b, f] = keys.map(i8::from);
        let dir = f - b;
        let lock = if l == r { self.wheel } else { f64::from(l - r) };
        let redraw = dirty || dir != 0 || self.run.frame.steering != lock * self.run.v.max_steer();
        if self.run.result.is_none() && (redraw || self.run.started()) {
            let started = self.run.started();
            let before = self.run.stats.millis / 100;
            self.run.tick(dt, dir, lock);
            if !started && self.run.started() {
                self.progress.attempts = self.progress.attempts.saturating_add(1);
                self.save();
            }
            if redraw || before != self.run.stats.millis / 100 {
                self.hud(dir);
            }
            if let Some(r) = self.run.result {
                if self.progress.best.is_none_or(|old| r.better_than(old)) {
                    self.progress.best = Some(r);
                    self.save();
                }
                text("stars", &stars(r));
                text("detail", &self.lines(r).join("\n"));
                el("link").set_hidden(true);
                let _ = modal("result").show_modal();
            }
        }
        redraw
    }
    fn lines(&self, r: Record) -> [String; 3] {
        let c = &self.cars[self.car];
        [
            format!("{} {}  ·  {}", c.brand, c.name, STAGES[self.stage].name),
            format!(
                "{}번째 시도  ·  {}초  ·  방향 전환 {}회",
                self.progress.attempts,
                seconds(r),
                r.changes
            ),
            format!(
                "접촉 {}회  ·  중심 {:.1} cm  ·  각도 {:.1}°",
                r.contacts,
                f64::from(r.offset_mm) / 10.,
                f64::from(r.angle_tenths) / 10.
            ),
        ]
    }
    fn card(&self, r: Record) -> Result<(), JsValue> {
        let c: HtmlCanvasElement = doc().create_element("canvas")?.dyn_into()?;
        c.set_width(1080);
        c.set_height(640);
        let g: web_sys::CanvasRenderingContext2d = c.get_context("2d")?.unwrap().dyn_into()?;
        g.set_fill_style_str("#101824");
        g.fill_rect(0., 0., 1080., 640.);
        g.set_fill_style_str("#50e6c0");
        g.fill_rect(0., 0., 16., 640.);
        let draw = |s: &str, y, size, color: &str| {
            g.set_font(&format!("bold {size}px sans-serif"));
            g.set_fill_style_str(color);
            g.fill_text_with_max_width(s, 70., y, 940.)
        };
        draw(
            &format!("park-fit    /    STAGE {:02}", self.stage + 1),
            90.,
            36,
            "#50e6c0",
        )?;
        draw("내 차로 이 주차장 몇 번 만에?", 190., 66, "#ffffff")?;
        draw(&stars(r), 314., 100, "#ffcf63")?;
        for (i, s) in self.lines(r).iter().enumerate() {
            draw(s, 408. + i as f64 * 74., 40, "#e1e9f4")?;
        }
        let a: web_sys::HtmlAnchorElement = doc().create_element("a")?.dyn_into()?;
        a.set_href(&c.to_data_url()?);
        a.set_download("park-fit.png");
        a.click();
        Ok(())
    }
}

pub fn controls(app: &Shared) {
    for (id, k) in [("steer", 0), ("back", 2), ("go", 3)] {
        for name in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
        ] {
            let app = app.clone();
            listen(&el(id), name, move |e| {
                let ev: PointerEvent = e.unchecked_into();
                let pid = ev.pointer_id();
                let control = el(id);
                if name == "pointerdown" {
                    let _ = control.set_pointer_capture(pid);
                } else if name == "pointermove" && !control.has_pointer_capture(pid) {
                    return;
                }
                let down = matches!(name, "pointerdown" | "pointermove");
                let mut a = app.borrow_mut();
                if k == 0 {
                    if let Some(g) = &mut a.game {
                        let b = control.get_bounding_client_rect();
                        g.wheel = if down {
                            ((b.left() + b.width() / 2. - f64::from(ev.client_x()))
                                / (b.width() * 0.34))
                                .clamp(-1., 1.)
                        } else {
                            0.
                        };
                    }
                } else {
                    a.keys[k] = down;
                }
                a.dirty = true;
            });
        }
    }
}
