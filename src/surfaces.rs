use super::*;

fn section(text: &'static str) -> Div {
    label(text, 12., SUB)
        .font_weight(FontWeight::SEMIBOLD)
        .mt_3()
        .mb_1()
        .flex_none()
}
fn note(text: impl Into<SharedString>) -> Div {
    label(text, 13., SUB).line_height(px(19.)).flex_none()
}
fn switch(key: &'static str, text: &'static str, on: bool, c: u32, cx: &Cx) -> Button {
    action(key, Do::Toggle(key), cx)
        .w_full()
        .h(px(40.))
        .flex_none()
        .rounded_lg()
        .px_2()
        .justify_between()
        .child(label(text, 14., INK))
        .child(
            row()
                .w(px(35.))
                .h(px(20.))
                .px(px(3.))
                .rounded_full()
                .bg(if on { rgb(c) } else { rgb(0x576381) })
                .when(on, |d| d.justify_end())
                .child(div().size(px(14.)).rounded_full().bg(rgb(if on {
                    0x10203a
                } else {
                    0xe7eafa
                }))),
        )
}
fn entry(
    id: &'static str,
    symbol: &str,
    text: &'static str,
    a: Do,
    extra: &str,
    cx: &Cx,
) -> Button {
    action(id, a, cx)
        .gap_3()
        .w_full()
        .flex_none()
        .rounded_lg()
        .px_2()
        .h(px(39.))
        .child(icon(symbol, 17., INK))
        .child(label(text, 14., INK).flex_1())
        .when_else(
            extra == "›",
            |d| d.child(icon("right", 15., SUB)),
            |d| d.child(label(extra.to_owned(), 12., SUB)),
        )
}
fn scene_name(index: usize, photos: &[PathBuf]) -> String {
    start::SCENES
        .get(index)
        .map(|s| s.to_string())
        .or_else(|| {
            photos
                .get(index.saturating_sub(3))
                .and_then(|p| p.file_name())
                .map(|v| short(&v.to_string_lossy(), 28))
        })
        .unwrap_or_else(|| "Wallpaper".into())
}
fn mark(url: &str, c: u32) -> AnyElement {
    let host = Url::parse(url)
        .ok()
        .and_then(|u| {
            u.host_str()
                .map(|s| s.trim_start_matches("www.").to_owned())
        })
        .unwrap_or_default();
    let (symbol, color) = match host.as_str() {
        "youtube.com" => ("video", 0xff9ea4),
        "github.com" => ("code", 0xe6d8ff),
        "mail.google.com" => ("mail", 0xffd9a9),
        "en.wikipedia.org" => return label("W", 24., INK).font_family("serif").into_any_element(),
        "reddit.com" => ("chat", 0xffb089),
        "start" => ("waypoint", c),
        "" => ("plus", INK),
        _ => ("globe", c),
    };
    icon(symbol, 26., color).into_any_element()
}
impl Browser {
    fn headlines(&self, width: f32, cx: &Cx) -> Div {
        let p = &self.profile.state;
        let c = self.accent();
        let mut top = row()
            .gap_2()
            .w_full()
            .flex_none()
            .child(icon("news", 20., c))
            .when(width >= 660., |d| {
                d.child(title(if self.feed_busy {
                    "Refreshing…"
                } else {
                    "Headlines"
                }))
            })
            .child(div().flex_1());
        for (i, s) in start::TOPICS.iter().enumerate() {
            top = top.child(pill(("topic", i), s, Do::Topic(i), i == p.topic, c, cx));
        }
        let count = if width < 680. { 2 } else { 3 };
        top = top
            .child(tool(
                "feed-refresh",
                "reload",
                "Refresh headlines",
                Do::Refresh,
                SUB,
                cx,
            ))
            .when(self.stories.len() > count, |d| {
                d.child(tool(
                    "feed-back",
                    "left",
                    "Previous stories",
                    Do::News(-(count as i32)),
                    INK,
                    cx,
                ))
                .child(tool(
                    "feed-next",
                    "right",
                    "Next stories",
                    Do::News(count as i32),
                    INK,
                    cx,
                ))
            });
        let mut cards = row().w_full().gap_2().h(px(90.)).flex_none();
        if self.stories.is_empty() {
            cards = cards
                .justify_center()
                .child(note(if self.feed_busy {
                    "Checking publishers…"
                } else {
                    "No recent stories available for this topic."
                }))
                .when(!self.feed_busy, |d| {
                    d.child(pill("try-feed", "Retry", Do::Refresh, false, c, cx))
                });
        } else {
            for i in 0..count.min(self.stories.len()) {
                let item = &self.stories[(self.news_start + i) % self.stories.len()];
                cards = cards.child(tip(
                    action(("story", i), Do::Visit(item.url.clone()), cx)
                        .flex_col()
                        .items_start()
                        .min_w_0()
                        .flex_1()
                        .h_full()
                        .rounded(px(12.))
                        .bg(rgba(0xffffff0f))
                        .p_3()
                        .gap(px(6.))
                        .child(
                            row()
                                .w_full()
                                .justify_between()
                                .child(
                                    label(
                                        if self.feed_offline {
                                            format!("{} · SAVED", item.publisher)
                                        } else {
                                            item.publisher.to_string()
                                        },
                                        11.,
                                        c,
                                    )
                                    .font_weight(FontWeight::BOLD),
                                )
                                .child(icon("arrow", 14., SUB)),
                        )
                        .child(
                            label(item.title.clone(), 14., INK)
                                .w_full()
                                .line_height(px(20.))
                                .line_clamp(2),
                        ),
                    &item.title,
                ));
            }
        }
        glass(if p.glass { 0x0f183a9d } else { 0x101932ff })
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .w(px(width))
            .flex_none()
            .shadow_lg()
            .child(top)
            .child(cards)
    }
    pub(super) fn homepage(&self, cx: &Cx) -> Div {
        let p = &self.profile.state;
        let c = self.accent();
        let width = self.area[0] as f32;
        let height = self.area[1] as f32;
        let plate = if p.glass { 0x13234474 } else { 0x182444ff };
        let search = row()
            .w(px((width - 80.).min(626.)))
            .h(px(56.))
            .pl_5()
            .pr_2()
            .gap_3()
            .flex_none()
            .rounded_full()
            .shadow_lg()
            .bg(rgba(if p.glass { 0x0c193795 } else { plate }))
            .border_1()
            .border_color(rgba(0xffffff70))
            .child(icon("search", 21., INK))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(16.))
                    .child(self.search.clone()),
            )
            .child(
                action("go", Do::Search, cx)
                    .size(px(39.))
                    .rounded_full()
                    .justify_center()
                    .bg(rgb(c))
                    .child(icon("forward", 20., 0x13203d)),
            );
        let mut main = column()
            .w_full()
            .min_h(px(height))
            .flex_none()
            .items_center()
            .px_4()
            .pt_5()
            .pb_4()
            .child(div().flex_1().min_h(px(8.)));
        if p.show_clock {
            let t = start::clock();
            let size = if height < 560. { 59. } else { 82. };
            let hour = if p.clock_24 {
                format!("{:02}", t.hour())
            } else {
                ((t.hour() + 11) % 12 + 1).to_string()
            };
            main = main
                .child(
                    row()
                        .items_end()
                        .gap_2()
                        .flex_none()
                        .child(
                            label(format!("{hour}:{:02}", t.minute()), size, INK)
                                .font_weight(FontWeight::LIGHT)
                                .line_height(px(size + 4.)),
                        )
                        .when(!p.clock_24, |d| {
                            d.child(
                                label(if t.hour() < 12 { "AM" } else { "PM" }, 17., INK)
                                    .mb_3()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                        }),
                )
                .child(
                    label(
                        format!("{}, {} {}", t.weekday(), t.month(), t.day()),
                        16.,
                        INK,
                    )
                    .mt_1()
                    .mb_6(),
                );
        }
        main = main.child(search);
        if p.show_shortcuts {
            let tile_width = if width < 730. { 76. } else { 94. };
            let mut links = row()
                .w(px((width - 40.).min(7. * tile_width)))
                .flex_none()
                .flex_wrap()
                .justify_center()
                .gap_y_2()
                .mt_6();
            for i in 0..(p.shortcuts.len() + 1).min(MAX_SHORTCUTS) {
                let link = p.shortcuts.get(i);
                let (text, url, a) = if let Some(l) = link {
                    (l.title.as_str(), l.url.as_str(), Do::Visit(l.url.clone()))
                } else {
                    ("Add", "", Do::Add)
                };
                let item = action(("quick", i), a, cx)
                    .flex_col()
                    .flex_none()
                    .w(px(tile_width))
                    .gap_2()
                    .rounded_xl()
                    .py_1()
                    .when(link.is_some(), |d| {
                        d.on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |b, _, w, c| b.perform(Do::Edit(i), w, c)),
                        )
                    })
                    .child(
                        glass(plate)
                            .flex()
                            .size(px(55.))
                            .justify_center()
                            .items_center()
                            .shadow_md()
                            .child(mark(url, c)),
                    )
                    .child(
                        label(text.to_owned(), 13., INK)
                            .font_weight(FontWeight::MEDIUM)
                            .max_w(px(tile_width - 5.))
                            .truncate(),
                    );
                links = links.child(tip(
                    item,
                    &if link.is_some() {
                        format!("{text} · Right-click to edit")
                    } else {
                        "Add shortcut".into()
                    },
                ));
            }
            main = main.child(links)
        }
        main = main.child(div().flex_1().min_h(px(22.)));
        if p.news {
            main = main.child(self.headlines((width - 46.).min(958.), cx))
        }
        main = main.child(
            row()
                .flex_none()
                .w_full()
                .justify_between()
                .mt_4()
                .px_2()
                .child(row().gap_2().child(icon("photo", 16., INK)).child(label(
                    if p.daily {
                        if self.wall_credit.is_empty() {
                            "Finding today’s photo…".into()
                        } else {
                            short(&self.wall_credit, ((width - 250.) / 7.).max(25.) as usize)
                        }
                    } else {
                        scene_name(start::scene(p, self.day), &p.pictures)
                    },
                    13.,
                    INK,
                )))
                .child(
                    action("customize", Do::Panel(Panel::Home), cx)
                        .gap_2()
                        .rounded_full()
                        .bg(rgba(plate))
                        .border_1()
                        .border_color(rgba(0xffffff44))
                        .px_4()
                        .h(px(36.))
                        .child(icon("tune", 16., INK))
                        .child(label("Customize", 13., INK)),
                ),
        );
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .child(self.wallpaper(false, 0., BAR))
            .child(
                column()
                    .size_full()
                    .id("new-tab")
                    .overflow_y_scroll()
                    .bg(rgba(0x05102c29))
                    .child(main),
            )
    }
    fn zoom_controls(&self, cx: &Cx) -> Div {
        row()
            .flex_none()
            .justify_between()
            .px_2()
            .h(px(44.))
            .child(label("Page zoom", 14., INK))
            .child(
                row()
                    .gap_1()
                    .child(tool("less", "minus", "Zoom out", Do::Zoom(-10), INK, cx))
                    .child(pill(
                        "reset",
                        &format!("{}%", self.current().zoom),
                        Do::Zoom(0),
                        false,
                        INK,
                        cx,
                    ))
                    .child(tool("more-zoom", "plus", "Zoom in", Do::Zoom(10), INK, cx)),
            )
    }
    pub(super) fn drawer(&self, panel: Panel, cx: &Cx) -> Div {
        use Panel::*;
        let p = &self.profile.state;
        let t = self.current();
        let c = self.accent();
        let (name, parent) = match panel {
            Settings => ("Settings", None),
            Menu => ("Waypoint", None),
            Home => ("Customize homepage", None),
            Gallery => ("Background", Some(Home)),
            Shield => ("Ad blocker", None),
            Bookmarks => ("Bookmarks", None),
            History => ("History", None),
            Downloads => ("Downloads", None),
            Shortcut => (
                if self.edit.is_some() {
                    "Edit shortcut"
                } else {
                    "Pin a shortcut"
                },
                Some(Home),
            ),
        };
        let mut head = row()
            .flex_none()
            .h(px(57.))
            .px_4()
            .gap_2()
            .border_b_1()
            .border_color(rgba(0xffffff23));
        if let Some(back) = parent {
            head = head.child(tool("panel-back", "back", "Back", Do::Panel(back), INK, cx))
        }
        head = head.child(title(name).flex_1()).child(tool(
            "dismiss",
            "close",
            "Close  Esc",
            Do::Dismiss,
            INK,
            cx,
        ));
        let mut body = column()
            .id(("drawer", panel as usize))
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .px_4()
            .py_3()
            .gap_1();
        let daily = || switch("daily", "Bing daily photograph", p.daily, c, cx);
        let filter = || switch("block", "Block ads and trackers", p.block_ads, c, cx);
        let home = || {
            entry(
                "personalize",
                "tune",
                "Customize homepage",
                Do::Panel(Home),
                "›",
                cx,
            )
        };
        let private = || {
            entry(
                "private",
                "private",
                "New private window",
                Do::Private,
                "Ctrl Shift N",
                cx,
            )
        };
        let history = || {
            entry(
                "clear-history",
                "clock",
                "Clear history",
                Do::ClearHistory,
                "",
                cx,
            )
        };
        match panel {
            Menu => {
                body = body
                    .child(entry("add-tab", "plus", "New tab", Do::New, "Ctrl T", cx))
                    .child(entry(
                        "duplicate",
                        "plus",
                        "Duplicate tab",
                        Do::Duplicate,
                        "",
                        cx,
                    ))
                    .child(entry(
                        "fullscreen",
                        "tune",
                        "Toggle fullscreen",
                        Do::Media(player::Control::Full),
                        "F11",
                        cx,
                    ))
                    .child(private())
                    .when(!self.closed.is_empty(), |d| {
                        d.child(entry(
                            "reopen",
                            "reload",
                            "Reopen closed tab",
                            Do::Reopen,
                            "Ctrl Shift T",
                            cx,
                        ))
                    })
                    .child(entry(
                        "toggle-pin",
                        "pin",
                        if t.pinned { "Unpin tab" } else { "Pin tab" },
                        Do::Pin(self.active),
                        "Ctrl Shift P",
                        cx,
                    ))
                    .when(!t.home(), |d| {
                        d.child(entry(
                            "save-home",
                            "home",
                            "Pin to homepage",
                            Do::PinSite,
                            "",
                            cx,
                        ))
                    })
                    .child(self.zoom_controls(cx))
                    .child(section("LIBRARY"))
                    .child(entry(
                        "saved",
                        "star",
                        "Bookmarks",
                        Do::Panel(Bookmarks),
                        "›",
                        cx,
                    ))
                    .child(entry(
                        "past",
                        "clock",
                        "History",
                        Do::Panel(History),
                        "Ctrl H",
                        cx,
                    ))
                    .child(entry(
                        "files",
                        "download",
                        "Downloads",
                        Do::Panel(Downloads),
                        "Ctrl J",
                        cx,
                    ))
                    .when(!t.home(), |d| {
                        d.child(entry(
                            "save",
                            "folder",
                            "Save page source",
                            Do::Save,
                            "Ctrl S",
                            cx,
                        ))
                    })
                    .child(section("PREFERENCES"))
                    .child(home())
                    .child(entry(
                        "prefs",
                        "settings",
                        "Settings",
                        Do::Panel(Settings),
                        "Ctrl ,",
                        cx,
                    ));
            }
            Settings => {
                let mut colors = row().gap_3().flex_none().px_2().h(px(45.));
                for (i, a) in ACCENTS.iter().enumerate() {
                    colors = colors.child(tip(
                        action(("color", i), Do::Accent(i), cx)
                            .rounded_full()
                            .size(px(30.))
                            .bg(rgb(*a))
                            .justify_center()
                            .when(i == p.accent, |d| d.child(icon("check", 18., 0x152343))),
                        ["Mint", "Lilac", "Apricot", "Sky"][i],
                    ));
                }
                let mut providers = row().gap_2().flex_none();
                for (i, s) in start::PROVIDERS.iter().enumerate() {
                    providers = providers.child(pill(
                        ("engine", i),
                        s,
                        Do::Provider(i),
                        i == p.search,
                        c,
                        cx,
                    ))
                }
                body = body
                    .child(section("SEARCH ENGINE"))
                    .child(providers)
                    .child(section("APPEARANCE"))
                    .child(colors)
                    .child(switch("glass", "Glass effect", p.glass, c, cx))
                    .child(home())
                    .child(self.zoom_controls(cx))
                    .child(section("MEDIA"))
                    .child(switch("media","Allow media playback",p.media_enabled,c,cx))
                    .child(switch("muted","Start muted",p.media_muted,c,cx))
                    .child(note("Click Play to load a file. Nothing plays automatically."))
                    .when(!player::origin(t).is_empty(),|d|{
                        let site=player::origin(t);
                        d.child(note(short(&site,43)))
                        .child(entry("site-quiet","tune",if p.quiet_sites.contains(&site){"Remove site mute"}else{"Start muted on this site"},Do::SiteMedia(false),"",cx))
                        .child(entry("site-block","shield",if p.blocked_media.contains(&site){"Allow media on this site"}else{"Block media on this site"},Do::SiteMedia(true),"",cx))
                    })
                    .child(section("PRIVACY AND SITES"))
                    .child(switch("images","Load page images",p.show_images,c,cx))
                    .child(switch("secure","HTTPS only for public sites",p.secure_links,c,cx))
                    .child(entry("cache","reload","Clear HTTP cache",Do::ClearCache,"",cx))
                    .child(filter())
                    .child(switch("scripts", "Enable JavaScript", p.scripts, c, cx))
.child(note("Rustium renders all pages. Complex scripts, media and account features are experimental."))
                    .child(switch(
                        "history",
                        "Keep browsing history",
                        p.keep_history,
                        c,
                        cx,
                    ))
                    .child(history())
                    .child(entry(
                        "cookies",
                        "shield-off",
                        "Clear session cookies",
                        Do::ClearCookies,
                        "",
                        cx,
                    ))
                    .child(private())
                    .child(
                        note(format!(
                            "Waypoint {}   ·   Rustium 0.7.0",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .mt_3(),
                    );
            }
            Home => {
                body = body
                    .child(entry(
                        "gallery",
                        "photo",
                        "Choose background",
                        Do::Panel(Gallery),
                        "›",
                        cx,
                    ))
                    .child(daily())
                    .child(section("ON YOUR HOMEPAGE"))
                    .child(switch("clock", "Show clock and date", p.show_clock, c, cx))
                    .when(p.show_clock, |d| {
                        d.child(switch("24", "24-hour clock", p.clock_24, c, cx))
                    })
                    .child(switch("news", "BBC News headlines", p.news, c, cx))
                    .child(switch(
                        "shortcuts",
                        "Show shortcuts",
                        p.show_shortcuts,
                        c,
                        cx,
                    ))
                    .child(section("PINNED SHORTCUTS"))
                    .when(p.shortcuts.len() < MAX_SHORTCUTS, |d| {
                        d.child(entry("add-link", "plus", "Add shortcut", Do::Add, "", cx))
                    });
                for (i, l) in p.shortcuts.iter().enumerate() {
                    body = body.child(
                        row()
                            .h(px(39.))
                            .gap_2()
                            .flex_none()
                            .child(
                                action(("edit", i), Do::Edit(i), cx)
                                    .gap_2()
                                    .flex_1()
                                    .min_w_0()
                                    .child(icon("edit", 15., SUB))
                                    .child(label(l.title.clone(), 14., INK).truncate()),
                            )
                            .when(i > 0, |d| {
                                d.child(tip(
                                    action(("earlier", i), Do::Move(i), cx)
                                        .p_1()
                                        .child(icon("left", 16., SUB)),
                                    "Move earlier",
                                ))
                            })
                            .child(tip(
                                action(("remove", i), Do::Remove(i), cx)
                                    .p_1()
                                    .child(icon("close", 16., SUB)),
                                "Remove shortcut",
                            )),
                    );
                }
            }
            Gallery => {
                body=body.child(daily()).child(note("Download Bing’s photo of the day. The last successful photo stays available offline. Selecting a picture turns off daily photos."))
              .child(section("WALLPAPERS"));
                let which = start::scene(p, self.day);
                for i in 0..start::SCENES.len() + p.pictures.len() {
                    let bg = [0x6879cd, 0xe89f77, 0x297b91]
                        .get(i)
                        .copied()
                        .unwrap_or(0x304969);
                    body = body.child(
                        action(("picture", i), Do::Scene(i), cx)
                            .flex_none()
                            .rounded_lg()
                            .px_2()
                            .h(px(48.))
                            .gap_3()
                            .child(
                                row()
                                    .justify_center()
                                    .rounded_lg()
                                    .bg(rgb(bg))
                                    .w(px(51.))
                                    .h(px(34.))
                                    .child(icon("photo", 19., INK)),
                            )
                            .child(
                                label(scene_name(i, &p.pictures), 14., INK)
                                    .flex_1()
                                    .truncate(),
                            )
                            .when(!p.daily && i == which, |d| d.child(icon("check", 16., c))),
                    );
                }
                body=body.child(section("FROM THIS DEVICE")).child(entry("pick","folder","Choose pictures…",Do::Pick,"",cx))
                .child(note("Select up to 24 PNG, JPEG or WebP images under 25 MB each. Waypoint reads them locally."))
                .when(!p.pictures.is_empty(),|d|d.child(entry("forget","close","Remove all from gallery",Do::ForgetPhotos,"",cx)).child(note("Your original files stay on disk.")));
            }
            Shield => {
                body=body.child(filter()).child(note("Filters known advertising and tracking domains on new page loads. Some ads and site requests can still get through."))
               .when(!t.home(),|d|d.child(section("ON THIS PAGE")).child(title(format!("{} resources blocked",t.blocked())))
                  .child(entry("apply","reload","Reload page",Do::Reload,"Ctrl R",cx)));
            }
            Shortcut => {
                for (name, e) in [("NAME", &self.label), ("ADDRESS", &self.href)] {
                    body = body.child(section(name)).child(
                        row()
                            .rounded_lg()
                            .w_full()
                            .px_3()
                            .h(px(42.))
                            .flex_none()
                            .bg(rgba(0x080f2488))
                            .border_1()
                            .border_color(rgba(0xffffff30))
                            .child(div().flex_1().min_w_0().child(e.clone())),
                    );
                }
                body = body.child(
                    row()
                        .mt_3()
                        .gap_2()
                        .justify_end()
                        .flex_none()
                        .when_some(self.edit, |d, i| {
                            d.child(pill("delete", "Remove", Do::Remove(i), false, c, cx))
                        })
                        .child(pill("cancel", "Cancel", Do::Dismiss, false, c, cx))
                        .child(pill("submit", "Save", Do::SaveShortcut, true, c, cx)),
                );
            }
            Bookmarks | History => {
                let items = if panel == Bookmarks {
                    &p.bookmarks
                } else {
                    &p.history
                };
                if items.is_empty() {
                    body = body.child(note(if panel == Bookmarks {
                        "Bookmark a page with Ctrl+D."
                    } else {
                        "No browsing history."
                    }))
                } else if panel == History {
                    body = body.child(history())
                }
                for (i, l) in items.iter().enumerate() {
                    body = body.child(
                        row()
                            .gap_2()
                            .flex_none()
                            .child(
                                action(("library", i), Do::Visit(l.url.clone()), cx)
                                    .flex_1()
                                    .min_w_0()
                                    .py_2()
                                    .child(
                                        column()
                                            .flex_1()
                                            .min_w_0()
                                            .child(label(l.title.clone(), 14., INK).truncate())
                                            .child(note(l.url.clone()).truncate()),
                                    ),
                            )
                            .when(panel == Bookmarks, |d| {
                                d.child(tip(
                                    action(("forget", i), Do::Forget(i), cx)
                                        .p_1()
                                        .child(icon("close", 15., SUB)),
                                    "Remove bookmark",
                                ))
                            }),
                    )
                }
            }
            Downloads => {
                if self.downloads.is_empty() {
                    body=body.child(note("Save page source with Ctrl+S. Files you save during this session appear here."))
                }
                for (i, (path, status)) in self.downloads.iter().enumerate().rev() {
                    body = body.child(
                        action(("file", i), Do::Reveal(path.clone()), cx)
                            .gap_3()
                            .flex_none()
                            .py_2()
                            .child(icon("folder", 18., c))
                            .child(
                                column()
                                    .flex_1()
                                    .min_w_0()
                                    .child(label(path.display().to_string(), 14., INK).truncate())
                                    .child(note(status.clone())),
                            ),
                    );
                }
                if !self.downloads.is_empty() {
                    body = body.child(entry(
                        "clear",
                        "close",
                        "Clear list",
                        Do::ClearDownloads,
                        "",
                        cx,
                    ))
                }
            }
        }
        glass(0x121a36ff)
            .absolute()
            .top(px(BAR + 9.))
            .right_3()
            .bottom_3()
            .w(px(PANEL))
            .occlude()
            .shadow_xl()
            .when(p.glass, |d| {
                d.child(self.wallpaper(true, self.area[0] as f32 - PANEL - 12., BAR + 9.))
            })
            .child(
                column()
                    .size_full()
                    .bg(rgba(0x0b142ed3))
                    .child(head)
                    .child(body),
            )
    }
}
