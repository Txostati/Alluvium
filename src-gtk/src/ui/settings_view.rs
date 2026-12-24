use crate::core::types::{
    AppSettings, BinaryDownloadProgress, BinaryVersions, CookieConfig, CookieSource,
    HistoryRetention, SponsorBlockConfig, Theme,
};
use crate::core::{binary_manager, downloader, get_binaries_dir, AppCore};
use crate::i18n::{I18n, SUPPORTED_LANGUAGES};
use crate::ui::make_page_header;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

const ACCENT_OPTIONS: &[(&str, &str)] = &[
    ("blue", "settings.colors.blue"),
    ("turquoise", "settings.colors.turquoise"),
    ("violet", "settings.colors.violet"),
    ("emerald", "settings.colors.emerald"),
    ("rose", "settings.colors.rose"),
    ("amber", "settings.colors.amber"),
];

const RETENTION_OPTIONS: &[(&str, HistoryRetention)] = &[
    ("settings.history_retention_options.oneDay", HistoryRetention::OneDay),
    ("settings.history_retention_options.oneWeek", HistoryRetention::OneWeek),
    ("settings.history_retention_options.oneMonth", HistoryRetention::OneMonth),
    ("settings.history_retention_options.threeMonths", HistoryRetention::ThreeMonths),
    ("settings.history_retention_options.sixMonths", HistoryRetention::SixMonths),
    ("settings.history_retention_options.oneYear", HistoryRetention::OneYear),
    ("settings.history_retention_options.forever", HistoryRetention::Forever),
];

const VIDEO_CODEC_PREFS: &[(&str, Option<&str>)] = &[
    ("Any", None),
    ("H.264 / AVC", Some("h264")),
    ("VP9", Some("vp9")),
    ("AV1", Some("av1")),
    ("H.265 / HEVC", Some("hevc")),
];

const AUDIO_CODEC_PREFS: &[(&str, Option<&str>)] = &[
    ("Any", None),
    ("MP3", Some("mp3")),
    ("M4A (AAC)", Some("m4a")),
    ("Opus", Some("opus")),
    ("FLAC", Some("flac")),
    ("WAV", Some("wav")),
];

const SUB_FMT_PREFS: &[(&str, Option<&str>)] = &[
    ("Any", None),
    ("SRT", Some("srt")),
    ("VTT", Some("vtt")),
    ("ASS", Some("ass")),
];

const FPS_PREFS: &[(&str, Option<&str>)] = &[
    ("Any", None),
    ("60 FPS", Some("60")),
    ("30 FPS", Some("30")),
];

const COOKIE_BROWSERS: &[(&str, &str)] = &[
    ("none", "None"),
    ("firefox", "Firefox"),
    ("chrome", "Chrome"),
    ("brave", "Brave"),
    ("edge", "Edge"),
    ("safari", "Safari"),
    ("opera", "Opera"),
    ("vivaldi", "Vivaldi"),
    ("file", "cookies.txt File"),
];

const SB_CATEGORIES: &[(&str, &str)] = &[
    ("sponsor", "download.sponsor_block.sponsor"),
    ("intro", "download.sponsor_block.intro"),
    ("outro", "download.sponsor_block.outro"),
    ("selfpromo", "download.sponsor_block.selfpromo"),
    ("interaction", "download.sponsor_block.interaction"),
    ("music_offtopic", "download.sponsor_block.music_offtopic"),
    ("preview", "download.sponsor_block.preview"),
    ("filler", "download.sponsor_block.filler"),
];

type SettingUpdater = Rc<dyn Fn(Box<dyn FnOnce(&mut AppSettings)>)>;

#[derive(Clone)]
pub struct SettingsView {
    pub root: gtk4::Box,
    core: Arc<AppCore>,
    i18n: Rc<RefCell<I18n>>,
    nav_layout_row: adw::ComboRow,
    syncing_nav: Rc<Cell<bool>>,
    ytdlp_status: gtk4::Label,
    ffmpeg_status: gtk4::Label,
    ffprobe_status: gtk4::Label,
    aria2c_status: gtk4::Label,
    whisper_status: gtk4::Label,
    ytdlp_btn: gtk4::Button,
    ffmpeg_btn: gtk4::Button,
    aria2c_btn: gtk4::Button,
    whisper_btn: gtk4::Button,
    bin_progress_box: gtk4::Box,
    bin_progress_lbl: gtk4::Label,
    bin_progress_bar: gtk4::ProgressBar,
}

impl SettingsView {
    pub fn new(
        window: adw::ApplicationWindow,
        core: Arc<AppCore>,
        i18n: Rc<RefCell<I18n>>,
        on_toast: Rc<dyn Fn(String)>,
    ) -> Self {
        let t = |key: &str| i18n.borrow().t(key);
        let init_settings = core.settings.read().unwrap().clone();
        let syncing = Rc::new(Cell::new(true));
        let syncing_nav = Rc::new(Cell::new(false));

        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);

        let (header, _, _, _) = make_page_header("alluvium-settings-symbolic", &t("settings.title"));

        let save_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let save_icon = gtk4::Image::from_icon_name("alluvium-save-symbolic");
        save_icon.set_pixel_size(14);
        save_content.append(&save_icon);
        save_content.append(&gtk4::Label::new(Some(&t("common.save"))));
        let save_btn = gtk4::Button::builder()
            .child(&save_content)
            .valign(gtk4::Align::Center)
            .build();
        save_btn.add_css_class("alluvium-primary-btn");
        header.append(&save_btn);
        root.append(&header);

        // 6-tab responsive wrap bar (no ScrolledWindow -> zero scrollbar overlap or vertical clipping)
        let tab_bar = adw::WrapBox::builder()
            .child_spacing(4)
            .line_spacing(4)
            .margin_start(20)
            .margin_end(20)
            .margin_top(2)
            .margin_bottom(8)
            .vexpand(false)
            .build();

        let tabs = [
            ("general", "alluvium-settings-symbolic", t("settings.tabs.general")),
            ("downloads", "alluvium-download-symbolic", t("settings.tabs.downloads")),
            ("connection", "alluvium-globe-symbolic", t("settings.tabs.connection")),
            ("converter", "alluvium-wrench-symbolic", t("settings.tabs.converter")),
            ("sponsorblock", "alluvium-shield-symbolic", t("settings.tabs.sponsorblock")),
            ("binaries", "alluvium-cpu-symbolic", t("settings.tabs.binaries")),
        ];

        let stack = gtk4::Stack::new();
        stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
        stack.set_transition_duration(140);
        stack.set_hhomogeneous(false);
        stack.set_vhomogeneous(false);
        stack.set_vexpand(true);

