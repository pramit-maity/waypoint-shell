use browser_shell::{
    Result,
    nav::*,
    net::{Client, Source, Workers},
    page::{Page, guarded},
};
use eframe::egui::{self, *};
use std::{collections::HashMap, sync::mpsc, time::Duration};
use url::Url;

type ResponseMsg = (Ticket, Result<Source>);
#[derive(Default)]
struct Surface {
    page: Option<Page>,
    image: Option<TextureHandle>,
    error: Option<String>,
    draft: String,
    hover: Option<[f32; 2]>,
}
#[derive(Copy, Clone, PartialEq)]
enum Panel {
    Bookmarks,
    History,
    Downloads,
    Settings,
}
struct Browser {
    profile: crate::profile::Profile,
    panel: Option<Panel>,
    fonts: Option<browser_text::FontBook>,
    captions: HashMap<TabId, (String, TextureHandle)>,
    download_url: String,
    download: Option<mpsc::Receiver<Result<String>>>,
    completed: Vec<String>,
    session: Session,
    views: HashMap<TabId, Surface>,
    client: Client,
    workers: Workers,
    tx: mpsc::Sender<ResponseMsg>,
    rx: mpsc::Receiver<ResponseMsg>,
    size: [u32; 2],
    dpi: f32,
    focus: bool,
    ctx: Context,
}
const INK: Color32 = Color32::from_rgb(27, 48, 56);
const ACTIVE: Color32 = Color32::from_rgb(239, 244, 243);
const ACCENT: Color32 = Color32::from_rgb(12, 116, 100);
const MUTED: Color32 = Color32::from_rgb(92, 111, 117);
fn home() -> Url {
    Url::parse(HOME).unwrap()
}
fn shorten(s: &str, n: usize) -> String {
    let mut chars = s.chars();
    let mut out = chars.by_ref().take(n).collect::<String>();
    if chars.next().is_some() {
        out.push('…');
    }
    out
}
impl Browser {
    fn new(ctx: &Context, url: Url, private: bool) -> Self {
        let mut visuals = Visuals::light();
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(225, 235, 232);
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(225, 235, 232);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(205, 229, 222);
        visuals.selection.bg_fill = Color32::from_rgb(170, 222, 204);
        ctx.set_visuals(visuals);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let (tx, rx) = mpsc::channel();
        let profile = crate::profile::Profile::new(private);
        let mut client = Client::default();
        client.javascript = profile.state.scripts;
        let mut b = Self {
            fonts: browser_shell::bridge::fonts().ok(),
            captions: HashMap::new(),
            panel: None,
            profile,
            download_url: String::new(),
            download: None,
            completed: vec![],
            session: Session::default(),
            views: HashMap::new(),
            client,
            workers: Workers::new(3),
            tx,
            rx,
            size: [1080, 610],
            dpi: 1.,
            focus: false,
            ctx: ctx.clone(),
        };
        b.open(url, true);
        b
    }
    fn id(&self) -> TabId {
        self.session.active().unwrap()
    }
    fn current(&self) -> &Tab {
        self.session.tab(self.id()).unwrap()
    }
    fn tab(&mut self) -> &mut Tab {
        self.session.tab_mut(self.id()).unwrap()
    }
    fn view(&mut self) -> &mut Surface {
        self.views.get_mut(&self.id()).unwrap()
    }
    fn open(&mut self, url: Url, focus: bool) {
        match self.session.new_tab(focus) {
            Ok(id) => {
                self.views.insert(id, Surface::default());
                self.visit(id, url);
            }
            Err(e) => self.view().error = Some(e),
        }
    }
    fn visit(&mut self, id: TabId, u: Url) {
        match self.session.tab_mut(id).unwrap().visit(u) {
            Ok(t) => self.issue(t),
            Err(e) => self.views.get_mut(&id).unwrap().error = Some(e),
        }
    }
    fn issue(&mut self, t: Ticket) {
        let id = t.tab;
        let v = self.views.get_mut(&id).unwrap();
        v.error = None;
        v.draft = t.url.to_string();
        let tab = self.session.tab_mut(id).unwrap();
        if let Some(p) = v.page.as_mut() {
            tab.save_scroll(p.offset());
            if tab.fragment_only(&t) {
                if let Err(e) = tab.commit(&t, t.url.clone(), p.title.clone()) {
                    v.error = Some(e);
                    return;
                }
                p.position(
                    t.url.clone(),
                    (!t.is_visit()).then(|| tab.current().unwrap().scroll),
                );
                self.ctx.request_repaint();
                return;
            }
        }
        let (client, tx, ctx) = (self.client.clone(), self.tx.clone(), self.ctx.clone());
        if let Err(e) = self.workers.submit(move || {
            let result = guarded(|| client.load(&t));
            if !t.cancelled() {
                let _ = tx.send((t, result));
                ctx.request_repaint();
            }
        }) {
            tab.stop();
            v.error = Some(e);
        }
    }
    fn arrive(&mut self, t: Ticket, result: Result<Source>) {
        let Some(tab) = self.session.tab_mut(t.tab) else {
            return;
        };
        if !tab.accepts(&t) {
            return;
        }
        let v = self.views.get_mut(&t.tab).unwrap();
        let result = result.and_then(|source| {
            let mut page = Page::new(
                source,
                self.client.clone(),
                self.size,
                (tab.zoom * self.dpi).clamp(0.25, 6.),
            )?;
            if let Some(old) = &v.page {
                tab.save_scroll(old.offset())
            }
            tab.commit(&t, page.url.clone(), page.title.clone())?;
            if !t.is_visit() {
                page.position(page.url.clone(), Some(tab.current().unwrap().scroll));
            }
            self.profile.record(&page.url, &page.title, false);
            v.draft = page.url.to_string();
            v.image = None;
            v.page = Some(page);
            v.hover = None;
            v.error = None;
            Ok(())
        });
        if let Err(e) = result {
            tab.stop();
            v.error = Some(e);
        }
    }
    fn stop(&mut self) {
        self.tab().stop();
        let url = self
            .current()
            .current()
            .map(|e| e.url.to_string())
            .unwrap_or_default();
        let v = self.view();
        v.draft = url;
        v.error = None;
        if let Some(p) = &v.page {
            p.stats.stop();
        }
    }
    fn go(&mut self, n: isize) {
        if let Some(t) = self.tab().go(n) {
            self.issue(t);
        }
    }
    fn reload(&mut self) {
        if self.view().error.is_some() || self.current().current().is_none() {
            self.submit();
        } else if let Some(t) = self.tab().reload() {
            self.issue(t);
        }
    }
    fn submit(&mut self) {
        let value = self.view().draft.clone();
        match address(&value) {
            Ok(u) => self.visit(self.id(), u),
            Err(e) => self.view().error = Some(e),
        }
    }
    fn close(&mut self, id: TabId) {
        self.views.remove(&id);
        self.session.close(id);
        self.captions.remove(&id);
        if self.session.active().is_none() {
            self.open(home(), true);
        }
    }
    fn reopen(&mut self) {
        if let Some(id) = self.session.reopen() {
            self.views.insert(id, Surface::default());
            self.reload_restored();
        }
    }
    fn reload_restored(&mut self) {
        if let Some(t) = self.tab().reload() {
            self.issue(t);
        }
    }
    fn zoom(&mut self, by: f32) {
        let tab = self.tab();
        tab.zoom = if by == 0. {
            1.
        } else {
            ((tab.zoom * 10.).round() + by).clamp(5., 30.) / 10.
        };
    }
    fn shortcuts(&mut self, ctx: &Context) {
        let keys = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        for (k, m) in keys {
            if m.command {
                match k {
                    Key::L => self.focus = true,
                    Key::D => self.bookmark(),
                    Key::H => self.panel = Some(Panel::History),
                    Key::J => self.show_downloads(),
                    Key::N if m.shift => self.private_window(),
                    Key::T if m.shift => self.reopen(),
                    Key::T => {
                        self.open(home(), true);
                        self.focus = true;
                    }
                    Key::W => self.close(self.id()),
                    Key::R => self.reload(),
                    Key::Tab => {
                        let count = self.session.tabs().len();
                        let step = if m.shift { count - 1 } else { 1 };
                        let next = (self
                            .session
                            .tabs()
                            .iter()
                            .position(|t| t.id() == self.id())
                            .unwrap()
                            + step)
                            % count;
                        self.session.select(self.session.tabs()[next].id());
                    }
                    Key::Plus | Key::Equals => self.zoom(1.),
                    Key::Minus => self.zoom(-1.),
                    Key::Num0 => self.zoom(0.),
                    _ => {}
                }
            } else if m.alt {
                match k {
                    Key::ArrowLeft => self.go(-1),
                    Key::ArrowRight => self.go(1),
                    Key::Home => self.visit(self.id(), home()),
                    _ => {}
                }
            } else if k == Key::Escape {
                if self.current().pending().is_some() {
                    self.stop()
                } else {
                    let s = self
                        .current()
                        .current()
                        .map(|e| e.url.to_string())
                        .unwrap_or_default();
                    self.view().draft = s;
                    self.view().error = None;
                }
            } else if k == Key::F5 {
                self.reload()
            } else if !ctx.wants_keyboard_input() {
                let h = match k {
                    Key::PageDown | Key::Space => 0.88,
                    Key::PageUp => -0.88,
                    Key::End => 1e7,
                    Key::Home => -1e7,
                    Key::ArrowDown => 0.07,
                    Key::ArrowUp => -0.07,
                    _ => 0.,
                };
                if h != 0.
                    && let Some(p) = &mut self.view().page
                {
                    p.scroll(0., h * (p.size()[1] as f64 / p.scale() as f64));
                }
            }
        }
        if ctx.input(|i| i.pointer.button_clicked(PointerButton::Extra1)) {
            self.go(-1)
        }
        if ctx.input(|i| i.pointer.button_clicked(PointerButton::Extra2)) {
            self.go(1)
        }
    }

