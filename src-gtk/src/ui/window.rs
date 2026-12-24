use crate::core::types::BinaryUpdateInfo;
use crate::core::{downloader, AppCore, AppEvent, EventReceiver};
use crate::i18n::I18n;
use crate::ui::add_dialog::present_add_dialog;
use crate::ui::history_view::HistoryView;
use crate::ui::queue_view::QueueView;
use crate::ui::settings_view::SettingsView;
use crate::ui::subtitle_view::SubtitleView;
use crate::ui::{register_icons, wordmark_texture, CategoryFilter, ThemeController};
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePage {
    Queue,
    History,
    Subtitles,
    Settings,
}

impl ActivePage {
    fn stack_name(&self) -> &'static str {
        match self {
            Self::Queue => "queue",
            Self::History => "history",
            Self::Subtitles => "subtitles",
            Self::Settings => "settings",
        }
    }
}

pub fn build_main_window(app: &adw::Application, core: Arc<AppCore>, rx: EventReceiver) {
    register_icons();
    let init_settings = core.settings.read().unwrap().clone();
    let i18n = Rc::new(RefCell::new(I18n::new(&init_settings.language)));
    let theme_ctrl = Rc::new(ThemeController::new());
    theme_ctrl.apply(&init_settings);

    let t = |key: &str| i18n.borrow().t(key);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Alluvium")
        .default_width(820)
        .default_height(580)
        .width_request(480)
        .height_request(420)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.set_top_bar_style(adw::ToolbarStyle::Flat);

    // Minimal seamless titlebar — ONLY the Alluvium wordmark + native window controls
    let header_bar = adw::HeaderBar::new();
    header_bar.add_css_class("alluvium-headerbar");
    header_bar.set_show_title(false);

    let wordmark = gtk4::Picture::new();
    wordmark.set_content_fit(gtk4::ContentFit::Contain);
    wordmark.set_can_shrink(true);
    wordmark.set_valign(gtk4::Align::Center);
    wordmark.set_halign(gtk4::Align::Start);
    wordmark.set_vexpand(false);
    wordmark.set_size_request(96, 20);
    wordmark.set_margin_start(10);
    wordmark.set_margin_top(2);
    wordmark.set_margin_bottom(2);
    if let Some(tex) = wordmark_texture(adw::StyleManager::default().is_dark()) {
        wordmark.set_paintable(Some(&tex));
    }
    header_bar.pack_start(&wordmark);

    {
        let wm = wordmark.clone();
        let tc = theme_ctrl.clone();
        let core_c = core.clone();
        adw::StyleManager::default().connect_dark_notify(move |sm| {
            let dark = sm.is_dark();
            if let Some(tex) = wordmark_texture(dark) {
                wm.set_paintable(Some(&tex));
            }
            let accent = core_c.settings.read().unwrap().accent_color.clone();
            tc.load_accent_css(&accent, dark);
        });
    }

    toolbar_view.add_top_bar(&header_bar);

    // Toast helper
    let show_toast: Rc<dyn Fn(String)> = {
        let overlay = toast_overlay.clone();
        Rc::new(move |msg: String| {
            let toast = adw::Toast::new(&msg);
            toast.set_timeout(3);
            overlay.add_toast(toast);
        })
    };

    let open_add_dialog: Rc<dyn Fn(Option<String>)> = {
        let win = window.clone();
        let core = core.clone();
        let i18n = i18n.clone();
        let toast = show_toast.clone();
        Rc::new(move |initial_url: Option<String>| {
            present_add_dialog(&win, core.clone(), i18n.clone(), initial_url, toast.clone());
        })
    };

    // Build views
    let queue_view = QueueView::new(
        core.clone(),
        i18n.clone(),
        {
            let open = open_add_dialog.clone();
            Rc::new(move || open(None))
        },
        show_toast.clone(),
    );

    let history_view = HistoryView::new(
        window.clone(),
        core.clone(),
        i18n.clone(),
        {
            let open = open_add_dialog.clone();
            Rc::new(move |url: String| open(Some(url)))
        },
        show_toast.clone(),
    );

    let subtitle_view = SubtitleView::new(window.clone(), core.clone(), i18n.clone());
    let settings_view = SettingsView::new(
        window.clone(),
        core.clone(),
        i18n.clone(),
        show_toast.clone(),
    );

    // ─── HORIZONTAL TOP NAV BAR (below titlebar, matching Alluvium) ───────
    let horiz_nav = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    horiz_nav.add_css_class("alluvium-topbar-nav");
    horiz_nav.set_vexpand(false);

    let (h_queue_btn, h_queue_badge) = make_nav_button(
        "alluvium-download-symbolic",
        &t("sidebar.queue"),
        true,
        false,
    );
    let (h_history_btn, _) = make_nav_button(
        "alluvium-history-symbolic",
        &t("sidebar.history"),
        false,
        false,
    );
    let (h_subs_btn, _) = make_nav_button(
        "alluvium-message-square-symbolic",
        &t("sidebar.subtitle_generator"),
        false,
        false,
    );
    let (h_settings_btn, _) = make_nav_button(
        "alluvium-settings-symbolic",
        &t("sidebar.settings"),
        false,
        false,
    );

    let h_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    h_spacer.set_hexpand(true);

    let h_layout_icon = gtk4::Image::from_icon_name("alluvium-panel-left-symbolic");
    h_layout_icon.set_pixel_size(15);
    let h_layout_btn = gtk4::Button::builder()
        .child(&h_layout_icon)
        .tooltip_text(t("settings.general.switch_to_vertical"))
        .valign(gtk4::Align::Center)
        .build();
    h_layout_btn.add_css_class("alluvium-ghost-btn");

    horiz_nav.append(&h_queue_btn);
    horiz_nav.append(&h_history_btn);
    horiz_nav.append(&h_subs_btn);
    horiz_nav.append(&h_settings_btn);
    horiz_nav.append(&h_spacer);
    horiz_nav.append(&h_layout_btn);

    // ─── VERTICAL LEFT SIDEBAR (fixed natural width = longest nav item, never resizes across tabs) ─
    let sidebar = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
    sidebar.add_css_class("alluvium-sidebar");
    sidebar.set_hexpand(false);
    sidebar.set_halign(gtk4::Align::Start);
    sidebar.set_vexpand(true);

    // Queue unified button with expand chevron INSIDE the rounded button frame
    let (v_queue_row, v_queue_btn, v_queue_chev, v_queue_chev_icon, v_queue_badge) =
        make_vertical_group_nav(
            "alluvium-download-symbolic",
            &t("sidebar.queue"),
            true,
            &t("categories.filter_queue"),
        );
    sidebar.append(&v_queue_row);

    let v_queue_sub = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    v_queue_sub.set_visible(false);
    let v_queue_filters = build_sidebar_filters(&i18n);
    for (_, btn) in &v_queue_filters {
        v_queue_sub.append(btn);
    }
    sidebar.append(&v_queue_sub);

    // History unified button with expand chevron INSIDE the rounded button frame
    let (v_history_row, v_history_btn, v_history_chev, v_history_chev_icon, _) =
        make_vertical_group_nav(
            "alluvium-history-symbolic",
            &t("sidebar.history"),
            false,
            &t("categories.filter_history"),
        );
    sidebar.append(&v_history_row);

    let v_history_sub = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    v_history_sub.set_visible(false);
    let v_history_filters = build_sidebar_filters(&i18n);
    for (_, btn) in &v_history_filters {
        v_history_sub.append(btn);
    }
    sidebar.append(&v_history_sub);

    let (v_subs_btn, _) = make_nav_button(
        "alluvium-message-square-symbolic",
        &t("sidebar.subtitle_generator"),
        false,
        true,
    );
    sidebar.append(&v_subs_btn);

    let (v_settings_btn, _) = make_nav_button(
        "alluvium-settings-symbolic",
        &t("sidebar.settings"),
        false,
        true,
    );
    sidebar.append(&v_settings_btn);

    let sidebar_spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    sidebar_spacer.set_vexpand(true);
    sidebar.append(&sidebar_spacer);

    // Sidebar bottom footer: layout switch + version
    let v_footer = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    v_footer.set_margin_top(6);
    v_footer.set_margin_start(4);
    v_footer.set_margin_end(4);
    let ver_lbl = gtk4::Label::new(Some(concat!("v", env!("CARGO_PKG_VERSION"))));
    ver_lbl.add_css_class("alluvium-muted");
    ver_lbl.add_css_class("alluvium-xs");
    ver_lbl.set_halign(gtk4::Align::Start);
    ver_lbl.set_hexpand(true);
    let v_layout_icon = gtk4::Image::from_icon_name("alluvium-panel-top-symbolic");
    v_layout_icon.set_pixel_size(15);
    let v_layout_btn = gtk4::Button::builder()
        .child(&v_layout_icon)
        .tooltip_text(t("settings.general.switch_to_horizontal"))
        .valign(gtk4::Align::Center)
        .build();
    v_layout_btn.add_css_class("alluvium-ghost-btn");
    v_footer.append(&ver_lbl);
    v_footer.append(&v_layout_btn);
    sidebar.append(&v_footer);

    // Chevron toggle state
    let queue_expanded = Rc::new(Cell::new(false));
    {
        let exp = queue_expanded.clone();
        let sub = v_queue_sub.clone();
        let icon = v_queue_chev_icon.clone();
        v_queue_chev.connect_clicked(move |_| {
            let next = !exp.get();
            exp.set(next);
            sub.set_visible(next);
            icon.set_icon_name(Some(if next {
                "alluvium-chevron-down-symbolic"
            } else {
                "alluvium-chevron-right-symbolic"
            }));
        });
    }
    let history_expanded = Rc::new(Cell::new(false));
    {
        let exp = history_expanded.clone();
        let sub = v_history_sub.clone();
        let icon = v_history_chev_icon.clone();
        v_history_chev.connect_clicked(move |_| {
            let next = !exp.get();
            exp.set(next);
            sub.set_visible(next);
            icon.set_icon_name(Some(if next {
                "alluvium-chevron-down-symbolic"
            } else {
                "alluvium-chevron-right-symbolic"
            }));
        });
    }

    // Main content column: Banner + Stack
    let content_col = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content_col.set_hexpand(true);
    content_col.set_vexpand(true);

    let update_banner = adw::Banner::builder().revealed(false).build();
    content_col.append(&update_banner);

    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(140);
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    stack.set_vexpand(true);
    stack.set_hexpand(true);
    stack.add_named(&queue_view.root, Some(ActivePage::Queue.stack_name()));
    stack.add_named(&history_view.root, Some(ActivePage::History.stack_name()));
    stack.add_named(
        &subtitle_view.root,
        Some(ActivePage::Subtitles.stack_name()),
    );
    stack.add_named(&settings_view.root, Some(ActivePage::Settings.stack_name()));
    content_col.append(&stack);

    // Outer shell: top horizontal nav (when horizontal) + row(sidebar, content)
    let shell_col = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    shell_col.set_vexpand(true);
    shell_col.set_hexpand(true);
    shell_col.append(&horiz_nav);

    let body_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    body_row.set_vexpand(true);
    body_row.set_hexpand(true);
    body_row.append(&sidebar);
    body_row.append(&content_col);
    shell_col.append(&body_row);

    toolbar_view.set_content(Some(&shell_col));
    toast_overlay.set_child(Some(&toolbar_view));
    window.set_content(Some(&toast_overlay));

    // Sync sidebar sub-filters with views
    let v_queue_filters = Rc::new(v_queue_filters);
    let v_history_filters = Rc::new(v_history_filters);
    {
        let qf = v_queue_filters.clone();
        queue_view.set_on_filter_sync(Rc::new(move |cat| {
            highlight_subfilter(&qf, cat);
        }));
    }
    {
        let hf = v_history_filters.clone();
        history_view.set_on_filter_sync(Rc::new(move |cat| {
            highlight_subfilter(&hf, cat);
        }));
    }

    // Navigation switching (active-nav applies to unified nav_group rows for Queue & History)
    let active_page = Rc::new(RefCell::new(ActivePage::Queue));
    let nav_highlights: Rc<[(ActivePage, gtk4::Widget, gtk4::Widget)]> = Rc::new([
        (
            ActivePage::Queue,
            h_queue_btn.clone().upcast(),
            v_queue_row.clone().upcast(),
        ),
        (
            ActivePage::History,
            h_history_btn.clone().upcast(),
            v_history_row.clone().upcast(),
        ),
        (
            ActivePage::Subtitles,
            h_subs_btn.clone().upcast(),
            v_subs_btn.clone().upcast(),
        ),
        (
            ActivePage::Settings,
            h_settings_btn.clone().upcast(),
            v_settings_btn.clone().upcast(),
        ),
    ]);

    let switch_page = {
        let active_page = active_page.clone();
        let stack = stack.clone();
        let nav_highlights = nav_highlights.clone();
        let history_view = history_view.clone();

        Rc::new(move |page: ActivePage| {
            *active_page.borrow_mut() = page;
            stack.set_visible_child_name(page.stack_name());

            for (p, h_widget, v_widget) in nav_highlights.iter() {
                let is_cur = *p == page;
                if is_cur {
                    h_widget.add_css_class("active-nav");
                    v_widget.add_css_class("active-nav");
                } else {
                    h_widget.remove_css_class("active-nav");
                    v_widget.remove_css_class("active-nav");
                }
            }

            if page == ActivePage::History {
                history_view.refresh();
            }
        })
    };

    for (page, hbtn, vbtn) in [
        (ActivePage::Queue, &h_queue_btn, &v_queue_btn),
        (ActivePage::History, &h_history_btn, &v_history_btn),
        (ActivePage::Subtitles, &h_subs_btn, &v_subs_btn),
        (ActivePage::Settings, &h_settings_btn, &v_settings_btn),
    ] {
        let sw1 = switch_page.clone();
        hbtn.connect_clicked(move |_| sw1(page));
        let sw2 = switch_page.clone();
        vbtn.connect_clicked(move |_| sw2(page));
    }

    for (cat, btn) in v_queue_filters.iter() {
        let c = *cat;
        let qv = queue_view.clone();
        let sw = switch_page.clone();
        btn.connect_clicked(move |_| {
            sw(ActivePage::Queue);
            qv.set_filter(c);
        });
    }
    for (cat, btn) in v_history_filters.iter() {
        let c = *cat;
        let hv = history_view.clone();
        let sw = switch_page.clone();
        btn.connect_clicked(move |_| {
            sw(ActivePage::History);
            hv.set_filter(c);
        });
    }

    // Apply horizontal vs vertical layout
    let apply_nav_layout = {
        let sidebar = sidebar.clone();
        let horiz_nav = horiz_nav.clone();
        let queue_view = queue_view.clone();
        let history_view = history_view.clone();
        let settings_view = settings_view.clone();

        Rc::new(move |layout: &str| {
            let vertical = layout == "vertical";
            sidebar.set_visible(vertical);
            horiz_nav.set_visible(!vertical);
            queue_view.set_vertical_mode(vertical);
            history_view.set_vertical_mode(vertical);
            settings_view.sync_nav_layout(layout);
        })
    };

    apply_nav_layout(&init_settings.nav_layout);
    switch_page(ActivePage::Queue);

    // Toggle layout buttons
    {
        let core_c = core.clone();
        h_layout_btn.connect_clicked(move |_| {
            let mut s = core_c.settings.read().unwrap().clone();
            s.nav_layout = "vertical".to_string();
            let _ = core_c.save_settings(s);
        });
    }
    {
        let core_c = core.clone();
        v_layout_btn.connect_clicked(move |_| {
            let mut s = core_c.settings.read().unwrap().clone();
            s.nav_layout = "horizontal".to_string();
            let _ = core_c.save_settings(s);
        });
    }

    // Active download count badge updater
    let update_badges = {
        let queue_view = queue_view.clone();
        let h_badge = h_queue_badge.clone();
        let v_badge = v_queue_badge.clone();
        Rc::new(move || {
            let cnt = queue_view.active_count();
            for lbl in [&h_badge, &v_badge].into_iter().flatten() {
                if cnt > 0 {
                    lbl.set_text(&cnt.to_string());
                    lbl.set_visible(true);
                } else {
                    lbl.set_visible(false);
                }
            }
        })
    };

    // Pending component updates list for Update Banner button
    let pending_updates: Rc<RefCell<Vec<BinaryUpdateInfo>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let pending = pending_updates.clone();
        let core = core.clone();
        let banner = update_banner.clone();
        let toast = show_toast.clone();
        let i18n = i18n.clone();
        update_banner.connect_button_clicked(move |_| {
            let items: Vec<String> = pending.borrow().iter().map(|u| u.id.clone()).collect();
            if items.is_empty() {
                banner.set_revealed(false);
                return;
            }
            banner.set_button_label(None);
            banner.set_title(&i18n.borrow().t("updates.updating"));

            let events = core.events.clone();
            let (tx, rx_done) = async_channel::bounded::<Result<(), String>>(1);
            core.rt.spawn(async move {
                for id in items {
                    let res = match id.as_str() {
                        "ytdlp" => downloader::download_ytdlp(&events).await.map(|_| ()),
                        "ffmpeg" => downloader::download_ffmpeg(&events).await.map(|_| ()),
                        "aria2c" => downloader::download_aria2c(&events).await.map(|_| ()),
                        "whisper" => downloader::download_whisper_cpp(&events).await.map(|_| ()),
                        _ => Ok(()),
                    };
                    if let Err(e) = res {
                        let _ = tx.send(Err(e.to_string())).await;
                        return;
                    }
                }
                let _ = tx.send(Ok(())).await;
            });

            let banner_c = banner.clone();
            let toast_c = toast.clone();
            let i18n_c = i18n.clone();
            let pending_c = pending.clone();
            glib::spawn_future_local(async move {
                if let Ok(res) = rx_done.recv().await {
                    banner_c.set_revealed(false);
                    pending_c.borrow_mut().clear();
                    match res {
                        Ok(()) => toast_c(i18n_c.borrow().t("updates.update_success")),
                        Err(e) => toast_c(
                            i18n_c
                                .borrow()
                                .t_fmt("updates.update_failed", &[("error", &e)]),
                        ),
                    }
                }
            });
        });
    }

    // Startup background check: auto-install missing core binaries, or offer updates
    {
        let core_bg = core.clone();
        let (tx, rx_chk) = async_channel::bounded::<Vec<BinaryUpdateInfo>>(1);
        core.rt.spawn(async move {
            let settings = core_bg.settings.read().unwrap().clone();
            if let Ok(list) = downloader::check_binary_updates(&settings).await {
                let _ = tx.send(list).await;
            }
        });

        let core_ui = core.clone();
        let banner = update_banner.clone();
        let pending = pending_updates.clone();
        let toast = show_toast.clone();
        let i18n_c = i18n.clone();
        glib::spawn_future_local(async move {
            if let Ok(updates) = rx_chk.recv().await {
                let missing_req: Vec<BinaryUpdateInfo> = updates
                    .iter()
                    .filter(|u| u.is_required && u.is_missing)
                    .cloned()
                    .collect();

                if !missing_req.is_empty() {
                    let names: Vec<String> = missing_req.iter().map(|u| u.name.clone()).collect();
                    let names_joined = names.join(", ");
                    banner.set_title(&i18n_c.borrow().t_fmt(
                        "updates.installing_required",
                        &[("names", &names_joined)],
                    ));
                    banner.set_button_label(None);
                    banner.set_revealed(true);

                    let events = core_ui.events.clone();
                    let (dtx, drx) = async_channel::bounded::<Result<(), String>>(1);
                    core_ui.rt.spawn(async move {
                        for item in missing_req {
                            let res = match item.id.as_str() {
                                "ytdlp" => downloader::download_ytdlp(&events).await.map(|_| ()),
                                "ffmpeg" => downloader::download_ffmpeg(&events).await.map(|_| ()),
                                "aria2c" => downloader::download_aria2c(&events).await.map(|_| ()),
                                _ => Ok(()),
                            };
                            if let Err(e) = res {
                                let _ = dtx.send(Err(e.to_string())).await;
                                return;
                            }
                        }
                        let _ = dtx.send(Ok(())).await;
                    });

                    if let Ok(res) = drx.recv().await {
                        banner.set_revealed(false);
                        match res {
                            Ok(()) => toast(i18n_c.borrow().t("updates.setup_complete")),
                            Err(e) => toast(
                                i18n_c
                                    .borrow()
                                    .t_fmt("updates.setup_warning", &[("error", &e)]),
                            ),
                        }
                    }
                    return;
                }

                let avail: Vec<BinaryUpdateInfo> = updates
                    .into_iter()
                    .filter(|u| u.update_available)
                    .collect();
                if !avail.is_empty() {
                    let summary: Vec<String> = avail
                        .iter()
                        .map(|u| {
                            if let Some(ref lat) = u.latest_version {
                                format!("{} ({})", u.name, lat)
                            } else {
                                u.name.clone()
                            }
                        })
                        .collect();
                    *pending.borrow_mut() = avail;
                    let tr = i18n_c.borrow();
                    banner.set_title(&format!(
                        "{}: {}",
                        tr.t("updates.available_title"),
                        summary.join(", ")
                    ));
                    banner.set_button_label(Some(&tr.t("updates.update_now")));
                    banner.set_revealed(true);
                }
            }
        });
    }

    // Reactive AppEvent pump
    {
        let core = core.clone();
        let queue_view = queue_view.clone();
        let history_view = history_view.clone();
        let subtitle_view = subtitle_view.clone();
        let settings_view = settings_view.clone();
        let theme_ctrl = theme_ctrl.clone();
        let apply_nav_layout = apply_nav_layout.clone();
        let update_badges = update_badges.clone();
        let update_banner = update_banner.clone();
        let show_toast = show_toast.clone();
        let i18n = i18n.clone();

        glib::spawn_future_local(async move {
            while let Ok(event) = rx.recv().await {
                match event {
                    AppEvent::DownloadProgress(ev) => {
                        core.queue.update_progress(
                            &ev.id,
                            ev.percent,
                            ev.speed.clone(),
                            ev.eta.clone(),
                            ev.file_size.clone(),
                        );
                        queue_view.update_progress(&ev);
                    }
                    AppEvent::DownloadStage { id, stage } => {
                        core.queue.set_post_processing(&id);
                        queue_view.update_stage(&id, &stage);
                    }
                    AppEvent::DownloadComplete(ev) => {
                        queue_view.refresh();
                        history_view.refresh();
                        update_badges();
                        let name = std::path::Path::new(&ev.output_path)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or(ev.output_path);
                        show_toast(
                            i18n.borrow()
                                .t_fmt("queue.toast_complete", &[("name", &name)]),
                        );
                    }
                    AppEvent::DownloadError(ev) => {
                        queue_view.refresh();
                        update_badges();
                        show_toast(
                            i18n.borrow()
                                .t_fmt("queue.toast_failed", &[("error", &ev.message)]),
                        );
                    }
                    AppEvent::QueueChanged => {
                        queue_view.refresh();
                        update_badges();
                    }
                    AppEvent::BinaryProgress(ev) => {
                        settings_view.on_binary_progress(&ev);
                        subtitle_view.on_binary_progress(&ev);
                        if update_banner.is_revealed() && ev.percent < 100.0 {
                            update_banner.set_title(&ev.status);
                        }
                    }
                    AppEvent::BinariesUpdated => {
                        settings_view.refresh_versions();
                    }
                    AppEvent::SubtitleProgress(ev) => {
                        subtitle_view.on_progress(&ev);
                    }
                    AppEvent::SubtitleComplete(ev) => {
                        subtitle_view.on_complete(&ev);
                        show_toast(i18n.borrow().t("ai_subtitles.toast_complete"));
                    }
                    AppEvent::SubtitleError(ev) => {
                        subtitle_view.on_error(&ev);
                        show_toast(
                            i18n.borrow()
                                .t_fmt("ai_subtitles.toast_error", &[("error", &ev.error)]),
                        );
                    }
                    AppEvent::SettingsChanged => {
                        let s = core.settings.read().unwrap().clone();
                        i18n.borrow_mut().set_language(&s.language);
                        theme_ctrl.apply(&s);
                        apply_nav_layout(&s.nav_layout);
                    }
                }
            }
        });
    }

    window.present();
}