        let mut tab_buttons: Vec<(String, gtk4::Button)> = Vec::with_capacity(6);
        for (idx, (id, icon_name, label)) in tabs.iter().enumerate() {
            let tab_inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
            let icon = gtk4::Image::from_icon_name(icon_name);
            icon.set_pixel_size(13);
            tab_inner.append(&icon);
            tab_inner.append(&gtk4::Label::new(Some(label)));

            let btn = gtk4::Button::builder()
                .child(&tab_inner)
                .valign(gtk4::Align::Center)
                .build();
            btn.add_css_class("alluvium-filter-tab");
            if idx == 0 {
                btn.add_css_class("active-tab");
            }
            tab_bar.append(&btn);
            tab_buttons.push(((*id).to_string(), btn));
        }
        let tab_buttons = Rc::new(tab_buttons);
        for (id, btn) in tab_buttons.iter() {
            let stack_c = stack.clone();
            let all_btns = tab_buttons.clone();
            let target = id.clone();
            btn.connect_clicked(move |_| {
                stack_c.set_visible_child_name(&target);
                for (oid, obtn) in all_btns.iter() {
                    if oid == &target {
                        obtn.add_css_class("active-tab");
                    } else {
                        obtn.remove_css_class("active-tab");
                    }
                }
            });
        }
        root.append(&tab_bar);

        // Helper closure to mutate and save settings
        let update_setting: SettingUpdater = {
            let core = core.clone();
            let syncing = syncing.clone();
            Rc::new(move |f: Box<dyn FnOnce(&mut AppSettings)>| {
                if syncing.get() {
                    return;
                }
                let mut s = core.settings.read().unwrap().clone();
                f(&mut s);
                let _ = core.save_settings(s);
            })
        };

        // ─── TAB 1: GENERAL ───────────────────────────────────────────────
        let general_box = make_tab_page(&stack, "general");

        let appear_group = adw::PreferencesGroup::builder()
            .title(t("settings.tabs.general"))
            .build();
        let dir_row = adw::ActionRow::builder()
            .title(t("settings.general.output_dir"))
            .subtitle(&init_settings.output_dir)
            .subtitle_lines(1)
            .build();
        let dir_btn = gtk4::Button::builder()
            .label(t("common.browse"))
            .valign(gtk4::Align::Center)
            .build();
        dir_btn.add_css_class("alluvium-secondary-btn");
        dir_row.add_suffix(&dir_btn);
        appear_group.add(&dir_row);