    fn tabs(&mut self, ctx: &Context) {
        TopBottomPanel::top("tabs")
            .frame(Frame::NONE.fill(INK).inner_margin(Margin {
                left: 12,
                right: 12,
                top: 7,
                bottom: 0,
            }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    ui.spacing_mut().interact_size.y = 36.;
                    let (r, _) = ui.allocate_exact_size(vec2(30., 34.), Sense::hover());
                    let c = r.center();
                    let mint = Color32::from_rgb(143, 231, 203);
                    ui.painter()
                        .circle_stroke(c, 10., Stroke::new(1.6_f32, mint));
                    ui.painter().add(Shape::convex_polygon(
                        vec![
                            c + vec2(-5., 5.),
                            c + vec2(-1.5, -2.),
                            c + vec2(5., -5.),
                            c + vec2(2., 1.5),
                        ],
                        mint,
                        Stroke::NONE,
                    ));
                    let width = ((ui.available_width() - 45.) / self.session.tabs().len() as f32
                        - 4.)
                        .clamp(86., 222.);
                    let mut pick = None;
                    let mut close = None;
                    ScrollArea::horizontal()
                        .max_height(36.)
                        .max_width((ui.available_width() - 40.).max(100.))
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.set_height(36.);
                                for tab in self.session.tabs() {
                                    let active = tab.id() == self.id();
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(width, 36.), Sense::hover());
                                    let a = ui.interact(
                                        Rect::from_min_max(r.min, r.max - vec2(27., 0.)),
                                        Id::new(("pick", tab.id())),
                                        Sense::click(),
                                    );
                                    let x = ui.interact(
                                        Rect::from_min_size(
                                            r.right_center() + vec2(-26., -12.),
                                            vec2(23., 24.),
                                        ),
                                        Id::new(("close", tab.id())),
                                        Sense::click(),
                                    );
                                    let fill = if active {
                                        ACTIVE
                                    } else if a.hovered() {
                                        Color32::from_rgb(55, 79, 86)
                                    } else {
                                        INK
                                    };
                                    ui.painter().rect_filled(
                                        r,
                                        CornerRadius {
                                            nw: 9,
                                            ne: 9,
                                            sw: 0,
                                            se: 0,
                                        },
                                        fill,
                                    );
                                    let fg = if active { INK } else { ACTIVE };
                                    ui.painter().circle_filled(
                                        r.left_center() + vec2(15., 0.),
                                        4.,
                                        if tab.pending().is_some() {
                                            Color32::from_rgb(237, 167, 49)
                                        } else if active {
                                            ACCENT
                                        } else {
                                            Color32::from_rgb(148, 208, 192)
                                        },
                                    );
                                    let title = tab
                                        .current()
                                        .map(|e| e.title.as_str())
                                        .unwrap_or("New tab");
                                    let painter = ui
                                        .painter()
                                        .with_clip_rect(a.rect.intersect(ui.clip_rect()));
                                    let origin = r.left_center() + vec2(27., 0.);
                                    if !self
                                        .captions
                                        .get(&tab.id())
                                        .is_some_and(|(s, _)| s == title)
                                        && let Some(fonts) = &self.fonts
                                        && let Ok((w, h, rgba)) =
                                            browser_shell::bridge::label(fonts, title)
                                    {
                                        let texture = ctx.load_texture(
                                            format!("title-{}", tab.id()),
                                            ColorImage::from_rgba_unmultiplied([w, h], &rgba),
                                            TextureOptions::LINEAR,
                                        );
                                        self.captions.insert(tab.id(), (title.to_owned(), texture));
                                    }
                                    if let Some((s, tex)) =
                                        self.captions.get(&tab.id()).filter(|(s, _)| s == title)
                                    {
                                        let _ = s;
                                        let size = tex.size_vec2() * 0.5;
                                        painter.image(
                                            tex.id(),
                                            Rect::from_min_size(
                                                origin - vec2(0., size.y / 2.),
                                                size,
                                            ),
                                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                            fg,
                                        );
                                    } else {
                                        painter.text(
                                            origin,
                                            Align2::LEFT_CENTER,
                                            shorten(title, ((width - 48.) / 7.) as usize),
                                            FontId::proportional(14.),
                                            fg,
                                        );
                                    }
                                    if x.hovered() {
                                        ui.painter().circle_filled(
                                            x.rect.center(),
                                            10.,
                                            Color32::from_black_alpha(30),
                                        );
                                    }
                                    cross(ui.painter(), x.rect.center(), 4., fg);
                                    if a.clicked() {
                                        pick = Some(tab.id());
                                    }
                                    if a.middle_clicked() || x.clicked() {
                                        close = Some(tab.id());
                                    }
                                    a.on_hover_text(title);
                                    x.on_hover_text("Close tab  Ctrl+W");
                                }
                            });
                        });
                    if let Some(id) = pick {
                        self.session.select(id);
                    }
                    if let Some(id) = close {
                        self.close(id);
                    }
                    if icon(ui, "plus", "New tab  Ctrl+T", true, true) {
                        self.open(home(), true);
                        self.focus = true;
                    }
                });
            });
    }
    fn toolbar(&mut self, ctx: &Context) {
        TopBottomPanel::top("bar")
            .frame(
                Frame::NONE
                    .fill(ACTIVE)
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    ui.spacing_mut().button_padding = vec2(7., 5.);
                    ui.spacing_mut().interact_size.y = 28.;
                    if icon(
                        ui,
                        "left",
                        "Back  Alt+Left",
                        self.current().can_back(),
                        false,
                    ) {
                        self.go(-1);
                    }
                    if icon(
                        ui,
                        "right",
                        "Forward  Alt+Right",
                        self.current().can_forward(),
                        false,
                    ) {
                        self.go(1);
                    }
                    let pending = self.current().pending().is_some()
                        || self
                            .view()
                            .page
                            .as_ref()
                            .is_some_and(|p| p.stats.pending() > 0);
                    if pending {
                        if icon(ui, "close", "Stop  Esc", true, false) {
                            self.stop();
                        }
                    } else if icon(ui, "reload", "Reload  Ctrl+R", true, false) {
                        self.reload();
                    }
                    if icon(ui, "home", "Start page  Alt+Home", true, false) {
                        self.visit(self.id(), home());
                    }
                    let width = (ui.available_width() - 255.).max(115.);
                    let id = Id::new(("address", self.id()));
                    let mut enter = false;
                    Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(
                            1_f32,
                            if ctx.memory(|m| m.has_focus(id)) {
                                ACCENT
                            } else {
                                Color32::from_rgb(206, 219, 216)
                            },
                        ))
                        .inner_margin(Margin::symmetric(12, 7))
                        .corner_radius(16)
                        .show(ui, |ui| {
                            let mut out = TextEdit::singleline(&mut self.view().draft)
                                .id(id)
                                .font(FontId::proportional(15.))
                                .hint_text("Enter address or search DuckDuckGo")
                                .frame(false)
                                .desired_width(width)
                                .char_limit(8192)
                                .show(ui);
                            if self.focus || out.response.gained_focus() {
                                self.focus = false;
                                out.response.request_focus();
                                use egui::text::{CCursor, CCursorRange};
                                out.state.cursor.set_char_range(Some(CCursorRange::two(
                                    CCursor::new(0),
                                    CCursor::new(self.view().draft.chars().count()),
                                )));
                                out.state.store(ctx, id);
                            }
                            enter = out.response.lost_focus()
                                && ui.input(|i| i.key_pressed(Key::Enter));
                        });
                    if icon(ui, "right", "Go", true, false) || enter {
                        self.submit();
                    }
                    let saved = self.current().current().is_some_and(|e| {
                        self.profile
                            .state
                            .bookmarks
                            .iter()
                            .any(|l| l.url == e.url.as_str())
                    });
                    if ui
                        .button(
                            RichText::new(if saved { "★" } else { "☆" })
                                .size(19.)
                                .color(ACCENT),
                        )
                        .on_hover_text("Toggle bookmark  Ctrl+D")
                        .clicked()
                    {
                        self.bookmark()
                    }
                    let z = (self.current().zoom * 100.).round() as u32;
                    ui.menu_button(
                        RichText::new(format!("Zoom {z}%")).color(INK).size(14.),
                        |ui| {
                            if ui.button("Zoom in     Ctrl +").clicked() {
                                self.zoom(1.)
                            }
                            if ui.button("Zoom out   Ctrl −").clicked() {
                                self.zoom(-1.)
                            }
                            if ui.button("Actual size  Ctrl 0").clicked() {
                                self.zoom(0.);
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Restore closed tab").clicked() {
                                self.reopen();
                                ui.close();
                            }
                            if ui.button("Field guide").clicked() {
                                self.open(Url::parse("waypoint://start/guide").unwrap(), true);
                                ui.close();
                            }
                        },
                    );
                    if ui
                        .button(
                            RichText::new(if self.profile.private {
                                "Private"
                            } else {
                                "Library"
                            })
                            .color(INK)
                            .size(14.),
                        )
                        .on_hover_text("Bookmarks, history, downloads and settings")
                        .clicked()
                    {
                        self.panel = if self.panel.is_some() {
                            None
                        } else {
                            Some(Panel::Bookmarks)
                        };
                    }
                });
            });
        if let Some(error) = self.view().error.clone() {
            TopBottomPanel::top("error")
                .frame(
                    Frame::NONE
                        .fill(Color32::from_rgb(255, 241, 221))
                        .inner_margin(10),
                )
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(Color32::from_rgb(130, 49, 21), shorten(&error, 180));
                        if ui.button("Try again").clicked() {
                            self.submit();
                        }
                        if ui.button("Dismiss").clicked() {
                            self.stop();
                        }
                    });
                });
        }
    }
    fn content(&mut self, ui: &mut Ui) -> Result<Option<(String, bool, bool)>> {
        let rect = ui.max_rect();
        let dims = rect.size().max(vec2(1., 1.));
        let dpi = ui
            .ctx()
            .pixels_per_point()
            .min(8192. / dims.max_elem())
            .min((9_600_000. / (dims.x * dims.y)).sqrt());
        let size = [
            (dims.x * dpi).round().max(1.) as u32,
            (dims.y * dpi).round().max(1.) as u32,
        ];
        self.size = size;
        self.dpi = dpi;
        let scale = (self.current().zoom * dpi).clamp(0.25, 6.);
        let t = self.id();
        let busy = self.current().pending().is_some();
        let client = self.client.clone();
        let v = self.view();
        let Some(page) = v.page.as_mut() else {
            ui.centered_and_justified(|ui| {
                if busy {
                    ui.spinner();
                } else {
                    ui.label("Enter a website address above");
                }
            });
            return Ok(None);
        };
        let changed = if !busy { page.pump(client)? } else { false };
        if page.live.as_ref().is_some_and(|l| l.waiting()) {
            ui.ctx().request_repaint_after(Duration::from_millis(50))
        }
        page.resize(size, scale)?;
        let r = ui.allocate_rect(rect, Sense::click_and_drag());
        let mouse = r
            .hover_pos()
            .map(|p| [(p.x - rect.min.x) * dpi, (p.y - rect.min.y) * dpi]);
        let mut hover = None;
        if mouse != v.hover {
            page.hover(mouse);
            v.hover = mouse;
        }
        if r.hovered() {
            let (d, m) = ui.input(|i| (i.smooth_scroll_delta, i.modifiers));
            if d != Vec2::ZERO && !m.command {
                page.scroll(
                    -d.x as f64 * f64::from(dpi / scale),
                    -d.y as f64 * f64::from(dpi / scale),
                );
            }
            hover = mouse.and_then(|p| page.link_at(p));
        }
        if r.dragged() {
            let d = r.drag_delta() * dpi / scale;
            page.scroll(-d.x as f64, -d.y as f64);
        }
        if page.needs_update() || v.image.is_none() {
            let pixels = page.pixels()?;
            let img =
                ColorImage::from_rgba_premultiplied([size[0] as usize, size[1] as usize], &pixels);
            if let Some(tex) = v.image.as_mut() {
                tex.set(img, TextureOptions::LINEAR);
            } else {
                v.image = Some(ui.ctx().load_texture(
                    format!("tab-{t}"),
                    img,
                    TextureOptions::LINEAR,
                ));
            }
        }
        if let Some(tex) = &v.image {
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        if page.stats.pending() > 0 || page.needs_update() {
            ui.ctx().request_repaint_after(Duration::from_millis(24));
        }
        let mut action = None;
        let mut download = None;
        if !busy
            && hover.is_none()
            && r.clicked()
            && let Some(selector) = mouse.and_then(|p| page.action_at(p))
            && let Some(live) = page.live.as_mut()
        {
            if let Err(e) = live.trigger(Some(selector)) {
                page.script_note = Some(e)
            }
            ui.ctx().request_repaint();
        }

        if let Some(link) = hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if r.secondary_clicked()
                && (link.href.starts_with("http://") || link.href.starts_with("https://"))
            {
                download = Some(link.href.clone())
            }

            let p = rect.left_bottom() + vec2(0., -26.);
            let text = shorten(&link.href, (rect.width() / 7.5) as usize);
            let g = ui
                .painter()
                .layout_no_wrap(text, FontId::proportional(13.), Color32::WHITE);
            ui.painter()
                .rect_filled(Rect::from_min_size(p, g.size() + vec2(20., 11.)), 4, INK);
            ui.painter().galley(p + vec2(9., 5.), g, Color32::WHITE);
            if !busy && (r.clicked() || r.middle_clicked()) {
                let background = ui.input(|i| i.modifiers.command) || r.middle_clicked();
                action = Some((link.href, background || link.new_tab, !background));
            }
        }
        let h = page.extent()[1] * scale / dpi;
        if h > rect.height() + 2. {
            let len = (rect.height().powi(2) / h).max(26.).min(rect.height());
            let y = (page.offset()[1] as f32 * scale / dpi / (h - rect.height())).clamp(0., 1.)
                * (rect.height() - len);
            let track =
                Rect::from_min_size(rect.right_top() + vec2(-11., 0.), vec2(11., rect.height()));
            let scroll = ui.interact(track, Id::new(("scroll", t)), Sense::click_and_drag());
            ui.painter().rect_filled(
                Rect::from_min_size(track.min + vec2(2., y), vec2(6., len)),
                4,
                Color32::from_black_alpha(if scroll.hovered() { 155 } else { 75 }),
            );
            if (scroll.clicked() || scroll.dragged())
                && let Some(p) = scroll.interact_pointer_pos()
            {
                let f =
                    ((p.y - rect.top() - len / 2.) / (rect.height() - len).max(1.)).clamp(0., 1.);
                page.scroll(
                    0.,
                    f64::from(f * (h - rect.height()) * dpi / scale) - page.offset()[1],
                );
                ui.ctx().request_repaint();
            }
        }
        let xy = page.offset();
        let changed = changed.then(|| page.title.clone());
        if let Some(title) = changed {
            self.tab().update_title(title)
        }
        if let Some(href) = download {
            self.download_url = href;
            self.panel = Some(Panel::Downloads)
        }
        self.tab().save_scroll(xy);
        Ok(action)
    }
}
fn cross(p: &Painter, c: Pos2, r: f32, color: Color32) {
    for x in [-r, r] {
        p.line_segment(
            [c - vec2(x, r), c + vec2(x, r)],
            Stroke::new(1.5_f32, color),
        );
    }
}
fn icon(ui: &mut Ui, kind: &str, tip: &str, enabled: bool, dark: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(
        vec2(30., 31.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let p = ui.painter();
    let c = rect.center();
    if enabled && r.hovered() {
        p.rect_filled(
            rect,
            8,
            if dark {
                Color32::from_white_alpha(32)
            } else {
                Color32::from_black_alpha(17)
            },
        );
    }
    let fg = if !enabled {
        Color32::from_gray(168)
    } else if dark {
        ACTIVE
    } else {
        INK
    };
    let s = Stroke::new(1.8_f32, fg);
    let line = |x: f32, y: f32, a: f32, b: f32| {
        p.line_segment([c + vec2(x, y), c + vec2(a, b)], s);
    };
    match kind {
        "close" => cross(p, c, 5.5, fg),
        "plus" => {
            line(0., -6., 0., 6.);
            line(-6., 0., 6., 0.);
        }
        "home" => {
            line(-8., 0., 0., -7.);
            line(0., -7., 8., 0.);
            line(-5.5, -1., -5.5, 6.);
            line(5.5, -1., 5.5, 6.);
            line(-5.5, 6., 5.5, 6.);
        }
        "reload" => {
            let v = (0..23)
                .map(|i| c + Vec2::angled(0.2 + i as f32 * 0.244) * 7.)
                .collect();
            p.add(Shape::line(v, s));
            line(6., -9., 6., -4.);
            line(6., -4., 1., -4.);
        }
        _ => {
            let d = if kind == "left" { -1. } else { 1. };
            line(-7., 0., 7., 0.);
            line(7. * d, 0., d, -6.);
            line(7. * d, 0., d, 6.);
        }
    }
    r.on_hover_text(tip).clicked() && enabled
}
impl eframe::App for Browser {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        while let Ok((t, result)) = self.rx.try_recv() {
            self.arrive(t, result);
        }
        self.shortcuts(ctx);
        self.tabs(ctx);
        self.toolbar(ctx);
        self.sidebar(ctx);
        let id = self.id();
        let title = self
            .current()
            .current()
            .map(|e| e.title.as_str())
            .unwrap_or("New tab");
        ctx.send_viewport_cmd(ViewportCommand::Title(format!(
            "{title}  —  Waypoint{}",
            if self.profile.private {
                "  •  Private"
            } else {
                ""
            }
        )));
        TopBottomPanel::bottom("status")
            .frame(
                Frame::NONE
                    .fill(ACTIVE)
                    .inner_margin(Margin::symmetric(16, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let label = if self.current().pending().is_some() {
                        ctx.request_repaint_after(Duration::from_millis(80));
                        "Loading page…".into()
                    } else if let Some(p) = &self.views[&id].page {
                        if p.url.scheme() == "waypoint" {
                            "Local page".into()
                        } else {
                            format!(
                                "{}  ·  {}  ·  {}",
                                p.url.scheme().to_uppercase(),
                                p.status,
                                p.url.host_str().unwrap_or("")
                            )
                        }
                    } else {
                        "Ready".into()
                    };
                    ui.label(RichText::new(shorten(&label, 55)).color(MUTED).size(12.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut status = if self.profile.private {
                            "Private window"
                        } else {
                            "Waypoint   /   0.5.0"
                        }
                        .to_string();
                        if let Some(p) = &self.views[&id].page {
                            if let Some(msg) = &p.script_note {
                                status = shorten(msg, 56)
                            } else if let Some(live) = &p.live {
                                status = format!("JavaScript   ·   {} errors", live.errors)
                            }
                            if p.stats.pending() > 0 {
                                status = format!("{} resources pending", p.stats.pending());
                            } else if p.stats.failed() > 0 {
                                status = format!("{} resources skipped", p.stats.failed());
                            }
                        }
                        ui.label(RichText::new(status).color(MUTED).size(12.));
                    });
                });
            });
        let res = CentralPanel::default()
            .frame(Frame::NONE.fill(Color32::WHITE))
            .show(ctx, |ui| guarded(|| self.content(ui)))
            .inner;
        match res {
            Ok(Some((s, new, focus))) => {
                if let Ok(u) = Url::parse(&s) {
                    if new {
                        self.open(u, focus)
                    } else {
                        self.visit(id, u)
                    }
                }
            }
            Err(e) => {
                let v = self.view();
                v.error = Some(e);
                v.page = None;
                v.image = None;
            }
            _ => {}
        }
        let zoom = ctx.input(|i| i.zoom_delta());
        if zoom != 1. {
            self.zoom(if zoom > 1. { 1. } else { -1. });
            ctx.request_repaint();
        }
    }
}
pub fn launch(url: Url, private: bool) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(IconData {
                rgba: include_bytes!("../../../installer/icon.rgba").to_vec(),
                width: 64,
                height: 64,
            })
            .with_inner_size([1160., 808.])
            .with_min_inner_size([600., 390.]),
        event_loop_builder: Some(Box::new(|builder| {
            #[cfg(target_os = "linux")]
            {
                use winit::platform::x11::EventLoopBuilderExtX11;
                builder.with_any_thread(true);
            }
            #[cfg(windows)]
            {
                use winit::platform::windows::EventLoopBuilderExtWindows;
                builder.with_any_thread(true);
            }
        })),
        ..Default::default()
    };
    eframe::run_native(
        "Waypoint",
        options,
        Box::new(|cc| Ok(Box::new(Browser::new(&cc.egui_ctx, url, private)))),
    )
    .map_err(|e| e.to_string())
}