fn make_nav_button(
    icon_name: &str,
    label: &str,
    with_badge: bool,
    vertical: bool,
) -> (gtk4::Button, Option<gtk4::Label>) {
    let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 7);
    if !vertical {
        content.set_halign(gtk4::Align::Center);
    }
    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(15);
    let lbl = gtk4::Label::new(Some(label));
    if vertical {
        lbl.set_hexpand(true);
        lbl.set_halign(gtk4::Align::Start);
    }
    content.append(&icon);
    content.append(&lbl);

    let badge = if with_badge {
        let b = gtk4::Label::new(None);
        b.add_css_class("count-pill");
        b.set_visible(false);
        content.append(&b);
        Some(b)
    } else {
        None
    };

    let btn = gtk4::Button::builder()
        .child(&content)
        .valign(gtk4::Align::Center)
        .build();
    btn.add_css_class("alluvium-nav-btn");
    btn.add_css_class(if vertical {
        "nav-vertical"
    } else {
        "nav-horizontal"
    });
    (btn, badge)
}

fn make_vertical_group_nav(
    icon_name: &str,
    label: &str,
    with_badge: bool,
    chevron_tooltip: &str,
) -> (
    gtk4::Box,
    gtk4::Button,
    gtk4::Button,
    gtk4::Image,
    Option<gtk4::Label>,
) {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    row.add_css_class("alluvium-nav-group");

    let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 7);
    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(15);
    let lbl = gtk4::Label::new(Some(label));
    lbl.set_hexpand(true);
    lbl.set_halign(gtk4::Align::Start);
    content.append(&icon);
    content.append(&lbl);

    let badge = if with_badge {
        let b = gtk4::Label::new(None);
        b.add_css_class("count-pill");
        b.set_visible(false);
        content.append(&b);
        Some(b)
    } else {
        None
    };

    let main_btn = gtk4::Button::builder()
        .child(&content)
        .hexpand(true)
        .valign(gtk4::Align::Center)
        .build();
    main_btn.add_css_class("alluvium-nav-group-main");

    let chev_icon = gtk4::Image::from_icon_name("alluvium-chevron-right-symbolic");
    chev_icon.set_pixel_size(14);
    let chev_btn = gtk4::Button::builder()
        .child(&chev_icon)
        .tooltip_text(chevron_tooltip)
        .valign(gtk4::Align::Center)
        .build();
    chev_btn.add_css_class("alluvium-nav-group-chev");

    row.append(&main_btn);
    row.append(&chev_btn);
    (row, main_btn, chev_btn, chev_icon, badge)
}