        {
            let win = window.clone();
            let row = dir_row.clone();
            let upd = update_setting.clone();
            let dir_title = t("settings.general.output_dir");
            dir_btn.connect_clicked(move |_| {
                let fd = gtk4::FileDialog::builder()
                    .title(&dir_title)
                    .build();
                let row = row.clone();
                let upd = upd.clone();
                fd.select_folder(Some(&win), gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res {
                        if let Some(path) = file.path() {
                            let p = path.to_string_lossy().to_string();
                            row.set_subtitle(&p);
                            upd(Box::new(move |s| s.output_dir = p));
                        }
                    }
                });
            });
        }

        let theme_model = gtk4::StringList::new(&[
            &t("settings.general.theme_system"),
            &t("settings.general.theme_dark"),
            &t("settings.general.theme_light"),
        ]);
        let theme_row = adw::ComboRow::builder()
            .title(t("settings.general.theme"))
            .model(&theme_model)
            .selected(match init_settings.theme {
                Theme::System => 0,
                Theme::Dark => 1,
                Theme::Light => 2,
            })
            .build();
        {
            let upd = update_setting.clone();
            theme_row.connect_selected_notify(move |r| {
                let theme = match r.selected() {
                    1 => Theme::Dark,
                    2 => Theme::Light,
                    _ => Theme::System,
                };
                upd(Box::new(move |s| s.theme = theme));
            });
        }
        appear_group.add(&theme_row);

        let accent_labels: Vec<String> = ACCENT_OPTIONS.iter().map(|(_, k)| t(k)).collect();
        let accent_refs: Vec<&str> = accent_labels.iter().map(|s| s.as_str()).collect();
        let accent_idx = ACCENT_OPTIONS
            .iter()
            .position(|(id, _)| *id == init_settings.accent_color)
            .unwrap_or(0) as u32;
        let accent_row = adw::ComboRow::builder()
            .title(t("settings.general.accent_color"))
            .model(&gtk4::StringList::new(&accent_refs))
            .selected(accent_idx)
            .build();
        {
            let upd = update_setting.clone();
            accent_row.connect_selected_notify(move |r| {
                if let Some((id, _)) = ACCENT_OPTIONS.get(r.selected() as usize) {
                    let color = (*id).to_string();
                    upd(Box::new(move |s| s.accent_color = color));
                }
            });
        }
        appear_group.add(&accent_row);

        let nav_model = gtk4::StringList::new(&[
            &t("settings.general.nav_horizontal"),
            &t("settings.general.nav_vertical"),
        ]);
        let nav_layout_row = adw::ComboRow::builder()
            .title(t("settings.general.nav_layout"))
            .subtitle(t("settings.general.nav_layout_hint"))
            .subtitle_lines(2)
            .model(&nav_model)
            .selected(if init_settings.nav_layout == "vertical" {
                1
            } else {
                0
            })
            .build();
        {
            let upd = update_setting.clone();
            let snav = syncing_nav.clone();
            nav_layout_row.connect_selected_notify(move |r| {
                if snav.get() {
                    return;
                }
                let layout = if r.selected() == 1 {
                    "vertical".to_string()
                } else {
                    "horizontal".to_string()
                };
                upd(Box::new(move |s| s.nav_layout = layout));
            });
        }
        appear_group.add(&nav_layout_row);

        let lang_names: Vec<&str> = SUPPORTED_LANGUAGES.iter().map(|(_, n)| *n).collect();
        let lang_idx = SUPPORTED_LANGUAGES
            .iter()
            .position(|(code, _)| *code == init_settings.language)
            .unwrap_or(0) as u32;
        let lang_row = adw::ComboRow::builder()
            .title(t("settings.general.language"))
            .model(&gtk4::StringList::new(&lang_names))
            .selected(lang_idx)
            .build();
        {
            let upd = update_setting.clone();
            let toast = on_toast.clone();
            lang_row.connect_selected_notify(move |r| {
                if let Some((code, _)) = SUPPORTED_LANGUAGES.get(r.selected() as usize) {
                    let lang = (*code).to_string();
                    upd(Box::new(move |s| s.language = lang));
                    toast("Language updated (restart app to translate all labels)".to_string());
                }
            });
        }
        appear_group.add(&lang_row);
        let sw_prevent_suspend = adw::SwitchRow::builder()
            .title(t("settings.general.prevent_suspend"))
            .subtitle(t("settings.general.prevent_suspend_hint"))
            .active(init_settings.prevent_suspend)
            .build();
        {
            let upd = update_setting.clone();
            sw_prevent_suspend.connect_active_notify(move |r| {
                let a = r.is_active();
                upd(Box::new(move |s| s.prevent_suspend = a));
            });
        }
        appear_group.add(&sw_prevent_suspend);

        let ret_labels: Vec<String> = RETENTION_OPTIONS.iter().map(|(k, _)| t(k)).collect();
        let ret_refs: Vec<&str> = ret_labels.iter().map(|s| s.as_str()).collect();
        let ret_idx = RETENTION_OPTIONS
            .iter()
            .position(|(_, v)| *v == init_settings.history_retention)
            .unwrap_or(1) as u32;
        let ret_row = adw::ComboRow::builder()
            .title(t("settings.general.history_retention"))
            .subtitle(t("settings.general.history_retention_hint"))
            .model(&gtk4::StringList::new(&ret_refs))
            .selected(ret_idx)
            .build();
        {
            let upd = update_setting.clone();
            ret_row.connect_selected_notify(move |r| {
                if let Some((_, val)) = RETENTION_OPTIONS.get(r.selected() as usize) {
                    let v = val.clone();
                    upd(Box::new(move |s| s.history_retention = v));
                }
            });
        }
        appear_group.add(&ret_row);

        let sw_preview = adw::SwitchRow::builder()
            .title(t("settings.general.receive_preview"))
            .subtitle(t("settings.general.receive_preview_hint"))
            .active(init_settings.receive_preview_updates)
            .build();
        {
            let upd = update_setting.clone();
            sw_preview.connect_active_notify(move |r| {
                let a = r.is_active();
                upd(Box::new(move |s| s.receive_preview_updates = a));
            });
        }
        appear_group.add(&sw_preview);
        general_box.append(&appear_group);

        let conc_group = adw::PreferencesGroup::builder()
            .title(t("settings.general.downloads_concurrency"))
            .build();
        let max_conc_row = adw::SpinRow::with_range(1.0, 10.0, 1.0);
        max_conc_row.set_title(&t("settings.general.max_concurrent"));
        max_conc_row.set_value(init_settings.max_concurrent.clamp(1, 10) as f64);
        {
            let upd = update_setting.clone();
            max_conc_row.connect_value_notify(move |r| {
                let v = (r.value() as u32).clamp(1, 10);
                upd(Box::new(move |s| s.max_concurrent = v));
            });
        }
        conc_group.add(&max_conc_row);

        let frag_conc_row = adw::SpinRow::with_range(1.0, 32.0, 1.0);
        frag_conc_row.set_title(&t("settings.general.fragment_concurrency"));
        frag_conc_row.set_value(init_settings.fragment_concurrency.clamp(1, 32) as f64);
        {
            let upd = update_setting.clone();
            frag_conc_row.connect_value_notify(move |r| {
                let v = (r.value() as u32).clamp(1, 32);
                upd(Box::new(move |s| s.fragment_concurrency = v));
            });
        }
        conc_group.add(&frag_conc_row);

        let filename_tmpl_row = adw::EntryRow::builder()
            .title(t("settings.general.filename_template"))
            .text(&init_settings.write_filename_template)
            .build();
        conc_group.add(&filename_tmpl_row);
        general_box.append(&conc_group);

        // ─── TAB 2: DOWNLOADS ─────────────────────────────────────────────
        let downloads_box = make_tab_page(&stack, "downloads");

        let fh_group = adw::PreferencesGroup::builder()
            .title(t("settings.downloads.file_handling"))
            .build();
        let sw_overwrite = adw::SwitchRow::builder()
            .title(t("settings.downloads.overwrite_existing"))
            .active(init_settings.overwrite_existing)
            .build();
        let sw_limit_chars = adw::SwitchRow::builder()
            .title(t("settings.downloads.limit_filename"))
            .subtitle(t("settings.downloads.limit_filename_hint"))
            .active(init_settings.limit_filename_characters)
            .build();
        let sw_media_id = adw::SwitchRow::builder()
            .title(t("settings.downloads.include_media_id"))
            .subtitle(t("settings.downloads.include_media_id_hint"))
            .active(init_settings.include_media_id)
            .build();
        let sw_part_files = adw::SwitchRow::builder()
            .title(t("settings.downloads.use_part_files"))
            .subtitle(t("settings.downloads.use_part_files_hint"))
            .active(init_settings.use_part_files)
            .build();

        bind_switch(&sw_overwrite, &update_setting, |s, v| s.overwrite_existing = v);
        bind_switch(&sw_limit_chars, &update_setting, |s, v| s.limit_filename_characters = v);
        bind_switch(&sw_media_id, &update_setting, |s, v| s.include_media_id = v);
        bind_switch(&sw_part_files, &update_setting, |s, v| s.use_part_files = v);

        for r in [&sw_overwrite, &sw_limit_chars, &sw_media_id, &sw_part_files] {
            fh_group.add(r);
        }
        downloads_box.append(&fh_group);

        let pref_group = adw::PreferencesGroup::builder()
            .title(t("settings.downloads.default_preferences"))
            .build();

        let any_lbl = t("settings.downloads.any");
        let vcodec_names: Vec<&str> = VIDEO_CODEC_PREFS
            .iter()
            .map(|(n, v)| if v.is_none() { any_lbl.as_str() } else { *n })
            .collect();
        let vcodec_idx = VIDEO_CODEC_PREFS
            .iter()
            .position(|(_, v)| *v == init_settings.preferred_video_codec.as_deref())
            .unwrap_or(0) as u32;
        let pref_vcodec_row = adw::ComboRow::builder()
            .title(t("settings.downloads.preferred_video_codec"))
            .subtitle(t("settings.downloads.preferred_video_codec_hint"))
            .model(&gtk4::StringList::new(&vcodec_names))
            .selected(vcodec_idx)
            .build();
        {
            let upd = update_setting.clone();
            pref_vcodec_row.connect_selected_notify(move |r| {
                let val = VIDEO_CODEC_PREFS
                    .get(r.selected() as usize)
                    .and_then(|(_, v)| v.map(|s| s.to_string()));
                upd(Box::new(move |s| s.preferred_video_codec = val));
            });
        }
        pref_group.add(&pref_vcodec_row);

        let acodec_names: Vec<&str> = AUDIO_CODEC_PREFS
            .iter()
            .map(|(n, v)| if v.is_none() { any_lbl.as_str() } else { *n })
            .collect();
        let acodec_idx = AUDIO_CODEC_PREFS
            .iter()
            .position(|(_, v)| *v == init_settings.preferred_audio_codec.as_deref())
            .unwrap_or(0) as u32;
        let pref_acodec_row = adw::ComboRow::builder()
            .title(t("settings.downloads.preferred_audio_codec"))
            .subtitle(t("settings.downloads.preferred_audio_codec_hint"))
            .model(&gtk4::StringList::new(&acodec_names))
            .selected(acodec_idx)
            .build();
        {
            let upd = update_setting.clone();
            pref_acodec_row.connect_selected_notify(move |r| {
                let val = AUDIO_CODEC_PREFS
                    .get(r.selected() as usize)
                    .and_then(|(_, v)| v.map(|s| s.to_string()));
                upd(Box::new(move |s| s.preferred_audio_codec = val));
            });
        }
        pref_group.add(&pref_acodec_row);

        let sfmt_names: Vec<&str> = SUB_FMT_PREFS
            .iter()
            .map(|(n, v)| if v.is_none() { any_lbl.as_str() } else { *n })
            .collect();
        let sfmt_idx = SUB_FMT_PREFS
            .iter()
            .position(|(_, v)| *v == init_settings.preferred_subtitle_format.as_deref())
            .unwrap_or(0) as u32;
        let pref_sfmt_row = adw::ComboRow::builder()
            .title(t("settings.downloads.preferred_subtitle_format"))
            .subtitle(t("settings.downloads.preferred_subtitle_format_hint"))
            .model(&gtk4::StringList::new(&sfmt_names))
            .selected(sfmt_idx)
            .build();
        {
            let upd = update_setting.clone();
            pref_sfmt_row.connect_selected_notify(move |r| {
                let val = SUB_FMT_PREFS
                    .get(r.selected() as usize)
                    .and_then(|(_, v)| v.map(|s| s.to_string()));
                upd(Box::new(move |s| s.preferred_subtitle_format = val));
            });
        }
        pref_group.add(&pref_sfmt_row);

        let fps_names: Vec<&str> = FPS_PREFS
            .iter()
            .map(|(n, v)| if v.is_none() { any_lbl.as_str() } else { *n })
            .collect();
        let fps_idx = FPS_PREFS
            .iter()
            .position(|(_, v)| *v == init_settings.preferred_frame_rate.as_deref())
            .unwrap_or(0) as u32;
        let pref_fps_row = adw::ComboRow::builder()
            .title(t("settings.downloads.preferred_frame_rate"))
            .subtitle(t("settings.downloads.preferred_frame_rate_hint"))
            .model(&gtk4::StringList::new(&fps_names))
            .selected(fps_idx)
            .build();
        {
            let upd = update_setting.clone();
            pref_fps_row.connect_selected_notify(move |r| {
                let val = FPS_PREFS
                    .get(r.selected() as usize)
                    .and_then(|(_, v)| v.map(|s| s.to_string()));
                upd(Box::new(move |s| s.preferred_frame_rate = val));
            });
        }
        pref_group.add(&pref_fps_row);

        let sw_auto_subs = adw::SwitchRow::builder()
            .title(t("settings.downloads.include_auto_subs"))
            .subtitle(t("settings.downloads.include_auto_subs_hint"))
            .active(init_settings.include_auto_generated_subs)
            .build();
        let sw_super_res = adw::SwitchRow::builder()
            .title(t("settings.downloads.include_super_resolution"))
            .subtitle(t("settings.downloads.include_super_resolution_hint"))
            .active(init_settings.include_super_resolution)
            .build();
        bind_switch(&sw_auto_subs, &update_setting, |s, v| s.include_auto_generated_subs = v);
        bind_switch(&sw_super_res, &update_setting, |s, v| s.include_super_resolution = v);
        pref_group.add(&sw_auto_subs);
        pref_group.add(&sw_super_res);
        downloads_box.append(&pref_group);

        // ─── TAB 3: CONNECTION ────────────────────────────────────────────
        let conn_box = make_tab_page(&stack, "connection");

        let net_group = adw::PreferencesGroup::builder()
            .title(t("settings.connection.description"))
            .build();
        let proxy_row = adw::EntryRow::builder()
            .title(t("settings.network.proxy"))
            .text(init_settings.proxy.as_deref().unwrap_or(""))
            .build();
        let speed_limit_row = adw::EntryRow::builder()
            .title(t("settings.network.speed_limit"))
            .text(init_settings.speed_limit.as_deref().unwrap_or(""))
            .build();
        let sw_rate_limit = adw::SwitchRow::builder()
            .title(t("settings.network.rate_limit"))
            .active(init_settings.rate_limit_requests)
            .build();
        bind_switch(&sw_rate_limit, &update_setting, |s, v| s.rate_limit_requests = v);
        net_group.add(&proxy_row);
        net_group.add(&speed_limit_row);
        net_group.add(&sw_rate_limit);
        conn_box.append(&net_group);

        // Cookies group
        let cookie_group = adw::PreferencesGroup::builder()
            .title(t("download.cookies.label"))
            .description(t("download.cookies.browser_hint"))
            .build();
        let none_lbl = t("common.none");
        let cookie_names: Vec<&str> = COOKIE_BROWSERS
            .iter()
            .map(|(id, n)| if *id == "none" { none_lbl.as_str() } else { *n })
            .collect();
        let (cookie_idx, cookie_file_init) = match &init_settings.cookies {
            None => (0u32, String::new()),
            Some(c) => match &c.source {
                CookieSource::Browser(b) => {
                    let idx = COOKIE_BROWSERS
                        .iter()
                        .position(|(id, _)| id.eq_ignore_ascii_case(b))
                        .unwrap_or(0) as u32;
                    (idx, String::new())
                }
                CookieSource::File(f) => ((COOKIE_BROWSERS.len() - 1) as u32, f.clone()),
            },
        };
        let cookie_row = adw::ComboRow::builder()
            .title(t("download.cookies.from_browser"))
            .model(&gtk4::StringList::new(&cookie_names))
            .selected(cookie_idx)
            .build();
        let cookie_file_row = adw::EntryRow::builder()
            .title(t("download.cookies.from_file"))
            .text(&cookie_file_init)
            .visible(cookie_idx as usize == COOKIE_BROWSERS.len() - 1)
            .build();
        let cookie_browse_btn = gtk4::Button::builder()
            .icon_name("alluvium-folder-open-symbolic")
            .valign(gtk4::Align::Center)
            .tooltip_text(t("common.browse"))
            .build();
        cookie_file_row.add_suffix(&cookie_browse_btn);

        {
            let win = window.clone();
            let cf = cookie_file_row.clone();
            let upd = update_setting.clone();
            let cookie_title = t("download.cookies.from_file");
            cookie_browse_btn.connect_clicked(move |_| {
                let fd = gtk4::FileDialog::builder().title(&cookie_title).build();
                let cf = cf.clone();
                let upd = upd.clone();
                fd.open(Some(&win), gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res {
                        if let Some(path) = file.path() {
                            let p = path.to_string_lossy().to_string();
                            cf.set_text(&p);
                            upd(Box::new(move |s| {
                                s.cookies = Some(CookieConfig {
                                    source: CookieSource::File(p),
                                });
                            }));
                        }
                    }
                });
            });
        }
        {
            let cf = cookie_file_row.clone();
            let upd = update_setting.clone();
            cookie_row.connect_selected_notify(move |r| {
                let idx = r.selected() as usize;
                let (id, _) = COOKIE_BROWSERS.get(idx).copied().unwrap_or(("none", "None"));
                let is_file = id == "file";
                cf.set_visible(is_file);
                let file_text = cf.text().trim().to_string();
                let new_cookie = match id {
                    "none" => None,
                    "file" => {
                        if file_text.is_empty() {
                            None
                        } else {
                            Some(CookieConfig {
                                source: CookieSource::File(file_text),
                            })
                        }
                    }
                    browser => Some(CookieConfig {
                        source: CookieSource::Browser(browser.to_string()),
                    }),
                };
                upd(Box::new(move |s| s.cookies = new_cookie));
            });
        }
        cookie_group.add(&cookie_row);
        cookie_group.add(&cookie_file_row);
        conn_box.append(&cookie_group);

        // aria2c group
        let aria_group = adw::PreferencesGroup::builder()
            .title("aria2c")
            .description(t("settings.connection.aria2c_description"))
            .build();
        let sw_aria2c = adw::SwitchRow::builder()
            .title(t("settings.connection.use_aria2c"))
            .active(init_settings.use_aria2c)
            .build();
        bind_switch(&sw_aria2c, &update_setting, |s, v| s.use_aria2c = v);

        let aria_conn_row = adw::SpinRow::with_range(1.0, 16.0, 1.0);
        aria_conn_row.set_title(&t("settings.connection.aria2c_max_connections"));
        aria_conn_row.set_value(init_settings.aria2c_max_connections.clamp(1, 16) as f64);
        {
            let upd = update_setting.clone();
            aria_conn_row.connect_value_notify(move |r| {
                let v = (r.value() as u32).clamp(1, 16);
                upd(Box::new(move |s| s.aria2c_max_connections = v));
            });
        }

        let aria_split_row = adw::SpinRow::with_range(1.0, 100.0, 1.0);
        aria_split_row.set_title(&t("settings.connection.aria2c_min_split_size"));
        aria_split_row.set_subtitle(&t("settings.connection.aria2c_min_split_size_hint"));
        aria_split_row.set_value(init_settings.aria2c_min_split_size.clamp(1, 100) as f64);
        {
            let upd = update_setting.clone();
            aria_split_row.connect_value_notify(move |r| {
                let v = (r.value() as u32).clamp(1, 100);
                upd(Box::new(move |s| s.aria2c_min_split_size = v));
            });
        }

        aria_group.add(&sw_aria2c);
        aria_group.add(&aria_conn_row);
        aria_group.add(&aria_split_row);
        conn_box.append(&aria_group);

        // Advanced yt-dlp args
        let adv_group = adw::PreferencesGroup::builder()
            .title(t("settings.connection.advanced"))
            .description(t("settings.connection.advanced_description"))
            .build();
        let disc_args_row = adw::EntryRow::builder()
            .title(t("settings.connection.discovery_args"))
            .text(init_settings.ytdlp_discovery_args.as_deref().unwrap_or(""))
            .build();
        let dl_args_row = adw::EntryRow::builder()
            .title(t("settings.connection.download_args"))
            .text(init_settings.ytdlp_download_args.as_deref().unwrap_or(""))
            .build();
        adv_group.add(&disc_args_row);
        adv_group.add(&dl_args_row);
        conn_box.append(&adv_group);

        // ─── TAB 4: CONVERTER ─────────────────────────────────────────────
        let conv_box = make_tab_page(&stack, "converter");
        let conv_group = adw::PreferencesGroup::builder()
            .title(t("settings.converter.description"))
            .build();

        let sw_c_meta = adw::SwitchRow::builder()
            .title(t("download.metadata.embed_metadata"))
            .active(init_settings.default_metadata.embed_metadata)
            .build();
        let sw_c_remove_src = adw::SwitchRow::builder()
            .title(t("settings.converter.remove_source_data"))
            .subtitle(t("settings.converter.remove_source_data_hint"))
            .active(init_settings.remove_source_data)
            .build();
        let sw_c_thumb = adw::SwitchRow::builder()
            .title(t("download.metadata.embed_thumbnail"))
            .active(init_settings.default_metadata.embed_thumbnail)
            .build();
        let sw_c_crop = adw::SwitchRow::builder()
            .title(t("settings.converter.crop_audio_thumbnails"))
            .subtitle(t("settings.converter.crop_audio_thumbnails_hint"))
            .active(init_settings.crop_audio_thumbnails)
            .build();
        let sw_c_chapters = adw::SwitchRow::builder()
            .title(t("download.metadata.embed_chapters"))
            .active(init_settings.default_metadata.embed_chapters)
            .build();
        let sw_c_embed_subs = adw::SwitchRow::builder()
            .title(t("settings.converter.embed_subtitles"))
            .subtitle(t("settings.converter.embed_subtitles_hint"))
            .active(init_settings.embed_subtitles_default)
            .build();
        let sw_c_split = adw::SwitchRow::builder()
            .title(t("download.metadata.split_chapters"))
            .subtitle(t("download.metadata.split_chapters_hint"))
            .active(init_settings.default_metadata.split_chapters)
            .build();
        let sw_c_exp_thumb = adw::SwitchRow::builder()
            .title(t("download.metadata.export_thumbnail"))
            .active(init_settings.default_metadata.export_thumbnail)
            .build();
        let sw_c_exp_desc = adw::SwitchRow::builder()
            .title(t("download.metadata.export_description"))
            .active(init_settings.default_metadata.export_description)
            .build();
        let sw_c_exp_json = adw::SwitchRow::builder()
            .title(t("download.metadata.export_info_json"))
            .active(init_settings.default_metadata.export_info_json)
            .build();

        bind_switch(&sw_c_meta, &update_setting, |s, v| s.default_metadata.embed_metadata = v);
        bind_switch(&sw_c_remove_src, &update_setting, |s, v| s.remove_source_data = v);
        bind_switch(&sw_c_thumb, &update_setting, |s, v| s.default_metadata.embed_thumbnail = v);
        bind_switch(&sw_c_crop, &update_setting, |s, v| s.crop_audio_thumbnails = v);
        bind_switch(&sw_c_chapters, &update_setting, |s, v| s.default_metadata.embed_chapters = v);
        bind_switch(&sw_c_embed_subs, &update_setting, |s, v| s.embed_subtitles_default = v);
        bind_switch(&sw_c_split, &update_setting, |s, v| s.default_metadata.split_chapters = v);
        bind_switch(&sw_c_exp_thumb, &update_setting, |s, v| s.default_metadata.export_thumbnail = v);
        bind_switch(&sw_c_exp_desc, &update_setting, |s, v| s.default_metadata.export_description = v);
        bind_switch(&sw_c_exp_json, &update_setting, |s, v| s.default_metadata.export_info_json = v);

        for r in [
            &sw_c_meta,
            &sw_c_remove_src,
            &sw_c_thumb,
            &sw_c_crop,
            &sw_c_chapters,
            &sw_c_embed_subs,
            &sw_c_split,
            &sw_c_exp_thumb,
            &sw_c_exp_desc,
            &sw_c_exp_json,
        ] {
            conv_group.add(r);
        }

        let threads_row = adw::SpinRow::with_range(0.0, 32.0, 1.0);
        threads_row.set_title(&t("settings.converter.ffmpeg_threads"));
        threads_row.set_subtitle(&t("settings.converter.ffmpeg_threads_hint"));
        threads_row.set_value(init_settings.ffmpeg_threads.min(32) as f64);
        {
            let upd = update_setting.clone();
            threads_row.connect_value_notify(move |r| {
                let v = (r.value() as u32).min(32);
                upd(Box::new(move |s| s.ffmpeg_threads = v));
            });
        }
        conv_group.add(&threads_row);
        conv_box.append(&conv_group);

        // ─── TAB 5: SPONSORBLOCK ──────────────────────────────────────────
        let sb_box = make_tab_page(&stack, "sponsorblock");
        let sb_group = adw::PreferencesGroup::builder()
            .title(t("settings.sponsorblock.categories"))
            .description(t("settings.sponsorblock.description"))
            .build();

        let sb_choices = [
            t("common.none"),
            t("settings.sponsorblock.action_remove"),
            t("settings.sponsorblock.action_mark"),
        ];
        let sb_refs: Vec<&str> = sb_choices.iter().map(|s| s.as_str()).collect();

        for (cat_id, i18n_key) in SB_CATEGORIES {
            let init_sel = if let Some(ref sb) = init_settings.sponsor_block_default {
                if sb.remove_categories.iter().any(|c| c == cat_id) {
                    1
                } else if sb.mark_categories.iter().any(|c| c == cat_id) {
                    2
                } else {
                    0
                }
            } else {
                0
            };
            let row = adw::ComboRow::builder()
                .title(t(i18n_key))
                .model(&gtk4::StringList::new(&sb_refs))
                .selected(init_sel)
                .build();
            let upd = update_setting.clone();
            let cid = (*cat_id).to_string();
            row.connect_selected_notify(move |r| {
                let mode = r.selected();
                let cid = cid.clone();
                upd(Box::new(move |s| {
                    let mut cfg = s.sponsor_block_default.clone().unwrap_or(SponsorBlockConfig {
                        remove_categories: Vec::new(),
                        mark_categories: Vec::new(),
                    });
                    cfg.remove_categories.retain(|c| c != &cid);
                    cfg.mark_categories.retain(|c| c != &cid);
                    if mode == 1 {
                        cfg.remove_categories.push(cid);
                    } else if mode == 2 {
                        cfg.mark_categories.push(cid);
                    }
                    if cfg.remove_categories.is_empty() && cfg.mark_categories.is_empty() {
                        s.sponsor_block_default = None;
                    } else {
                        s.sponsor_block_default = Some(cfg);
                    }
                }));
            });
            sb_group.add(&row);
        }
        sb_box.append(&sb_group);

        // ─── TAB 6: BINARIES ──────────────────────────────────────────────
        let bin_box = make_tab_page(&stack, "binaries");

        let bin_status_group = adw::PreferencesGroup::builder()
            .title(t("settings.binaries.installed_components"))
            .description(t("settings.binaries.installed_components_hint"))
            .build();

        let bin_actions_hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let check_upd_btn = gtk4::Button::builder()
            .label(t("updates.check_updates"))
            .valign(gtk4::Align::Center)
            .build();
        check_upd_btn.add_css_class("alluvium-secondary-btn");
        let check_ver_btn = gtk4::Button::builder()
            .label(t("settings.binaries.check_versions"))
            .valign(gtk4::Align::Center)
            .build();
        check_ver_btn.add_css_class("alluvium-secondary-btn");
        bin_actions_hdr.append(&check_upd_btn);
        bin_actions_hdr.append(&check_ver_btn);
        bin_status_group.set_header_suffix(Some(&bin_actions_hdr));

        let checking_lbl = t("settings.binaries.checking");
        let (ytdlp_row, ytdlp_status, ytdlp_inst_btn) =
            make_binary_row("yt-dlp", Some(&t("updates.install")), &checking_lbl);
        let (ffmpeg_row, ffmpeg_status, ffmpeg_inst_btn) =
            make_binary_row("FFmpeg", Some(&t("updates.install")), &checking_lbl);
        let (ffprobe_row, ffprobe_status, _) = make_binary_row("FFprobe", None, &checking_lbl);
        let (aria2c_row, aria2c_status, aria2c_inst_btn) =
            make_binary_row("aria2c", Some(&t("updates.install")), &checking_lbl);
        let (whisper_row, whisper_status, whisper_inst_btn) =
            make_binary_row("Whisper.cpp", Some(&t("updates.install")), &checking_lbl);
        let ytdlp_btn = ytdlp_inst_btn.expect("ytdlp button");
        let ffmpeg_btn = ffmpeg_inst_btn.expect("ffmpeg button");
        let aria2c_btn = aria2c_inst_btn.expect("aria2c button");
        let whisper_btn = whisper_inst_btn.expect("whisper button");

        for r in [
            &ytdlp_row,
            &ffmpeg_row,
            &ffprobe_row,
            &aria2c_row,
            &whisper_row,
        ] {
            bin_status_group.add(r);
        }
        bin_box.append(&bin_status_group);

        // Download progress bar for binary installs
        let bin_progress_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        bin_progress_box.add_css_class("alluvium-card");
        bin_progress_box.set_visible(false);
        let bin_progress_lbl = gtk4::Label::new(None);
        bin_progress_lbl.set_halign(gtk4::Align::Start);
        bin_progress_lbl.add_css_class("caption");
        let bin_progress_bar = gtk4::ProgressBar::new();
        bin_progress_bar.add_css_class("alluvium-progress");
        bin_progress_box.append(&bin_progress_lbl);
        bin_progress_box.append(&bin_progress_bar);
        bin_box.append(&bin_progress_box);

        // Custom binary paths
        let paths_group = adw::PreferencesGroup::builder()
            .title(t("settings.binaries.custom_paths"))
            .description(t("settings.binaries.binary_hint"))
            .build();
        let path_ytdlp_row = adw::EntryRow::builder()
            .title(t("settings.binaries.ytdlp_path"))
            .text(init_settings.ytdlp_path.as_deref().unwrap_or(""))
            .build();
        let path_ffmpeg_row = adw::EntryRow::builder()
            .title(t("settings.binaries.ffmpeg_path"))
            .text(init_settings.ffmpeg_path.as_deref().unwrap_or(""))
            .build();
        let path_ffprobe_row = adw::EntryRow::builder()
            .title(t("settings.binaries.ffprobe_path"))
            .text(init_settings.ffprobe_path.as_deref().unwrap_or(""))
            .build();
        let path_aria2c_row = adw::EntryRow::builder()
            .title(t("settings.binaries.aria2c_path"))
            .text(init_settings.aria2c_path.as_deref().unwrap_or(""))
            .build();
        let path_whisper_row = adw::EntryRow::builder()
            .title(t("settings.binaries.whisper_path"))
            .text(init_settings.whisper_path.as_deref().unwrap_or(""))
            .build();
        for r in [
            &path_ytdlp_row,
            &path_ffmpeg_row,
            &path_ffprobe_row,
            &path_aria2c_row,
            &path_whisper_row,
        ] {
            paths_group.add(r);
        }
        bin_box.append(&paths_group);

        root.append(&stack);
        syncing.set(false);

        let view = Self {
            root,
            core: core.clone(),
            i18n: i18n.clone(),
            nav_layout_row,
            syncing_nav,
            ytdlp_status,
            ffmpeg_status,
            ffprobe_status,
            aria2c_status,
            whisper_status,
            ytdlp_btn: ytdlp_btn.clone(),
            ffmpeg_btn: ffmpeg_btn.clone(),
            aria2c_btn: aria2c_btn.clone(),
            whisper_btn: whisper_btn.clone(),
            bin_progress_box,
            bin_progress_lbl,
            bin_progress_bar,
        };

        // Wire Save button and Enter key on all text EntryRows
        let save_text_fields: Rc<dyn Fn()> = {
            let core = core.clone();
            let toast = on_toast.clone();
            let i18n = i18n.clone();
            let v = view.clone();
            let filename_tmpl_row = filename_tmpl_row.clone();
            let proxy_row = proxy_row.clone();
            let speed_limit_row = speed_limit_row.clone();
            let disc_args_row = disc_args_row.clone();
            let dl_args_row = dl_args_row.clone();
            let path_ytdlp_row = path_ytdlp_row.clone();
            let path_ffmpeg_row = path_ffmpeg_row.clone();
            let path_ffprobe_row = path_ffprobe_row.clone();
            let path_aria2c_row = path_aria2c_row.clone();
            let path_whisper_row = path_whisper_row.clone();
            let cookie_row = cookie_row.clone();
            let cookie_file_row = cookie_file_row.clone();
            Rc::new(move || {
                let mut s = core.settings.read().unwrap().clone();
                s.write_filename_template = filename_tmpl_row.text().trim().to_string();
                s.proxy = opt_text(&proxy_row);
                s.speed_limit = opt_text(&speed_limit_row);
                s.ytdlp_discovery_args = opt_text(&disc_args_row);
                s.ytdlp_download_args = opt_text(&dl_args_row);
                s.ytdlp_path = opt_text(&path_ytdlp_row);
                s.ffmpeg_path = opt_text(&path_ffmpeg_row);
                s.ffprobe_path = opt_text(&path_ffprobe_row);
                s.aria2c_path = opt_text(&path_aria2c_row);
                s.whisper_path = opt_text(&path_whisper_row);

                if cookie_row.selected() as usize == COOKIE_BROWSERS.len() - 1 {
                    s.cookies = opt_text(&cookie_file_row).map(|p| CookieConfig {
                        source: CookieSource::File(p),
                    });
                }

                if core.save_settings(s).is_ok() {
                    toast(i18n.borrow().t("settings.saved"));
                    v.refresh_versions();
                }
            })
        };
        {
            let save_fn = save_text_fields.clone();
            save_btn.connect_clicked(move |_| save_fn());
        }
        for entry_row in [
            &filename_tmpl_row,
            &proxy_row,
            &speed_limit_row,
            &cookie_file_row,
            &disc_args_row,
            &dl_args_row,
            &path_ytdlp_row,
            &path_ffmpeg_row,
            &path_ffprobe_row,
            &path_aria2c_row,
            &path_whisper_row,
        ] {
            let save_fn = save_text_fields.clone();
            entry_row.connect_entry_activated(move |_| save_fn());
        }

        // Wire Check Versions, Check Updates & Install buttons
        {
            let v = view.clone();
            check_ver_btn.connect_clicked(move |_| v.refresh_versions());
        }
        {
            let core_u = core.clone();
            let toast = on_toast.clone();
            let i18n_u = i18n.clone();
            check_upd_btn.connect_clicked(move |btn| {
                btn.set_sensitive(false);
                let s = core_u.settings.read().unwrap().clone();
                let (tx, rx) = async_channel::bounded(1);
                core_u.rt.spawn(async move {
                    let res = downloader::check_binary_updates(&s).await;
                    let _ = tx.send(res.map_err(|e| e.to_string())).await;
                });
                let btn_c = btn.clone();
                let toast = toast.clone();
                let i18n_u = i18n_u.clone();
                glib::spawn_future_local(async move {
                    if let Ok(res) = rx.recv().await {
                        btn_c.set_sensitive(true);
                        match res {
                            Ok(list) => {
                                let avail: Vec<String> = list
                                    .into_iter()
                                    .filter(|u| u.update_available)
                                    .map(|u| u.name)
                                    .collect();
                                if avail.is_empty() {
                                    toast(i18n_u.borrow().t("updates.all_up_to_date"));
                                } else {
                                    toast(format!(
                                        "{}: {}",
                                        i18n_u.borrow().t("updates.available_title"),
                                        avail.join(", ")
                                    ));
                                }
                            }
                            Err(e) => toast(
                                i18n_u
                                    .borrow()
                                    .t_fmt("updates.check_failed", &[("error", &e)]),
                            ),
                        }
                    }
                });
            });
        }
        wire_install_btn(ytdlp_btn, core.clone(), i18n.clone(), on_toast.clone(), "ytdlp");
        wire_install_btn(ffmpeg_btn, core.clone(), i18n.clone(), on_toast.clone(), "ffmpeg");
        wire_install_btn(aria2c_btn, core.clone(), i18n.clone(), on_toast.clone(), "aria2c");
        wire_install_btn(whisper_btn, core.clone(), i18n.clone(), on_toast.clone(), "whisper");

        view.refresh_versions();
        view
    }

    pub fn sync_nav_layout(&self, layout: &str) {
        self.syncing_nav.set(true);
        self.nav_layout_row
            .set_selected(if layout == "vertical" { 1 } else { 0 });
        self.syncing_nav.set(false);
    }

    pub fn on_binary_progress(&self, ev: &BinaryDownloadProgress) {
        if ev.id.starts_with("model-") {
            return;
        }
        if ev.percent >= 100.0 {
            self.bin_progress_box.set_visible(false);
            return;
        }
        self.bin_progress_box.set_visible(true);
        self.bin_progress_lbl.set_text(&ev.status);
        self.bin_progress_bar
            .set_fraction((ev.percent / 100.0).clamp(0.0, 1.0));
    }

    pub fn refresh_versions(&self) {
        let s = self.core.settings.read().unwrap().clone();
        let local_dir = get_binaries_dir();
        let (tx, rx) = async_channel::bounded::<BinaryVersions>(1);

        self.core.rt.spawn(async move {
            let res = tokio::task::spawn_blocking(move || {
                binary_manager::check_binary_versions(
                    s.ytdlp_path.as_deref(),
                    s.ffmpeg_path.as_deref(),
                    s.ffprobe_path.as_deref(),
                    s.whisper_path.as_deref(),
                    s.aria2c_path.as_deref(),
                    Some(&local_dir),
                )
            })
            .await;
            if let Ok(vers) = res {
                let _ = tx.send(vers).await;
            }
        });

        let v = self.clone();
        glib::spawn_future_local(async move {
            if let Ok(vers) = rx.recv().await {
                let tr = v.i18n.borrow();
                let not_found = tr.t("settings.binaries.version_not_found");
                let install_lbl = tr.t("updates.install");
                let update_lbl = tr.t("updates.update_now");
                drop(tr);
                apply_version_badge(&v.ytdlp_status, vers.ytdlp.as_deref(), &not_found);
                apply_version_badge(&v.ffmpeg_status, vers.ffmpeg.as_deref(), &not_found);
                apply_version_badge(&v.ffprobe_status, vers.ffprobe.as_deref(), &not_found);
                apply_version_badge(&v.aria2c_status, vers.aria2c.as_deref(), &not_found);
                apply_version_badge(&v.whisper_status, vers.whisper.as_deref(), &not_found);

                v.ytdlp_btn.set_label(if vers.ytdlp.is_some() { &update_lbl } else { &install_lbl });
                v.ffmpeg_btn.set_label(if vers.ffmpeg.is_some() && vers.ffprobe.is_some() { &update_lbl } else { &install_lbl });
                v.aria2c_btn.set_label(if vers.aria2c.is_some() { &update_lbl } else { &install_lbl });
                v.whisper_btn.set_label(if vers.whisper.is_some() { &update_lbl } else { &install_lbl });
            }
        });
    }
}