impl Browser {
    fn bookmark(&mut self) {
        if let Some(e) = self.current().current().cloned() {
            self.profile.record(&e.url, &e.title, true)
        }
    }
    fn private_window(&mut self) {
        if let Err(e) = std::env::current_exe()
            .and_then(|p| std::process::Command::new(p).arg("--private").spawn())
        {
            self.view().error = Some(e.to_string())
        }
    }
    fn show_downloads(&mut self) {
        self.panel = Some(Panel::Downloads);
        self.download_url = self
            .current()
            .current()
            .filter(|e| matches!(e.url.scheme(), "https" | "http"))
            .map(|e| e.url.to_string())
            .unwrap_or_default();
    }
    fn save_link(&mut self) {
        let Ok(url) = Url::parse(self.download_url.trim()) else {
            return;
        };
        if allowed(&url).is_err() || !matches!(url.scheme(), "https" | "http") {
            return;
        }
        #[cfg(windows)]
        let path = {
            let Some(p) = rfd::FileDialog::new()
                .set_title("Save a new file")
                .set_file_name("download.bin")
                .save_file()
            else {
                return;
            };
            p
        };
        #[cfg(not(windows))]
        let path = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default()
            .join("Downloads")
            .join(format!(
                "waypoint-{}.bin",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis()
            ));
        let (tx, rx) = mpsc::channel();
        let (c, ctx) = (self.client.clone(), self.ctx.clone());
        if let Err(e) = self.workers.submit(move || {
            let result = c
                .download(&url, &path)
                .map(|bytes| format!("Saved {bytes} bytes to {}", path.display()));
            let _ = tx.send(result);
            ctx.request_repaint()
        }) {
            self.view().error = Some(e)
        } else {
            self.download = Some(rx)
        }
    }
    fn sidebar(&mut self, ctx: &Context) {
        if let Some(rx) = &self.download {
            match rx.try_recv() {
                Ok(r) => {
                    self.completed
                        .insert(0, r.unwrap_or_else(|e| format!("Failed • {e}")));
                    self.completed.truncate(30);
                    self.download = None
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.download = None;
                    self.completed.insert(0, "Download stopped".into())
                }
                Err(_) => ctx.request_repaint_after(Duration::from_millis(200)),
            }
        }
        if let Some(msg) = self.profile.notice.clone() {
            TopBottomPanel::top("notice").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(msg);
                    if ui.button("Dismiss").clicked() {
                        self.profile.notice = None
                    }
                });
            });
        }
        let Some(mut panel) = self.panel else { return };
        let (mut close, mut visit) = (false, None);
        SidePanel::right("library").resizable(false).exact_width(308.).frame(Frame::NONE.fill(Color32::from_rgb(246,249,248)).inner_margin(16)).show(ctx,|ui|{
            ui.spacing_mut().item_spacing.y=9.;
            ui.horizontal(|ui|{
                ui.heading(RichText::new(if self.profile.private{"Private window"}else{"Library"}).color(INK));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{close=ui.button("Close").clicked()});
            });
            ui.horizontal_wrapped(|ui|{
                for (v,title) in [(Panel::Bookmarks,"Bookmarks"),(Panel::History,"History"),(Panel::Downloads,"Downloads"),(Panel::Settings,"Settings")]{
                    ui.selectable_value(&mut panel,v,title);
                }
            });
            ui.separator();
            ScrollArea::vertical().id_salt(panel as u8).show(ui,|ui|match panel{
                Panel::Bookmarks|Panel::History=>{
                    let marks=panel==Panel::Bookmarks;
                    if marks && ui.button("Bookmark this page     Ctrl+D").clicked(){self.bookmark()}
                    let list=if marks{&mut self.profile.state.bookmarks}else{&mut self.profile.state.history};
                    let mut remove=None;
                    if list.is_empty(){ui.label(if marks{"Your saved pages will appear here."}else if self.profile.private{"Private windows do not record history."}else{"No recent pages."});}
                    else if !marks && ui.button("Clear history").clicked(){remove=Some(usize::MAX)}
                    for (index,item) in list.iter().enumerate(){
                        ui.horizontal(|ui|{
                            if ui.add_sized([224.,26.],egui::Button::new(RichText::new(shorten(&item.title,31)).color(ACCENT)).frame(false)).on_hover_text(&item.url).clicked(){
                                visit=Url::parse(&item.url).ok().filter(|u|allowed(u).is_ok());
                            }
                            if ui.small_button("×").on_hover_text("Remove").clicked(){remove=Some(index)}
                        });
                        ui.small(shorten(&item.url,43));
                        ui.separator();
                    }
                    if let Some(i)=remove{
                        if i==usize::MAX{list.clear()}else{list.remove(i);}
                        self.profile.save()
                    }
                },
                Panel::Downloads=>{
                    ui.label("Paste a file URL or right-click a link.");
                    ui.add(TextEdit::singleline(&mut self.download_url).desired_width(265.).char_limit(8192).hint_text("https://"));
                    ui.small("Save only trusted files. Choose a new filename. Existing files stay untouched.");
                    let valid=Url::parse(self.download_url.trim()).is_ok_and(|u|allowed(&u).is_ok()&&matches!(u.scheme(),"http"|"https"));
                    if ui.add_enabled(self.download.is_none()&&valid,egui::Button::new("Save file…")).clicked(){self.save_link()}
                    if self.download.is_some(){ui.spinner();ui.label("Downloading…");}
                    ui.separator();
                    ui.strong("This window");
                    for text in &self.completed{ui.label(text);ui.separator();}
                },
                Panel::Settings=>{
                    ui.strong("Browsing");
                    let mut changed=ui.checkbox(&mut self.profile.state.scripts,"Run JavaScript on new pages").changed();
                    if !self.profile.private{changed|=ui.checkbox(&mut self.profile.state.keep_history,"Remember pages visited").changed()}
                    if changed{self.client.javascript=self.profile.state.scripts;self.profile.save()}
                    if ui.button("New private window    Ctrl+Shift+N").clicked(){self.private_window()}
                    ui.small("Private windows forget their bookmarks and navigation data when closed. Saved files remain on disk.");
                    if ui.button("Clear session cookies and cache").clicked(){self.client.clear_session()}
                    ui.separator();
                    ui.strong("Waypoint 0.5.0  •  Experimental");
                    ui.label("Use public test pages only. Avoid passwords, payments and private information.");
                    if let Some(p)=&self.views[&self.id()].page{
                        ui.small(format!("{} DOM nodes   ·   {} inline CSS rules",p.nodes,p.rules));
                    }
                    if ui.button("Open field guide").clicked(){visit=Url::parse("waypoint://start/guide").ok()}
                }
            });
        });
        self.panel = (!close && visit.is_none()).then_some(panel);
        if let Some(url) = visit {
            self.visit(self.id(), url)
        }
    }
}