fn build_sidebar_filters(i18n: &Rc<RefCell<I18n>>) -> Vec<(CategoryFilter, gtk4::Button)> {
    let tr = i18n.borrow();
    let defs = [
        (CategoryFilter::All, tr.t("categories.all")),
        (CategoryFilter::Video, tr.t("categories.video")),
        (CategoryFilter::Audio, tr.t("categories.audio")),
        (CategoryFilter::Torrent, tr.t("categories.torrent")),
    ];
    let mut out = Vec::with_capacity(4);
    for (cat, label) in defs {
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let icon = gtk4::Image::from_icon_name(cat.icon_name());
        icon.set_pixel_size(13);
        let lbl = gtk4::Label::new(Some(&label));
        lbl.set_halign(gtk4::Align::Start);
        row.append(&icon);
        row.append(&lbl);

        let btn = gtk4::Button::builder().child(&row).build();
        btn.add_css_class("alluvium-subfilter");
        if cat == CategoryFilter::All {
            btn.add_css_class("active-nav");
        }
        out.push((cat, btn));
    }
    out
}

fn highlight_subfilter(buttons: &[(CategoryFilter, gtk4::Button)], active: CategoryFilter) {
    for (cat, btn) in buttons {
        if *cat == active {
            btn.add_css_class("active-nav");
        } else {
            btn.remove_css_class("active-nav");
        }
    }
}