fn make_tab_page(stack: &gtk4::Stack, name: &str) -> gtk4::Box {
    let scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    let clamp = adw::Clamp::builder()
        .maximum_size(700)
        .tightening_threshold(500)
        .build();
    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    vbox.set_margin_top(6);
    vbox.set_margin_bottom(20);
    vbox.set_margin_start(20);
    vbox.set_margin_end(20);
    clamp.set_child(Some(&vbox));
    scroll.set_child(Some(&clamp));
    stack.add_named(&scroll, Some(name));
    vbox
}

fn bind_switch<F>(row: &adw::SwitchRow, update: &SettingUpdater, setter: F) where
    F: Fn(&mut AppSettings, bool) + 'static,
{
    let upd = update.clone();
    let setter = Rc::new(setter);
    row.connect_active_notify(move |r| {
        let val = r.is_active();
        let setter = setter.clone();
        upd(Box::new(move |s| setter(s, val)));
    });
}

fn opt_text(row: &adw::EntryRow) -> Option<String> {
    let t = row.text().trim().to_string();
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

fn make_binary_row(
    name: &str,
    action_label: Option<&str>,
    checking_label: &str,
) -> (adw::ActionRow, gtk4::Label, Option<gtk4::Button>) {
    let row = adw::ActionRow::builder().title(name).build();
    let badge = gtk4::Label::new(Some(checking_label));
    badge.add_css_class("alluvium-badge");
    badge.add_css_class("status-queued");
    badge.set_valign(gtk4::Align::Center);
    row.add_suffix(&badge);

    let btn = action_label.map(|lbl| {
        let b = gtk4::Button::builder()
            .label(lbl)
            .valign(gtk4::Align::Center)
            .build();
        b.add_css_class("alluvium-secondary-btn");
        row.add_suffix(&b);
        b
    });
    (row, badge, btn)
}

fn apply_version_badge(lbl: &gtk4::Label, version: Option<&str>, not_found: &str) {
    lbl.remove_css_class("status-queued");
    lbl.remove_css_class("status-complete");
    lbl.remove_css_class("status-failed");
    match version {
        Some(ver) => {
            lbl.set_text(&format!("✓ {}", ver));
            lbl.add_css_class("status-complete");
        }
        None => {
            lbl.set_text(not_found);
            lbl.add_css_class("status-failed");
        }
    }
}

fn wire_install_btn(
    btn: gtk4::Button,
    core: Arc<AppCore>,
    i18n: Rc<RefCell<I18n>>,
    on_toast: Rc<dyn Fn(String)>,
    component: &'static str,
) {
    btn.connect_clicked(move |b| {
        b.set_sensitive(false);
        let events = core.events.clone();
        let (tx, rx) = async_channel::bounded::<Result<(), String>>(1);
        core.rt.spawn(async move {
            let res = match component {
                "ytdlp" => downloader::download_ytdlp(&events).await.map(|_| ()),
                "ffmpeg" => downloader::download_ffmpeg(&events).await.map(|_| ()),
                "aria2c" => downloader::download_aria2c(&events).await.map(|_| ()),
                "whisper" => downloader::download_whisper_cpp(&events).await.map(|_| ()),
                _ => Ok(()),
            };
            let _ = tx.send(res.map_err(|e| e.to_string())).await;
        });

        let btn_c = b.clone();
        let toast = on_toast.clone();
        let i18n_c = i18n.clone();
        glib::spawn_future_local(async move {
            if let Ok(res) = rx.recv().await {
                btn_c.set_sensitive(true);
                match res {
                    Ok(()) => toast(
                        i18n_c
                            .borrow()
                            .t_fmt("updates.updated_single", &[("name", component)]),
                    ),
                    Err(e) => toast(i18n_c.borrow().t_fmt(
                        "updates.install_failed",
                        &[("name", component), ("error", &e)],
                    )),
                }
            }
        });
    });
}
