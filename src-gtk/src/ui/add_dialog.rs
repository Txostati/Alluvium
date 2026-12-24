use crate::core::types::{
    AudioBitrate, AudioFormat, Container, DownloadConfig, DownloadType, Fps, MediaInfo, Resolution,
    SponsorBlockConfig, SubtitleFormat, SubtitleMode, TrimConfig, VideoCodec,
};
use crate::core::{get_binaries_dir, ytdlp_manager, AppCore};
use crate::i18n::I18n;
use crate::ui::{
    apply_thumb_texture, cache_thumbnail, clear_box, extract_torrent_name, format_duration,
    is_torrent_input, make_icon_tile,
};
use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

const VIDEO_CONTAINERS: &[(&str, Container)] = &[
    ("download.container.mp4", Container::Mp4),
    ("download.container.mkv", Container::Mkv),
    ("download.container.webm", Container::Webm),
    ("download.container.mov", Container::Mov),
];

const AUDIO_CONTAINERS: &[(&str, Container, AudioFormat)] = &[
    ("MP3", Container::Mp3, AudioFormat::Mp3),
    ("M4A (AAC)", Container::M4a, AudioFormat::M4a),
    ("Opus", Container::Opus, AudioFormat::Opus),
    ("FLAC", Container::Flac, AudioFormat::Flac),
    ("WAV", Container::Wav, AudioFormat::Wav),
];

const RESOLUTIONS: &[(&str, Resolution)] = &[
    ("download.resolution.best", Resolution::Best),
    ("download.resolution.4320p", Resolution::P4320),
    ("download.resolution.2160p", Resolution::P2160),
    ("download.resolution.1440p", Resolution::P1440),
    ("download.resolution.1080p", Resolution::P1080),
    ("download.resolution.720p", Resolution::P720),
    ("download.resolution.480p", Resolution::P480),
    ("download.resolution.360p", Resolution::P360),
];

const VIDEO_CODECS: &[(&str, VideoCodec)] = &[
    ("download.codec.best", VideoCodec::Best),
    ("download.codec.h264", VideoCodec::H264),
    ("download.codec.vp9", VideoCodec::Vp9),
    ("download.codec.av1", VideoCodec::Av1),
    ("download.codec.hevc", VideoCodec::Hevc),
];

const FPS_OPTIONS: &[(&str, Fps)] = &[
    ("download.fps.best", Fps::Best),
    ("download.fps.60", Fps::F60),
    ("download.fps.30", Fps::F30),
];

const AUDIO_BITRATES: &[(&str, AudioBitrate)] = &[
    ("download.audio_bitrate.best", AudioBitrate::Best),
    ("download.audio_bitrate.320k", AudioBitrate::K320),
    ("download.audio_bitrate.256k", AudioBitrate::K256),
    ("download.audio_bitrate.192k", AudioBitrate::K192),
    ("download.audio_bitrate.128k", AudioBitrate::K128),
];

const SPONSORBLOCK_CATS: &[(&str, &str)] = &[
    ("sponsor", "download.sponsor_block.sponsor"),
    ("intro", "download.sponsor_block.intro"),
    ("outro", "download.sponsor_block.outro"),
    ("selfpromo", "download.sponsor_block.selfpromo"),
    ("interaction", "download.sponsor_block.interaction"),
    ("music_offtopic", "download.sponsor_block.music_offtopic"),
    ("preview", "download.sponsor_block.preview"),
    ("filler", "download.sponsor_block.filler"),
];

const SUPPORTED_PLATFORMS: &[&str] = &[
    "BitTorrent / Magnet",
    "YouTube",
    "Instagram",
    "Twitter/X",
    "TikTok",
    "Facebook",
    "Reddit",
    "Twitch",
    "Vimeo",
    "SoundCloud",
];

struct DialogState {
    step: usize,
    url: String,
    title: String,
    uploader: String,
    platform: String,
    thumbnail: Option<String>,
    thumb_texture: Option<gdk::Texture>,
    duration: Option<f64>,
    media_info: Option<MediaInfo>,
    config: DownloadConfig,
    trim_enabled: bool,
    trim_start: f64,
    trim_end: f64,
    selected_sub_langs: BTreeSet<String>,
    sb_remove: BTreeSet<String>,
    sb_mark: Vec<String>,
    fetching: bool,
}

pub fn present_add_dialog(
    parent: &adw::ApplicationWindow,
    core: Arc<AppCore>,
    i18n: Rc<RefCell<I18n>>,
    initial_url: Option<String>,
    on_toast: Rc<dyn Fn(String)>,
) {
    let settings = core.settings.read().unwrap().clone();
    let base_config = DownloadConfig::from_settings(&settings);
    let initial_sb_remove: BTreeSet<String> = base_config
        .sponsor_block
        .as_ref()
        .map(|sb| sb.remove_categories.iter().cloned().collect())
        .unwrap_or_default();
    let initial_sb_mark: Vec<String> = base_config
        .sponsor_block
        .as_ref()
        .map(|sb| sb.mark_categories.clone())
        .unwrap_or_default();
    let init_sub_mode = base_config.subtitles.mode.clone();
    let init_sub_fmt = base_config.subtitles.format.clone();
    let init_include_auto = base_config.subtitles.include_auto;
    let init_meta = base_config.metadata.clone();
    let init_codec = base_config.video_codec.clone();
    let init_fps = base_config.fps.clone();
    let init_aria_conn = settings.aria2c_max_connections;

    let state = Rc::new(RefCell::new(DialogState {
        step: 0,
        url: initial_url.clone().unwrap_or_default(),
        title: String::new(),
        uploader: String::new(),
        platform: String::new(),
        thumbnail: None,
        thumb_texture: None,
        duration: None,
        media_info: None,
        config: base_config,
        trim_enabled: false,
        trim_start: 0.0,
        trim_end: 300.0,
        selected_sub_langs: BTreeSet::new(),
        sb_remove: initial_sb_remove,
        sb_mark: initial_sb_mark,
        fetching: false,
    }));

    let t = |key: &str| i18n.borrow().t(key);

    // Floating modal that dynamically follows its content height (up to 85vh), matching original AddDownloadDialog.tsx
    let dialog = adw::Dialog::builder()
        .title(t("download.add"))
        .follows_content_size(true)
        .presentation_mode(adw::DialogPresentationMode::Floating)
        .can_close(true)
        .build();

    let modal_clamp = adw::Clamp::builder()
        .maximum_size(672)
        .tightening_threshold(672)
        .unit(adw::LengthUnit::Px)
        .build();

    let modal_root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    modal_root.add_css_class("alluvium-modal-root");
    modal_root.set_vexpand(false);
    modal_root.set_hexpand(true);

    // 0px-tall horizontal strut locks modal width identically across all steps (never narrow on step 0)
    let width_strut = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    width_strut.set_size_request(672, 0);
    width_strut.set_vexpand(false);
    modal_root.append(&width_strut);

    // ─── MODAL HEADER (title + 5 step dots + step name + close X) ─────────
    let header_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    header_row.add_css_class("alluvium-modal-header");
    header_row.set_vexpand(false);

    let header_left = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    header_left.set_hexpand(true);
    header_left.set_valign(gtk4::Align::Center);

    let title_lbl = gtk4::Label::new(Some(&t("download.add")));
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.add_css_class("alluvium-modal-title");
    header_left.append(&title_lbl);

    let dots_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
    dots_row.set_valign(gtk4::Align::Center);
    let mut step_dots: Vec<gtk4::Box> = Vec::with_capacity(5);
    for idx in 0..5 {
        let dot = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        dot.add_css_class("alluvium-step-dot");
        dot.set_valign(gtk4::Align::Center);
        dot.set_hexpand(false);
        dot.set_vexpand(false);
        if idx == 0 {
            dot.add_css_class("dot-active");
        }
        dots_row.append(&dot);
        step_dots.push(dot);
    }
    let step_caption = gtk4::Label::new(Some(&t("download.steps.url")));
    step_caption.add_css_class("alluvium-step-caption");
    step_caption.set_margin_start(6);
    dots_row.append(&step_caption);
    header_left.append(&dots_row);

    let close_icon = gtk4::Image::from_icon_name("alluvium-x-symbolic");
    close_icon.set_pixel_size(15);
    let close_btn = gtk4::Button::builder()
        .child(&close_icon)
        .valign(gtk4::Align::Center)
        .tooltip_text(t("common.close"))
        .build();
    close_btn.add_css_class("alluvium-ghost-btn");
    {
        let dlg = dialog.clone();
        close_btn.connect_clicked(move |_| {
            dlg.close();
        });
    }

    header_row.append(&header_left);
    header_row.append(&close_btn);
    modal_root.append(&header_row);

    // ─── UNIFIED MEDIA PREVIEW STRIP (strict 76x48 cover + title + uploader/platform/duration across steps 1..4) ─
    let preview_strip = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
    preview_strip.add_css_class("alluvium-modal-preview");
    preview_strip.set_vexpand(false);
    preview_strip.set_visible(false);

    let preview_thumb_holder = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    preview_thumb_holder.set_size_request(76, 48);
    preview_thumb_holder.set_hexpand(false);
    preview_thumb_holder.set_vexpand(false);
    preview_thumb_holder.set_valign(gtk4::Align::Center);
    preview_thumb_holder.set_overflow(gtk4::Overflow::Hidden);
    preview_thumb_holder.add_css_class("alluvium-mini-thumb");
    preview_thumb_holder.append(&make_icon_tile(
        "alluvium-film-symbolic",
        20,
        76,
        48,
        "alluvium-mini-thumb",
    ));
    preview_strip.append(&preview_thumb_holder);

    let preview_text_col = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
    preview_text_col.set_hexpand(true);
    preview_text_col.set_valign(gtk4::Align::Center);
    let preview_title_lbl = gtk4::Label::new(None);
    preview_title_lbl.set_halign(gtk4::Align::Start);
    preview_title_lbl.set_xalign(0.0);
    preview_title_lbl.set_wrap(true);
    preview_title_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    preview_title_lbl.set_lines(2);
    preview_title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    preview_title_lbl.set_width_chars(1);
    preview_title_lbl.set_max_width_chars(52);
    preview_title_lbl.add_css_class("heading");
    let preview_meta_lbl = gtk4::Label::new(None);
    preview_meta_lbl.set_halign(gtk4::Align::Start);
    preview_meta_lbl.set_xalign(0.0);
    preview_meta_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    preview_meta_lbl.set_width_chars(1);
    preview_meta_lbl.set_max_width_chars(52);
    preview_meta_lbl.add_css_class("alluvium-muted");
    preview_meta_lbl.add_css_class("alluvium-xs");
    preview_text_col.append(&preview_title_lbl);
    preview_text_col.append(&preview_meta_lbl);
    preview_strip.append(&preview_text_col);
    modal_root.append(&preview_strip);

    // ─── SINGLE AUTO-SIZING SCROLL BODY + STEP STACK (matching flex-1 overflow-y-auto max-h-[85vh]) ─
    let body_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vscrollbar_policy(gtk4::PolicyType::Automatic)
        .propagate_natural_height(true)
        .propagate_natural_width(false)
        .vexpand(true)
        .hexpand(true)
        .build();

    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(150);
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    stack.set_interpolate_size(true);
    stack.set_vexpand(false);
    stack.set_hexpand(true);

    // ─── STEP 0: URL STEP (matching URLStep.tsx) ──────────────────────────
    let url_page = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    url_page.set_margin_top(20);
    url_page.set_margin_bottom(20);
    url_page.set_margin_start(24);
    url_page.set_margin_end(24);

    let url_block = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let url_lbl = gtk4::Label::new(Some(&t("download.url_label")));
    url_lbl.set_halign(gtk4::Align::Start);
    url_lbl.add_css_class("heading");
    url_block.append(&url_lbl);

    let url_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);

    let url_field = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    url_field.add_css_class("alluvium-url-field");
    url_field.set_hexpand(true);

    let link_icon = gtk4::Image::from_icon_name("alluvium-link-symbolic");
    link_icon.set_pixel_size(15);
    link_icon.add_css_class("alluvium-muted");
    link_icon.set_valign(gtk4::Align::Center);
    url_field.append(&link_icon);

    let url_entry = gtk4::Entry::builder()
        .placeholder_text(t("download.url_placeholder"))
        .width_chars(1)
        .hexpand(true)
        .valign(gtk4::Align::Center)
        .build();
    url_entry.add_css_class("alluvium-url-entry");
    if let Some(ref u) = initial_url {
        url_entry.set_text(u);
    }
    url_field.append(&url_entry);

    let paste_icon = gtk4::Image::from_icon_name("alluvium-clipboard-symbolic");
    paste_icon.set_pixel_size(14);
    let paste_btn = gtk4::Button::builder()
        .child(&paste_icon)
        .tooltip_text(t("common.paste"))
        .valign(gtk4::Align::Center)
        .build();
    paste_btn.add_css_class("alluvium-ghost-btn");
    url_field.append(&paste_btn);
    url_row.append(&url_field);

    let torrent_inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let torrent_icon = gtk4::Image::from_icon_name("alluvium-file-up-symbolic");
    torrent_icon.set_pixel_size(15);
    torrent_icon.add_css_class("alluvium-accent-icon");
    torrent_inner.append(&torrent_icon);
    torrent_inner.append(&gtk4::Label::new(Some(".torrent")));
    let torrent_btn = gtk4::Button::builder()
        .child(&torrent_inner)
        .tooltip_text(t("download.open_torrent_tooltip"))
        .valign(gtk4::Align::Center)
        .build();
    torrent_btn.add_css_class("alluvium-secondary-btn");
    url_row.append(&torrent_btn);

    url_block.append(&url_row);
    url_page.append(&url_block);

    // Error banner
    let url_error_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    url_error_box.add_css_class("alluvium-error-banner");
    url_error_box.set_visible(false);
    let url_err_icon = gtk4::Image::from_icon_name("alluvium-alert-circle-symbolic");
    url_err_icon.set_pixel_size(15);
    url_err_icon.set_valign(gtk4::Align::Start);
    url_err_icon.set_margin_top(2);
    let url_error_lbl = gtk4::Label::new(None);
    url_error_lbl.set_wrap(true);
    url_error_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    url_error_lbl.set_xalign(0.0);
    url_error_lbl.set_halign(gtk4::Align::Start);
    url_error_lbl.set_width_chars(1);
    url_error_lbl.set_max_width_chars(54);
    url_error_lbl.set_hexpand(true);
    url_error_box.append(&url_err_icon);
    url_error_box.append(&url_error_lbl);
    url_page.append(&url_error_box);

    // Supported sources & platforms card
    let platforms_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    platforms_box.add_css_class("alluvium-subtle-box");
    let platforms_lbl = gtk4::Label::new(Some(&t("download.supported_platforms")));
    platforms_lbl.set_halign(gtk4::Align::Start);
    platforms_lbl.add_css_class("alluvium-field-label");
    platforms_box.append(&platforms_lbl);

    let platforms_wrap = adw::WrapBox::builder()
        .child_spacing(6)
        .line_spacing(6)
        .natural_line_length(580)
        .build();
    for p in SUPPORTED_PLATFORMS {
        let pill = gtk4::Label::new(Some(p));
        pill.add_css_class("alluvium-platform-pill");
        platforms_wrap.append(&pill);
    }
    let more_pill = gtk4::Label::new(Some(&t("download.more_platforms")));
    more_pill.add_css_class("alluvium-platform-pill");
    platforms_wrap.append(&more_pill);
    platforms_box.append(&platforms_wrap);
    url_page.append(&platforms_box);

    stack.add_named(&url_page, Some("step0"));

    // ─── STEP 1: QUALITY & TRIM (matching QualityStep.tsx) ────────────────
    let quality_page = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    quality_page.set_margin_top(18);
    quality_page.set_margin_bottom(20);
    quality_page.set_margin_start(24);
    quality_page.set_margin_end(24);

    // Segmented Download Type toggle: Video | Audio Only
    let type_section = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let type_lbl = gtk4::Label::new(Some(&t("download.type.label")));
    type_lbl.set_halign(gtk4::Align::Start);
    type_lbl.add_css_class("alluvium-field-label");
    type_section.append(&type_lbl);

    let type_seg_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    type_seg_row.set_homogeneous(true);
    let type_video_btn = gtk4::Button::with_label(&t("download.type.video"));
    type_video_btn.add_css_class("alluvium-seg-btn");
    type_video_btn.add_css_class("seg-active");
    let type_audio_btn = gtk4::Button::with_label(&t("download.type.audio"));
    type_audio_btn.add_css_class("alluvium-seg-btn");
    type_seg_row.append(&type_video_btn);
    type_seg_row.append(&type_audio_btn);
    type_section.append(&type_seg_row);
    quality_page.append(&type_section);

    // Video 2x2 dropdown grid
    let video_grid = gtk4::Grid::builder()
        .column_spacing(12)
        .row_spacing(12)
        .column_homogeneous(true)
        .build();

    let v_cont_labels: Vec<String> = VIDEO_CONTAINERS.iter().map(|(k, _)| t(k)).collect();
    let v_cont_refs: Vec<&str> = v_cont_labels.iter().map(|s| s.as_str()).collect();
    let v_container_dd = make_dropdown(&v_cont_refs, 0);
    video_grid.attach(
        &labeled_field(&t("download.container.label"), &v_container_dd),
        0,
        0,
        1,
        1,
    );

    let res_labels: Vec<String> = RESOLUTIONS.iter().map(|(k, _)| t(k)).collect();
    let res_refs: Vec<&str> = res_labels.iter().map(|s| s.as_str()).collect();
    let res_dd = make_dropdown(&res_refs, 0);
    video_grid.attach(
        &labeled_field(&t("download.resolution.label"), &res_dd),
        1,
        0,
        1,
        1,
    );

    let codec_labels: Vec<String> = VIDEO_CODECS.iter().map(|(k, _)| t(k)).collect();
    let codec_refs: Vec<&str> = codec_labels.iter().map(|s| s.as_str()).collect();
    let codec_init_idx = match init_codec {
        Some(VideoCodec::H264) => 1,
        Some(VideoCodec::Vp9) => 2,
        Some(VideoCodec::Av1) => 3,
        Some(VideoCodec::Hevc) => 4,
        _ => 0,
    };
    let codec_dd = make_dropdown(&codec_refs, codec_init_idx);
    video_grid.attach(
        &labeled_field(&t("download.codec.label"), &codec_dd),
        0,
        1,
        1,
        1,
    );

    let fps_labels: Vec<String> = FPS_OPTIONS.iter().map(|(k, _)| t(k)).collect();
    let fps_refs: Vec<&str> = fps_labels.iter().map(|s| s.as_str()).collect();
    let fps_init_idx = match init_fps {
        Some(Fps::F60) => 1,
        Some(Fps::F30) => 2,
        _ => 0,
    };
    let fps_dd = make_dropdown(&fps_refs, fps_init_idx);
    video_grid.attach(
        &labeled_field(&t("download.fps.label"), &fps_dd),
        1,
        1,
        1,
        1,
    );
    quality_page.append(&video_grid);

    // Audio 2-col dropdown grid (hidden while Video is selected)
    let audio_grid = gtk4::Grid::builder()
        .column_spacing(12)
        .row_spacing(12)
        .column_homogeneous(true)
        .visible(false)
        .build();
    let a_cont_refs: Vec<&str> = AUDIO_CONTAINERS.iter().map(|(n, _, _)| *n).collect();
    let a_container_dd = make_dropdown(&a_cont_refs, 0);
    audio_grid.attach(
        &labeled_field(&t("download.container.label"), &a_container_dd),
        0,
        0,
        1,
        1,
    );

    let bitrate_labels: Vec<String> = AUDIO_BITRATES.iter().map(|(k, _)| t(k)).collect();
    let bitrate_refs: Vec<&str> = bitrate_labels.iter().map(|s| s.as_str()).collect();
    let bitrate_dd = make_dropdown(&bitrate_refs, 0);
    audio_grid.attach(
        &labeled_field(&t("download.audio_bitrate.label"), &bitrate_dd),
        1,
        0,
        1,
        1,
    );
    quality_page.append(&audio_grid);

    // Time Range Trim card (matching QualityStep.tsx)
    let trim_card = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    trim_card.add_css_class("alluvium-subtle-box");

    let trim_header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let scissors_icon = gtk4::Image::from_icon_name("alluvium-scissors-symbolic");
    scissors_icon.set_pixel_size(14);
    scissors_icon.add_css_class("alluvium-accent-icon");
    let trim_title = gtk4::Label::new(Some(&t("download.trim.label")));
    trim_title.add_css_class("heading");
    trim_title.set_halign(gtk4::Align::Start);
    trim_title.set_hexpand(true);
    let trim_check = gtk4::CheckButton::with_label(&t("download.trim.enabled"));
    trim_header.append(&scissors_icon);
    trim_header.append(&trim_title);
    trim_header.append(&trim_check);
    trim_card.append(&trim_header);

    let trim_controls = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    trim_controls.set_visible(false);

    let sliders_box = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    let trim_start_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let sl_start_lbl = gtk4::Label::new(Some(&t("download.trim.start")));
    sl_start_lbl.set_width_chars(11);
    sl_start_lbl.set_xalign(0.0);
    sl_start_lbl.add_css_class("alluvium-field-label");
    let trim_start_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 300.0, 1.0);
    trim_start_scale.set_draw_value(false);
    trim_start_scale.set_hexpand(true);
    trim_start_row.append(&sl_start_lbl);
    trim_start_row.append(&trim_start_scale);

    let trim_end_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let sl_end_lbl = gtk4::Label::new(Some(&t("download.trim.end")));
    sl_end_lbl.set_width_chars(11);
    sl_end_lbl.set_xalign(0.0);
    sl_end_lbl.add_css_class("alluvium-field-label");
    let trim_end_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 300.0, 1.0);
    trim_end_scale.set_draw_value(false);
    trim_end_scale.set_hexpand(true);
    trim_end_row.append(&sl_end_lbl);
    trim_end_row.append(&trim_end_scale);

    let ticks_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    ticks_row.set_homogeneous(true);
    let mut tick_labels: Vec<gtk4::Label> = Vec::with_capacity(5);
    for idx in 0..5 {
        let lbl = gtk4::Label::new(Some("00:00"));
        lbl.add_css_class("alluvium-muted");
        lbl.add_css_class("alluvium-mono");
        lbl.add_css_class("alluvium-xs");
        lbl.set_halign(match idx {
            0 => gtk4::Align::Start,
            4 => gtk4::Align::End,
            _ => gtk4::Align::Center,
        });
        ticks_row.append(&lbl);
        tick_labels.push(lbl);
    }

    sliders_box.append(&trim_start_row);
    sliders_box.append(&trim_end_row);
    sliders_box.append(&ticks_row);
    trim_controls.append(&sliders_box);

    // Selected / Total duration summary bar
    let trim_summary = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    trim_summary.add_css_class("alluvium-trim-summary");
    let clock_icon = gtk4::Image::from_icon_name("alluvium-clock-symbolic");
    clock_icon.set_pixel_size(13);
    clock_icon.add_css_class("alluvium-accent-icon");
    let sel_prefix = gtk4::Label::new(Some(&t("download.trim.selected")));
    sel_prefix.add_css_class("alluvium-muted");
    let trim_selected_lbl = gtk4::Label::new(Some("05:00"));
    trim_selected_lbl.add_css_class("alluvium-mono");
    trim_selected_lbl.add_css_class("alluvium-accent-text");
    let sum_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    sum_spacer.set_hexpand(true);
    let tot_prefix = gtk4::Label::new(Some(&t("download.trim.total")));
    tot_prefix.add_css_class("alluvium-muted");
    let trim_total_lbl = gtk4::Label::new(Some("05:00"));
    trim_total_lbl.add_css_class("alluvium-mono");
    trim_summary.append(&clock_icon);
    trim_summary.append(&sel_prefix);
    trim_summary.append(&trim_selected_lbl);
    trim_summary.append(&sum_spacer);
    trim_summary.append(&tot_prefix);
    trim_summary.append(&trim_total_lbl);
    trim_controls.append(&trim_summary);

    // Presets row (wraps cleanly inside fixed width)
    let preset_row = adw::WrapBox::builder()
        .child_spacing(6)
        .line_spacing(6)
        .natural_line_length(560)
        .build();
    let preset_hdr = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
    preset_hdr.set_valign(gtk4::Align::Center);
    let sparkles_icon = gtk4::Image::from_icon_name("alluvium-sparkles-symbolic");
    sparkles_icon.set_pixel_size(12);
    sparkles_icon.add_css_class("alluvium-muted");
    let preset_lbl = gtk4::Label::new(Some(&t("download.trim.presets")));
    preset_lbl.add_css_class("alluvium-field-label");
    preset_hdr.append(&sparkles_icon);
    preset_hdr.append(&preset_lbl);
    preset_row.append(&preset_hdr);

    let preset_full = gtk4::Button::with_label(&t("download.trim.preset_full"));
    let preset_30s = gtk4::Button::with_label(&t("download.trim.preset_30s"));
    let preset_1m = gtk4::Button::with_label(&t("download.trim.preset_1m"));
    let preset_last30 = gtk4::Button::with_label(&t("download.trim.preset_last30"));
    for btn in [&preset_full, &preset_30s, &preset_1m, &preset_last30] {
        btn.add_css_class("alluvium-preset-btn");
        preset_row.append(btn);
    }
    trim_controls.append(&preset_row);

    // Start / End inputs
    let trim_inputs = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    trim_inputs.set_homogeneous(true);
    let trim_start_entry = gtk4::Entry::builder()
        .placeholder_text("00:00")
        .text("00:00")
        .width_chars(6)
        .hexpand(true)
        .build();
    trim_start_entry.add_css_class("alluvium-input");
    trim_start_entry.add_css_class("alluvium-mono");
    let trim_end_entry = gtk4::Entry::builder()
        .placeholder_text("05:00")
        .width_chars(6)
        .hexpand(true)
        .build();
    trim_end_entry.add_css_class("alluvium-input");
    trim_end_entry.add_css_class("alluvium-mono");

    trim_inputs.append(&labeled_field(&t("download.trim.start"), &trim_start_entry));
    trim_inputs.append(&labeled_field(&t("download.trim.end"), &trim_end_entry));
    trim_controls.append(&trim_inputs);

    trim_card.append(&trim_controls);
    quality_page.append(&trim_card);

    stack.add_named(&quality_page, Some("step1"));

    // ─── STEP 2: SUBTITLES (matching SubtitleStep.tsx) ────────────────────
    let subs_page = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    subs_page.set_margin_top(18);
    subs_page.set_margin_bottom(20);
    subs_page.set_margin_start(24);
    subs_page.set_margin_end(24);

    let subs_enabled_check = gtk4::CheckButton::with_label(&t("download.subtitles.enabled"));
    subs_page.append(&subs_enabled_check);

    let subs_details = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    subs_details.set_visible(false);

    // Languages wrap box
    let langs_section = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let subs_langs_lbl = gtk4::Label::new(Some(&t("download.subtitles.languages")));
    subs_langs_lbl.set_halign(gtk4::Align::Start);
    subs_langs_lbl.add_css_class("alluvium-field-label");
    let subs_empty_lbl = gtk4::Label::new(Some(&t("download.subtitles.no_subtitles")));
    subs_empty_lbl.set_halign(gtk4::Align::Start);
    subs_empty_lbl.add_css_class("alluvium-muted");
    let subs_flow = adw::WrapBox::builder()
        .child_spacing(6)
        .line_spacing(6)
        .natural_line_length(580)
        .build();
    langs_section.append(&subs_langs_lbl);
    langs_section.append(&subs_empty_lbl);
    langs_section.append(&subs_flow);
    subs_details.append(&langs_section);

    let subs_auto_check = gtk4::CheckButton::with_label(&t("download.subtitles.include_auto"));
    subs_auto_check.set_active(init_include_auto);
    subs_details.append(&subs_auto_check);

    // Subtitle Mode: 3 equal buttons with centered wrapping labels so long translations never widen modal
    let sub_mode_section = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let sub_mode_lbl = gtk4::Label::new(Some(&t("download.subtitles.mode")));
    sub_mode_lbl.set_halign(gtk4::Align::Start);
    sub_mode_lbl.add_css_class("alluvium-field-label");
    let sub_mode_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    sub_mode_row.set_homogeneous(true);

    let sub_mode_defs = [
        (SubtitleMode::Embed, t("download.subtitles.embed")),
        (SubtitleMode::BurnIn, t("download.subtitles.burn_in")),
        (SubtitleMode::Sidecar, t("download.subtitles.sidecar")),
    ];
    let sub_mode_state = Rc::new(RefCell::new(init_sub_mode.clone()));
    let mut sub_mode_btns: Vec<(SubtitleMode, gtk4::Button)> = Vec::with_capacity(3);
    for (mode, label) in sub_mode_defs {
        let lbl = gtk4::Label::new(Some(&label));
        lbl.set_wrap(true);
        lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        lbl.set_justify(gtk4::Justification::Center);
        lbl.set_halign(gtk4::Align::Center);
        lbl.set_width_chars(1);
        lbl.set_max_width_chars(18);
        let btn = gtk4::Button::builder().child(&lbl).build();
        btn.add_css_class("alluvium-seg-btn");
        if mode == init_sub_mode {
            btn.add_css_class("seg-active");
        }
        sub_mode_row.append(&btn);
        sub_mode_btns.push((mode, btn));
    }
    let sub_mode_btns = Rc::new(sub_mode_btns);
    for (mode, btn) in sub_mode_btns.iter() {
        let m = mode.clone();
        let ms = sub_mode_state.clone();
        let all = sub_mode_btns.clone();
        btn.connect_clicked(move |_| {
            *ms.borrow_mut() = m.clone();
            for (om, ob) in all.iter() {
                if *om == m {
                    ob.add_css_class("seg-active");
                } else {
                    ob.remove_css_class("seg-active");
                }
            }
        });
    }
    sub_mode_section.append(&sub_mode_lbl);
    sub_mode_section.append(&sub_mode_row);
    subs_details.append(&sub_mode_section);

    // Subtitle Format: SRT | VTT | ASS buttons
    let sub_fmt_section = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    let sub_fmt_lbl = gtk4::Label::new(Some(&t("download.subtitles.format")));
    sub_fmt_lbl.set_halign(gtk4::Align::Start);
    sub_fmt_lbl.add_css_class("alluvium-field-label");
    let sub_fmt_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);

    let sub_fmt_defs = [
        (SubtitleFormat::Srt, "SRT"),
        (SubtitleFormat::Vtt, "VTT"),
        (SubtitleFormat::Ass, "ASS"),
    ];
    let sub_fmt_state = Rc::new(RefCell::new(init_sub_fmt.clone()));
    let mut sub_fmt_btns: Vec<(SubtitleFormat, gtk4::Button)> = Vec::with_capacity(3);
    for (fmt, label) in sub_fmt_defs {
        let btn = gtk4::Button::with_label(label);
        btn.add_css_class("alluvium-seg-btn");
        if fmt == init_sub_fmt {
            btn.add_css_class("seg-active");
        }
        sub_fmt_row.append(&btn);
        sub_fmt_btns.push((fmt, btn));
    }
    let sub_fmt_btns = Rc::new(sub_fmt_btns);
    for (fmt, btn) in sub_fmt_btns.iter() {
        let f = fmt.clone();
        let fs = sub_fmt_state.clone();
        let all = sub_fmt_btns.clone();
        btn.connect_clicked(move |_| {
            *fs.borrow_mut() = f.clone();
            for (of, ob) in all.iter() {
                if *of == f {
                    ob.add_css_class("seg-active");
                } else {
                    ob.remove_css_class("seg-active");
                }
            }
        });
    }
    sub_fmt_section.append(&sub_fmt_lbl);
    sub_fmt_section.append(&sub_fmt_row);
    subs_details.append(&sub_fmt_section);

    subs_page.append(&subs_details);
    stack.add_named(&subs_page, Some("step2"));

    // ─── STEP 3: METADATA & SPONSORBLOCK (matching MetadataStep.tsx) ──────
    let meta_page = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    meta_page.set_margin_top(18);
    meta_page.set_margin_bottom(20);
    meta_page.set_margin_start(24);
    meta_page.set_margin_end(24);

    let meta_heading = gtk4::Label::new(Some(&t("download.metadata.label")));
    meta_heading.set_halign(gtk4::Align::Start);
    meta_heading.add_css_class("alluvium-field-label");
    meta_heading.set_margin_bottom(4);
    meta_page.append(&meta_heading);

    let chk_embed_meta = make_check_row(&t("download.metadata.embed_metadata"), init_meta.embed_metadata);
    let chk_embed_chapters = make_check_row(&t("download.metadata.embed_chapters"), init_meta.embed_chapters);
    let chk_embed_thumb = make_check_row(&t("download.metadata.embed_thumbnail"), init_meta.embed_thumbnail);
    let chk_export_thumb = make_check_row(&t("download.metadata.export_thumbnail"), init_meta.export_thumbnail);
    let chk_export_desc = make_check_row(&t("download.metadata.export_description"), init_meta.export_description);
    let chk_export_json = make_check_row(&t("download.metadata.export_info_json"), init_meta.export_info_json);
    let chk_split_chapters = make_check_row(&t("download.metadata.split_chapters"), init_meta.split_chapters);

    for (row, _) in [
        &chk_embed_meta,
        &chk_embed_chapters,
        &chk_embed_thumb,
        &chk_export_thumb,
        &chk_export_desc,
        &chk_export_json,
        &chk_split_chapters,
    ] {
        meta_page.append(row);
    }

    let sb_sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    sb_sep.set_margin_top(10);
    sb_sep.set_margin_bottom(8);
    meta_page.append(&sb_sep);

    let sb_lbl = gtk4::Label::new(Some(&t("download.sponsor_block.label")));
    sb_lbl.set_halign(gtk4::Align::Start);
    sb_lbl.add_css_class("alluvium-field-label");
    sb_lbl.set_margin_bottom(4);
    meta_page.append(&sb_lbl);

    let sb_flow = adw::WrapBox::builder()
        .child_spacing(6)
        .line_spacing(6)
        .natural_line_length(580)
        .build();
    for (cat_id, i18n_key) in SPONSORBLOCK_CATS {
        let btn = gtk4::ToggleButton::with_label(&t(i18n_key));
        btn.add_css_class("alluvium-sb-chip");
        btn.set_active(state.borrow().sb_remove.contains(*cat_id));
        let st = state.clone();
        let cid = (*cat_id).to_string();
        btn.connect_toggled(move |b| {
            let mut s = st.borrow_mut();
            if b.is_active() {
                s.sb_remove.insert(cid.clone());
            } else {
                s.sb_remove.remove(&cid);
            }
        });
        sb_flow.append(&btn);
    }
    meta_page.append(&sb_flow);

    stack.add_named(&meta_page, Some("step3"));

    // ─── STEP 4: REVIEW (matching ReviewStep.tsx, using unified top media preview) ─
    let review_page = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
    review_page.set_margin_top(18);
    review_page.set_margin_bottom(20);
    review_page.set_margin_start(24);
    review_page.set_margin_end(24);

    // Key-value summary table
    let review_table = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    review_table.add_css_class("alluvium-review-table");
    review_table.set_overflow(gtk4::Overflow::Hidden);
    review_page.append(&review_table);

    // Green Ready row
    let ready_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    ready_row.add_css_class("alluvium-ready-row");
    let ready_icon = gtk4::Image::from_icon_name("alluvium-check-circle-2-symbolic");
    ready_icon.set_pixel_size(14);
    let ready_lbl = gtk4::Label::new(Some(&t("download.ready_hint")));
    ready_lbl.set_halign(gtk4::Align::Start);
    ready_lbl.set_wrap(true);
    ready_lbl.set_width_chars(1);
    ready_lbl.set_max_width_chars(56);
    ready_row.append(&ready_icon);
    ready_row.append(&ready_lbl);
    review_page.append(&ready_row);

    stack.add_named(&review_page, Some("step4"));

    body_scroll.set_child(Some(&stack));
    modal_root.append(&body_scroll);

    // ─── FOOTER BAR (matching AddDownloadDialog.tsx) ──────────────────────
    let footer = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    footer.add_css_class("alluvium-modal-footer");
    footer.set_vexpand(false);

    let back_inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let back_icon = gtk4::Image::from_icon_name("alluvium-chevron-left-symbolic");
    back_icon.set_pixel_size(14);
    back_inner.append(&back_icon);
    back_inner.append(&gtk4::Label::new(Some(&t("common.back"))));
    let back_btn = gtk4::Button::builder()
        .child(&back_inner)
        .sensitive(false)
        .valign(gtk4::Align::Center)
        .build();
    back_btn.add_css_class("alluvium-ghost-btn");

    let footer_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    footer_spacer.set_hexpand(true);

    let primary_btn = gtk4::Button::builder()
        .valign(gtk4::Align::Center)
        .sensitive(!url_entry.text().trim().is_empty())
        .build();
    primary_btn.add_css_class("alluvium-primary-btn");
    set_primary_btn_content(&primary_btn, None, &t("download.fetch"), None, false);

    footer.append(&back_btn);
    footer.append(&footer_spacer);
    footer.append(&primary_btn);
    modal_root.append(&footer);

    modal_clamp.set_child(Some(&modal_root));
    dialog.set_child(Some(&modal_clamp));

    // ─── LOCKED WIDTH (w-full max-w-2xl = 672px) & DYNAMIC MAX HEIGHT (max-h-[85vh]) ─
    let sync_modal_bounds = {
        let parent_win = parent.clone();
        let modal_clamp = modal_clamp.clone();
        let width_strut = width_strut.clone();
        let body_scroll = body_scroll.clone();
        let platforms_wrap = platforms_wrap.clone();
        let preset_row = preset_row.clone();
        let subs_flow = subs_flow.clone();
        let sb_flow = sb_flow.clone();
        let state = state.clone();
        Rc::new(move || {
            let pw = parent_win.width();
            let ph = parent_win.height();
            let eff_w = if pw > 0 { pw } else { 820 };
            let eff_h = if ph > 0 { ph } else { 580 };

            let target_w = (eff_w - 48).clamp(360, 672);
            let inner_wrap_w = (target_w - 76).max(240);
            width_strut.set_size_request(target_w, 0);
            modal_clamp.set_maximum_size(target_w);
            modal_clamp.set_tightening_threshold(target_w);
            platforms_wrap.set_natural_line_length(inner_wrap_w);
            preset_row.set_natural_line_length(inner_wrap_w);
            subs_flow.set_natural_line_length(inner_wrap_w);
            sb_flow.set_natural_line_length(inner_wrap_w);

            let has_preview = {
                let st = state.borrow();
                st.step > 0 && !st.title.is_empty()
            };
            let chrome_h = if has_preview { 200 } else { 130 };
            let max_modal_h = (eff_h * 85) / 100;
            let max_body_h = (max_modal_h - chrome_h).max(160);
            body_scroll.set_max_content_height(max_body_h);
        })
    };
    sync_modal_bounds();

    // Track live parent window resizes (defer 1 tick so parent.width()/height() reflect post-layout client size)
    if let Some(surface) = parent.surface() {
        let s1 = sync_modal_bounds.clone();
        let h_w = surface.connect_width_notify(move |_| {
            let s = s1.clone();
            glib::idle_add_local_once(move || s());
        });
        let s2 = sync_modal_bounds.clone();
        let h_h = surface.connect_height_notify(move |_| {
            let s = s2.clone();
            glib::idle_add_local_once(move || s());
        });
        let h_w_cell = Rc::new(RefCell::new(Some(h_w)));
        let h_h_cell = Rc::new(RefCell::new(Some(h_h)));
        let surf_c = surface.clone();
        dialog.connect_closed(move |_| {
            if let Some(id) = h_w_cell.borrow_mut().take() {
                surf_c.disconnect(id);
            }
            if let Some(id) = h_h_cell.borrow_mut().take() {
                surf_c.disconnect(id);
            }
        });
    }

    // ─── HELPER: RENDER LOCKED 76x48 THUMBNAIL ────────────────────────────
    let update_thumbs = {
        let state = state.clone();
        let preview_thumb_holder = preview_thumb_holder.clone();
        Rc::new(move || {
            let (tex, is_torrent, is_audio) = {
                let st = state.borrow();
                (
                    st.thumb_texture.clone(),
                    st.config.download_type == DownloadType::Torrent,
                    st.config.download_type == DownloadType::Audio,
                )
            };
            let fallback_icon = if is_torrent {
                "alluvium-magnet-symbolic"
            } else if is_audio {
                "alluvium-music-symbolic"
            } else {
                "alluvium-film-symbolic"
            };
            render_thumb(
                &preview_thumb_holder,
                tex.as_ref(),
                fallback_icon,
                76,
                48,
                20,
                "alluvium-mini-thumb",
            );
        })
    };

    // ─── HELPER: REBUILD SUBTITLE CHIPS ───────────────────────────────────
    let rebuild_subtitle_chips = {
        let state = state.clone();
        let subs_flow = subs_flow.clone();
        let subs_empty_lbl = subs_empty_lbl.clone();
        let subs_auto_check = subs_auto_check.clone();
        Rc::new(move || {
            while let Some(child) = subs_flow.first_child() {
                subs_flow.remove(&child);
            }
            let include_auto = subs_auto_check.is_active();
            let (langs, selected_snapshot) = {
                let st = state.borrow();
                let mut map: std::collections::BTreeMap<String, bool> = std::collections::BTreeMap::new();
                if let Some(ref info) = st.media_info {
                    for k in &info.subtitles {
                        map.insert(k.clone(), false);
                    }
                    if include_auto {
                        for k in &info.auto_subtitles {
                            map.entry(k.clone()).or_insert(true);
                        }
                    }
                }
                (map, st.selected_sub_langs.clone())
            };

            subs_empty_lbl.set_visible(langs.is_empty());
            for (lang, is_auto) in langs.into_iter().take(48) {
                let label = if is_auto {
                    format!("{} (auto)", lang)
                } else {
                    lang.clone()
                };
                let btn = gtk4::ToggleButton::with_label(&label);
                btn.add_css_class("alluvium-chip");
                btn.set_active(selected_snapshot.contains(&lang));
                let st = state.clone();
                let l = lang.clone();
                btn.connect_toggled(move |b| {
                    let mut s = st.borrow_mut();
                    if b.is_active() {
                        s.selected_sub_langs.insert(l.clone());
                    } else {
                        s.selected_sub_langs.remove(&l);
                    }
                });
                subs_flow.append(&btn);
            }
        })
    };

    // ─── HELPER: SYNC CONFIG FROM WIDGETS ─────────────────────────────────
    let is_audio_selected = Rc::new(Cell::new(false));
    let sync_config_from_ui = {
        let state = state.clone();
        let is_audio_selected = is_audio_selected.clone();
        let v_container_dd = v_container_dd.clone();
        let a_container_dd = a_container_dd.clone();
        let res_dd = res_dd.clone();
        let codec_dd = codec_dd.clone();
        let fps_dd = fps_dd.clone();
        let bitrate_dd = bitrate_dd.clone();
        let trim_check = trim_check.clone();
        let trim_start_entry = trim_start_entry.clone();
        let trim_end_entry = trim_end_entry.clone();
        let subs_enabled_check = subs_enabled_check.clone();
        let subs_auto_check = subs_auto_check.clone();
        let sub_mode_state = sub_mode_state.clone();
        let sub_fmt_state = sub_fmt_state.clone();
        let chk_embed_meta = chk_embed_meta.1.clone();
        let chk_embed_chapters = chk_embed_chapters.1.clone();
        let chk_embed_thumb = chk_embed_thumb.1.clone();
        let chk_export_thumb = chk_export_thumb.1.clone();
        let chk_export_desc = chk_export_desc.1.clone();
        let chk_export_json = chk_export_json.1.clone();
        let chk_split_chapters = chk_split_chapters.1.clone();

        Rc::new(move || {
            let mut st = state.borrow_mut();
            if st.config.download_type == DownloadType::Torrent {
                return;
            }
            let is_audio = is_audio_selected.get();
            st.config.download_type = if is_audio {
                DownloadType::Audio
            } else {
                DownloadType::Video
            };

            if is_audio {
                let (_, cont, afmt) = AUDIO_CONTAINERS
                    .get(a_container_dd.selected() as usize)
                    .cloned()
                    .unwrap_or(("MP3", Container::Mp3, AudioFormat::Mp3));
                st.config.container = cont;
                st.config.audio_format = Some(afmt);
            } else {
                let (_, cont) = VIDEO_CONTAINERS
                    .get(v_container_dd.selected() as usize)
                    .cloned()
                    .unwrap_or(("download.container.mp4", Container::Mp4));
                st.config.container = cont;
            }

            st.config.resolution = RESOLUTIONS
                .get(res_dd.selected() as usize)
                .map(|(_, r)| r.clone());
            st.config.video_codec = VIDEO_CODECS
                .get(codec_dd.selected() as usize)
                .map(|(_, c)| c.clone());
            st.config.fps = FPS_OPTIONS
                .get(fps_dd.selected() as usize)
                .map(|(_, f)| f.clone());
            st.config.audio_bitrate = AUDIO_BITRATES
                .get(bitrate_dd.selected() as usize)
                .map(|(_, b)| b.clone());

            st.trim_enabled = trim_check.is_active();
            if st.trim_enabled {
                let start = trim_start_entry.text().trim().to_string();
                let end = trim_end_entry.text().trim().to_string();
                st.config.trim = Some(TrimConfig {
                    start_time: if start.is_empty() { None } else { Some(start) },
                    end_time: if end.is_empty() { None } else { Some(end) },
                });
            } else {
                st.config.trim = None;
            }

            st.config.subtitles.enabled = subs_enabled_check.is_active();
            st.config.subtitles.include_auto = subs_auto_check.is_active();
            st.config.subtitles.mode = sub_mode_state.borrow().clone();
            st.config.subtitles.format = sub_fmt_state.borrow().clone();
            st.config.subtitles.languages = st.selected_sub_langs.iter().cloned().collect();

            st.config.metadata.embed_metadata = chk_embed_meta.is_active();
            st.config.metadata.embed_chapters = chk_embed_chapters.is_active();
            st.config.metadata.embed_thumbnail = chk_embed_thumb.is_active();
            st.config.metadata.export_thumbnail = chk_export_thumb.is_active();
            st.config.metadata.export_description = chk_export_desc.is_active();
            st.config.metadata.export_info_json = chk_export_json.is_active();
            st.config.metadata.split_chapters = chk_split_chapters.is_active();

            let sb_rem: Vec<String> = st.sb_remove.iter().cloned().collect();
            if sb_rem.is_empty() && st.sb_mark.is_empty() {
                st.config.sponsor_block = None;
            } else {
                let mark = st.sb_mark.clone();
                st.config.sponsor_block = Some(SponsorBlockConfig {
                    remove_categories: sb_rem,
                    mark_categories: mark,
                });
            }
        })
    };

    // ─── HELPER: REBUILD REVIEW TABLE ─────────────────────────────────────
    let refresh_review = {
        let state = state.clone();
        let parent_win = parent.clone();
        let i18n = i18n.clone();
        let review_table = review_table.clone();

        Rc::new(move || {
            let rows: Vec<(String, String, bool)> = {
                let st = state.borrow();
                let mut rows: Vec<(String, String, bool)> = Vec::new();
                if st.config.download_type == DownloadType::Torrent {
                    rows.push(("Type".into(), "BitTorrent".into(), false));
                    rows.push(("Engine".into(), "aria2c (DHT / PEX / LPD enabled)".into(), false));
                    let src = if st.url.to_ascii_lowercase().starts_with("magnet:") {
                        "Magnet Link"
                    } else {
                        "Torrent File"
                    };
                    rows.push(("Source".into(), src.into(), false));
                    rows.push(("Max Connections".into(), init_aria_conn.to_string(), false));
                    rows.push(("Output".into(), st.config.output_dir.clone(), true));
                } else {
                    let kind = if st.config.download_type == DownloadType::Audio {
                        "audio"
                    } else {
                        "video"
                    };
                    rows.push(("Type".into(), kind.into(), false));
                    rows.push((
                        "Container".into(),
                        format!("{:?}", st.config.container).to_uppercase(),
                        false,
                    ));
                    if st.config.download_type == DownloadType::Video {
                        let res = match st.config.resolution.as_ref().unwrap_or(&Resolution::Best) {
                            Resolution::Best => "best",
                            Resolution::P4320 => "4320p",
                            Resolution::P2160 => "2160p",
                            Resolution::P1440 => "1440p",
                            Resolution::P1080 => "1080p",
                            Resolution::P720 => "720p",
                            Resolution::P480 => "480p",
                            Resolution::P360 => "360p",
                        };
                        let codec = match st.config.video_codec.as_ref().unwrap_or(&VideoCodec::Best) {
                            VideoCodec::Best => "best",
                            VideoCodec::H264 => "h264",
                            VideoCodec::Vp9 => "vp9",
                            VideoCodec::Av1 => "av1",
                            VideoCodec::Hevc => "hevc",
                        };
                        let fps = match st.config.fps.as_ref().unwrap_or(&Fps::Best) {
                            Fps::Best => "best",
                            Fps::F60 => "60",
                            Fps::F30 => "30",
                        };
                        rows.push(("Resolution".into(), res.into(), false));
                        rows.push(("Video Codec".into(), codec.into(), false));
                        rows.push(("FPS".into(), fps.into(), false));
                    } else {
                        let br = match st.config.audio_bitrate.as_ref().unwrap_or(&AudioBitrate::Best) {
                            AudioBitrate::Best => "best",
                            AudioBitrate::K320 => "320k",
                            AudioBitrate::K256 => "256k",
                            AudioBitrate::K192 => "192k",
                            AudioBitrate::K128 => "128k",
                        };
                        rows.push(("Bitrate".into(), br.into(), false));
                    }

                    if st.config.subtitles.enabled {
                        let langs = if st.config.subtitles.languages.is_empty() {
                            "default".to_string()
                        } else {
                            st.config.subtitles.languages.join(", ")
                        };
                        let mode = match st.config.subtitles.mode {
                            SubtitleMode::Embed => "embed",
                            SubtitleMode::BurnIn => "burnIn",
                            SubtitleMode::Sidecar => "sidecar",
                        };
                        rows.push(("Subtitles".into(), format!("{} ({})", langs, mode), false));
                    }

                    let mut meta_tags = Vec::new();
                    if st.config.metadata.embed_metadata {
                        meta_tags.push("tags");
                    }
                    if st.config.metadata.embed_thumbnail {
                        meta_tags.push("thumbnail");
                    }
                    if st.config.metadata.embed_chapters {
                        meta_tags.push("chapters");
                    }
                    rows.push((
                        "Metadata".into(),
                        if meta_tags.is_empty() {
                            "none".into()
                        } else {
                            meta_tags.join(", ")
                        },
                        false,
                    ));

                    if let Some(ref tr) = st.config.trim {
                        let s = tr.start_time.as_deref().unwrap_or("0");
                        let e = tr.end_time.as_deref().unwrap_or("end");
                        rows.push(("Trim".into(), format!("{} → {}", s, e), false));
                    }

                    rows.push(("Output".into(), st.config.output_dir.clone(), true));
                }
                rows
            };

            clear_box(&review_table);
            let total = rows.len();
            for (idx, (label, value, is_output)) in rows.into_iter().enumerate() {
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
                row.add_css_class("alluvium-review-row");
                if idx % 2 == 1 {
                    row.add_css_class("review-row-alt");
                }
                if idx + 1 == total {
                    row.add_css_class("review-row-last");
                }

                let lbl = gtk4::Label::new(Some(&label));
                lbl.set_halign(gtk4::Align::Start);
                lbl.add_css_class("alluvium-field-label");
                row.append(&lbl);

                let val_lbl = gtk4::Label::new(Some(&value));
                val_lbl.set_halign(gtk4::Align::End);
                val_lbl.set_hexpand(true);
                val_lbl.set_width_chars(1);
                val_lbl.set_max_width_chars(38);
                val_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
                val_lbl.add_css_class("alluvium-mono");
                val_lbl.add_css_class("alluvium-xs");
                row.append(&val_lbl);

                if is_output {
                    let browse_icon = gtk4::Image::from_icon_name("alluvium-folder-open-symbolic");
                    browse_icon.set_pixel_size(13);
                    let dir_btn = gtk4::Button::builder()
                        .child(&browse_icon)
                        .tooltip_text(i18n.borrow().t("common.browse"))
                        .valign(gtk4::Align::Center)
                        .build();
                    dir_btn.add_css_class("alluvium-ghost-btn");
                    let pwin = parent_win.clone();
                    let st = state.clone();
                    let vlbl = val_lbl.clone();
                    let folder_title = i18n.borrow().t("download.select_output_folder");
                    dir_btn.connect_clicked(move |_| {
                        let fd = gtk4::FileDialog::builder()
                            .title(&folder_title)
                            .build();
                        let st = st.clone();
                        let vlbl = vlbl.clone();
                        fd.select_folder(Some(&pwin), gio::Cancellable::NONE, move |res| {
                            if let Ok(file) = res {
                                if let Some(path) = file.path() {
                                    let p = path.to_string_lossy().to_string();
                                    st.borrow_mut().config.output_dir = p.clone();
                                    vlbl.set_text(&p);
                                }
                            }
                        });
                    });
                    row.append(&dir_btn);
                }

                review_table.append(&row);
            }
        })
    };

    // ─── HELPER: NAVIGATE BETWEEN STEPS ───────────────────────────────────
    let go_to_step = {
        let state = state.clone();
        let body_scroll = body_scroll.clone();
        let stack = stack.clone();
        let step_dots = step_dots.clone();
        let step_caption = step_caption.clone();
        let preview_strip = preview_strip.clone();
        let preview_title_lbl = preview_title_lbl.clone();
        let preview_meta_lbl = preview_meta_lbl.clone();
        let back_btn = back_btn.clone();
        let primary_btn = primary_btn.clone();
        let url_entry = url_entry.clone();
        let i18n = i18n.clone();
        let sync_config_from_ui = sync_config_from_ui.clone();
        let refresh_review = refresh_review.clone();
        let update_thumbs = update_thumbs.clone();
        let sync_modal_bounds = sync_modal_bounds.clone();

        Rc::new(move |target: usize| {
            sync_config_from_ui();
            {
                let mut st = state.borrow_mut();
                st.step = target;
            }
            body_scroll.vadjustment().set_value(0.0);
            stack.set_visible_child_name(&format!("step{}", target));

            let (is_torrent, title, uploader, platform, duration) = {
                let st = state.borrow();
                (
                    st.config.download_type == DownloadType::Torrent,
                    st.title.clone(),
                    st.uploader.clone(),
                    st.platform.clone(),
                    st.duration,
                )
            };

            let display_count = if is_torrent { 2 } else { 5 };
            let display_index = if is_torrent && target == 4 { 1 } else { target };
            for (idx, dot) in step_dots.iter().enumerate() {
                dot.set_visible(idx < display_count);
                if idx <= display_index {
                    dot.add_css_class("dot-active");
                } else {
                    dot.remove_css_class("dot-active");
                }
            }

            let tr = i18n.borrow();
            let step_key = match target {
                0 => "download.steps.url",
                1 => "download.steps.quality",
                2 => "download.steps.subtitles",
                3 => "download.steps.metadata",
                _ => "download.steps.review",
            };
            step_caption.set_text(&tr.t(step_key));

            if target > 0 && !title.is_empty() {
                preview_title_lbl.set_text(&title);
                let mut meta_parts = Vec::new();
                if !uploader.is_empty() {
                    meta_parts.push(uploader);
                }
                if !platform.is_empty() {
                    meta_parts.push(platform);
                }
                if let Some(d) = duration {
                    if d > 0.0 {
                        meta_parts.push(format_duration(d));
                    }
                }
                preview_meta_lbl.set_text(&meta_parts.join(" · "));
                update_thumbs();
                preview_strip.set_visible(true);
            } else {
                preview_strip.set_visible(false);
            }

            sync_modal_bounds();

            back_btn.set_sensitive(target > 0);
            match target {
                0 => {
                    primary_btn.set_sensitive(!url_entry.text().trim().is_empty());
                    set_primary_btn_content(&primary_btn, None, &tr.t("download.fetch"), None, false);
                }
                4 => {
                    drop(tr);
                    refresh_review();
                    primary_btn.set_sensitive(true);
                    set_primary_btn_content(
                        &primary_btn,
                        Some("alluvium-download-symbolic"),
                        &i18n.borrow().t("download.start"),
                        None,
                        false,
                    );
                }
                _ => {
                    primary_btn.set_sensitive(true);
                    set_primary_btn_content(
                        &primary_btn,
                        None,
                        &tr.t("common.next"),
                        Some("alluvium-chevron-right-symbolic"),
                        false,
                    );
                }
            }
        })
    };

    // ─── INTERACTIVE SIGNALS ──────────────────────────────────────────────
    {
        let state = state.clone();
        let primary_btn = primary_btn.clone();
        url_entry.connect_changed(move |entry| {
            let st = state.borrow();
            if st.step == 0 && !st.fetching {
                primary_btn.set_sensitive(!entry.text().trim().is_empty());
            }
        });
    }

    {
        let url_entry = url_entry.clone();
        paste_btn.connect_clicked(move |_| {
            if let Some(display) = gdk::Display::default() {
                let entry = url_entry.clone();
                display
                    .clipboard()
                    .read_text_async(gio::Cancellable::NONE, move |res| {
                        if let Ok(Some(text)) = res {
                            entry.set_text(text.trim());
                        }
                    });
            }
        });
    }

    {
        let parent_win = parent.clone();
        let url_entry = url_entry.clone();
        let state = state.clone();
        let go_to_step = go_to_step.clone();
        let torrent_title = i18n.borrow().t("download.select_torrent_file");
        torrent_btn.connect_clicked(move |_| {
            let filter = gtk4::FileFilter::new();
            filter.set_name(Some("BitTorrent File (*.torrent)"));
            filter.add_pattern("*.torrent");
            let filters = gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);

            let fd = gtk4::FileDialog::builder()
                .title(&torrent_title)
                .filters(&filters)
                .build();
            let entry = url_entry.clone();
            let st = state.clone();
            let go = go_to_step.clone();
            fd.open(Some(&parent_win), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        let p = path.to_string_lossy().to_string();
                        entry.set_text(&p);
                        {
                            let mut s = st.borrow_mut();
                            s.url = p.clone();
                            s.title = extract_torrent_name(&p);
                            s.uploader = "BitTorrent".to_string();
                            s.platform = "bittorrent".to_string();
                            s.thumbnail = None;
                            s.thumb_texture = None;
                            s.duration = None;
                            s.config.download_type = DownloadType::Torrent;
                        }
                        go(4);
                    }
                }
            });
        });
    }

    // Video / Audio segmented button switching
    {
        let is_audio = is_audio_selected.clone();
        let v_btn = type_video_btn.clone();
        let a_btn = type_audio_btn.clone();
        let v_grid = video_grid.clone();
        let a_grid = audio_grid.clone();
        type_video_btn.connect_clicked(move |_| {
            is_audio.set(false);
            v_btn.add_css_class("seg-active");
            a_btn.remove_css_class("seg-active");
            v_grid.set_visible(true);
            a_grid.set_visible(false);
        });
    }
    {
        let is_audio = is_audio_selected.clone();
        let v_btn = type_video_btn.clone();
        let a_btn = type_audio_btn.clone();
        let v_grid = video_grid.clone();
        let a_grid = audio_grid.clone();
        type_audio_btn.connect_clicked(move |_| {
            is_audio.set(true);
            a_btn.add_css_class("seg-active");
            v_btn.remove_css_class("seg-active");
            v_grid.set_visible(false);
            a_grid.set_visible(true);
        });
    }

    // Trim controls + live Selected/Total updater
    let update_trim_summary = {
        let state = state.clone();
        let trim_selected_lbl = trim_selected_lbl.clone();
        let trim_total_lbl = trim_total_lbl.clone();
        Rc::new(move || {
            let st = state.borrow();
            let max_d = st.duration.filter(|d| *d > 0.0).unwrap_or(300.0);
            let sel_d = (st.trim_end - st.trim_start).max(0.0);
            trim_selected_lbl.set_text(&ytdlp_manager::format_seconds_to_timestamp(sel_d));
            trim_total_lbl.set_text(&ytdlp_manager::format_seconds_to_timestamp(max_d));
        })
    };

    let updating_trim = Rc::new(Cell::new(false));
    {
        let trim_controls = trim_controls.clone();
        let update_sum = update_trim_summary.clone();
        trim_check.connect_toggled(move |chk| {
            trim_controls.set_visible(chk.is_active());
            if chk.is_active() {
                update_sum();
            }
        });
    }
    {
        let guard = updating_trim.clone();
        let start_entry = trim_start_entry.clone();
        let end_scale = trim_end_scale.clone();
        let st = state.clone();
        let update_sum = update_trim_summary.clone();
        trim_start_scale.connect_value_changed(move |sc| {
            if guard.get() {
                return;
            }
            guard.set(true);
            let mut val = sc.value();
            let end_val = end_scale.value();
            if val > end_val {
                val = end_val;
                sc.set_value(val);
            }
            st.borrow_mut().trim_start = val;
            start_entry.set_text(&ytdlp_manager::format_seconds_to_timestamp(val));
            update_sum();
            guard.set(false);
        });
    }
    {
        let guard = updating_trim.clone();
        let end_entry = trim_end_entry.clone();
        let start_scale = trim_start_scale.clone();
        let st = state.clone();
        let update_sum = update_trim_summary.clone();
        trim_end_scale.connect_value_changed(move |sc| {
            if guard.get() {
                return;
            }
            guard.set(true);
            let mut val = sc.value();
            let start_val = start_scale.value();
            if val < start_val {
                val = start_val;
                sc.set_value(val);
            }
            st.borrow_mut().trim_end = val;
            end_entry.set_text(&ytdlp_manager::format_seconds_to_timestamp(val));
            update_sum();
            guard.set(false);
        });
    }
    {
        let guard = updating_trim.clone();
        let start_scale = trim_start_scale.clone();
        let st = state.clone();
        let update_sum = update_trim_summary.clone();
        trim_start_entry.connect_changed(move |entry| {
            if guard.get() {
                return;
            }
            if let Some(sec) = ytdlp_manager::parse_time_to_seconds(&entry.text()) {
                let dur = st.borrow().duration.filter(|d| *d > 0.0).unwrap_or(300.0);
                guard.set(true);
                let clamped = sec.clamp(0.0, dur);
                st.borrow_mut().trim_start = clamped;
                start_scale.set_value(clamped);
                update_sum();
                guard.set(false);
            }
        });
    }
    {
        let guard = updating_trim.clone();
        let end_scale = trim_end_scale.clone();
        let st = state.clone();
        let update_sum = update_trim_summary.clone();
        trim_end_entry.connect_changed(move |entry| {
            if guard.get() {
                return;
            }
            if let Some(sec) = ytdlp_manager::parse_time_to_seconds(&entry.text()) {
                let dur = st.borrow().duration.filter(|d| *d > 0.0).unwrap_or(300.0);
                guard.set(true);
                let clamped = sec.clamp(0.0, dur);
                st.borrow_mut().trim_end = clamped;
                end_scale.set_value(clamped);
                update_sum();
                guard.set(false);
            }
        });
    }

    let set_trim_range = {
        let guard = updating_trim.clone();
        let start_entry = trim_start_entry.clone();
        let end_entry = trim_end_entry.clone();
        let start_scale = trim_start_scale.clone();
        let end_scale = trim_end_scale.clone();
        let st = state.clone();
        let update_sum = update_trim_summary.clone();
        Rc::new(move |start: f64, end: f64| {
            guard.set(true);
            st.borrow_mut().trim_start = start;
            st.borrow_mut().trim_end = end;
            start_entry.set_text(&ytdlp_manager::format_seconds_to_timestamp(start));
            end_entry.set_text(&ytdlp_manager::format_seconds_to_timestamp(end));
            start_scale.set_value(start);
            end_scale.set_value(end);
            update_sum();
            guard.set(false);
        })
    };

    {
        let st = state.clone();
        let set_range = set_trim_range.clone();
        preset_full.connect_clicked(move |_| {
            let dur = st.borrow().duration.filter(|d| *d > 0.0).unwrap_or(300.0);
            set_range(0.0, dur);
        });
    }
    {
        let st = state.clone();
        let set_range = set_trim_range.clone();
        preset_30s.connect_clicked(move |_| {
            let dur = st.borrow().duration.filter(|d| *d > 0.0).unwrap_or(300.0);
            set_range(0.0, dur.min(30.0));
        });
    }
    {
        let st = state.clone();
        let set_range = set_trim_range.clone();
        preset_1m.connect_clicked(move |_| {
            let dur = st.borrow().duration.filter(|d| *d > 0.0).unwrap_or(300.0);
            set_range(0.0, dur.min(60.0));
        });
    }
    {
        let st = state.clone();
        let set_range = set_trim_range.clone();
        preset_last30.connect_clicked(move |_| {
            let dur = st.borrow().duration.filter(|d| *d > 0.0).unwrap_or(300.0);
            set_range((dur - 30.0).max(0.0), dur);
        });
    }

    // Subtitles toggle & auto-subs toggle
    {
        let details = subs_details.clone();
        subs_enabled_check.connect_toggled(move |chk| {
            details.set_visible(chk.is_active());
        });
    }
    {
        let rebuild = rebuild_subtitle_chips.clone();
        subs_auto_check.connect_toggled(move |_| {
            rebuild();
        });
    }

    // ─── FETCH ACTION ─────────────────────────────────────────────────────
    let trigger_fetch = {
        let state = state.clone();
        let core = core.clone();
        let i18n = i18n.clone();
        let url_entry = url_entry.clone();
        let url_error_box = url_error_box.clone();
        let url_error_lbl = url_error_lbl.clone();
        let torrent_btn = torrent_btn.clone();
        let primary_btn = primary_btn.clone();
        let go_to_step = go_to_step.clone();
        let rebuild_subtitle_chips = rebuild_subtitle_chips.clone();
        let trim_start_scale = trim_start_scale.clone();
        let trim_end_scale = trim_end_scale.clone();
        let tick_labels = tick_labels.clone();
        let preset_last30 = preset_last30.clone();
        let is_audio_selected = is_audio_selected.clone();
        let set_trim_range = set_trim_range.clone();
        let update_thumbs = update_thumbs.clone();

        Rc::new(move || {
            let raw_url = url_entry.text().trim().to_string();
            if raw_url.is_empty() {
                return;
            }
            if state.borrow().fetching {
                return;
            }
            url_error_box.set_visible(false);

            if is_torrent_input(&raw_url) {
                {
                    let mut st = state.borrow_mut();
                    st.url = raw_url.clone();
                    st.title = extract_torrent_name(&raw_url);
                    st.uploader = "BitTorrent".to_string();
                    st.platform = "bittorrent".to_string();
                    st.thumbnail = None;
                    st.thumb_texture = None;
                    st.duration = None;
                    st.config.download_type = DownloadType::Torrent;
                }
                go_to_step(4);
                return;
            }

            {
                let mut st = state.borrow_mut();
                st.fetching = true;
                st.url = raw_url.clone();
                st.thumb_texture = None;
                if st.config.download_type == DownloadType::Torrent {
                    st.config.download_type = if is_audio_selected.get() {
                        DownloadType::Audio
                    } else {
                        DownloadType::Video
                    };
                }
            }
            url_entry.set_sensitive(false);
            torrent_btn.set_sensitive(false);
            primary_btn.set_sensitive(false);
            set_primary_btn_content(&primary_btn, None, &i18n.borrow().t("download.fetching"), None, true);

            let (tx, rx) = async_channel::bounded::<Result<MediaInfo, String>>(1);
            let (ytdlp_path, extra_args) = {
                let s = core.settings.read().unwrap();
                (s.ytdlp_path.clone(), s.ytdlp_discovery_args.clone())
            };
            let local_dir = get_binaries_dir();
            core.rt.spawn(async move {
                let res = tokio::task::spawn_blocking(move || {
                    ytdlp_manager::fetch_media_info(
                        &raw_url,
                        ytdlp_path.as_deref(),
                        extra_args.as_deref(),
                        Some(&local_dir),
                    )
                })
                .await;
                let out = match res {
                    Ok(Ok(info)) => Ok(info),
                    Ok(Err(e)) => Err(e.to_string()),
                    Err(e) => Err(e.to_string()),
                };
                let _ = tx.send(out).await;
            });

            let st = state.clone();
            let core_c = core.clone();
            let i18n_c = i18n.clone();
            let u_entry = url_entry.clone();
            let t_btn = torrent_btn.clone();
            let err_box = url_error_box.clone();
            let err_lbl = url_error_lbl.clone();
            let pbtn = primary_btn.clone();
            let go = go_to_step.clone();
            let rebuild_subs = rebuild_subtitle_chips.clone();
            let sc_start = trim_start_scale.clone();
            let sc_end = trim_end_scale.clone();
            let ticks = tick_labels.clone();
            let p_last30 = preset_last30.clone();
            let set_range = set_trim_range.clone();
            let upd_thumbs = update_thumbs.clone();

            glib::spawn_future_local(async move {
                if let Ok(result) = rx.recv().await {
                    st.borrow_mut().fetching = false;
                    u_entry.set_sensitive(true);
                    t_btn.set_sensitive(true);

                    match result {
                        Ok(info) => {
                            let dur = info.duration.filter(|d| *d > 0.0).unwrap_or(300.0);
                            let thumb_url = if info.thumbnail.is_empty() {
                                None
                            } else {
                                Some(info.thumbnail.clone())
                            };
                            {
                                let mut s = st.borrow_mut();
                                s.title = info.title.clone();
                                s.uploader = info.uploader.clone().unwrap_or_default();
                                s.platform = info.platform.clone();
                                s.thumbnail = thumb_url.clone();
                                s.duration = info.duration;
                                s.media_info = Some(info);
                                s.selected_sub_langs.clear();
                            }

                            sc_start.set_range(0.0, dur);
                            sc_end.set_range(0.0, dur);
                            for (idx, lbl) in ticks.iter().enumerate() {
                                let frac = idx as f64 / 4.0;
                                lbl.set_text(&ytdlp_manager::format_seconds_to_timestamp(dur * frac));
                            }
                            p_last30.set_visible(dur > 60.0);
                            set_range(0.0, dur);

                            rebuild_subs();
                            go(1);

                            // Load thumbnail image asynchronously and pre-populate shared cache for queue cards
                            if let Some(url) = thumb_url {
                                let (ttx, trx) = async_channel::bounded::<Vec<u8>>(1);
                                let req_url = url.clone();
                                core_c.rt.spawn(async move {
                                    if let Ok(resp) = reqwest::get(&req_url).await {
                                        if let Ok(bytes) = resp.bytes().await {
                                            let _ = ttx.send(bytes.to_vec()).await;
                                        }
                                    }
                                });
                                let st_thumb = st.clone();
                                let upd = upd_thumbs.clone();
                                glib::spawn_future_local(async move {
                                    if let Ok(data) = trx.recv().await {
                                        if let Ok(tex) = gdk::Texture::from_bytes(&glib::Bytes::from_owned(data)) {
                                            cache_thumbnail(&url, tex.clone());
                                            st_thumb.borrow_mut().thumb_texture = Some(tex);
                                            upd();
                                        }
                                    }
                                });
                            }
                        }
                        Err(err_msg) => {
                            err_lbl.set_text(&err_msg);
                            err_box.set_visible(true);
                            pbtn.set_sensitive(!u_entry.text().trim().is_empty());
                            set_primary_btn_content(
                                &pbtn,
                                None,
                                &i18n_c.borrow().t("download.fetch"),
                                None,
                                false,
                            );
                        }
                    }
                }
            });
        })
    };

    {
        let fetch = trigger_fetch.clone();
        url_entry.connect_activate(move |_| fetch());
    }

    {
        let state = state.clone();
        let go_to_step = go_to_step.clone();
        back_btn.connect_clicked(move |_| {
            let (cur, is_torrent) = {
                let st = state.borrow();
                (st.step, st.config.download_type == DownloadType::Torrent)
            };
            if is_torrent && cur == 4 {
                go_to_step(0);
            } else if cur > 0 {
                go_to_step(cur - 1);
            }
        });
    }

    {
        let state = state.clone();
        let core = core.clone();
        let dialog_c = dialog.clone();
        let trigger_fetch = trigger_fetch.clone();
        let go_to_step = go_to_step.clone();
        let sync_config_from_ui = sync_config_from_ui.clone();
        let on_toast = on_toast.clone();

        primary_btn.connect_clicked(move |_| {
            let step = state.borrow().step;
            match step {
                0 => trigger_fetch(),
                1..=3 => go_to_step(step + 1),
                _ => {
                    sync_config_from_ui();
                    let (url, cfg, title, thumb, platform) = {
                        let st = state.borrow();
                        (
                            st.url.clone(),
                            st.config.clone(),
                            if st.title.is_empty() {
                                st.url.clone()
                            } else {
                                st.title.clone()
                            },
                            st.thumbnail.clone(),
                            if st.platform.is_empty() {
                                "Web".to_string()
                            } else {
                                st.platform.clone()
                            },
                        )
                    };
                    core.queue.enqueue(
                        &core.rt,
                        url,
                        cfg,
                        title.clone(),
                        thumb,
                        platform,
                        core.settings.clone(),
                        core.db.clone(),
                        core.events.clone(),
                    );
                    on_toast(format!("Added to queue: {}", title));
                    dialog_c.close();
                }
            }
        });
    }

    dialog.present(Some(parent));
    url_entry.grab_focus();
}

fn make_dropdown(labels: &[&str], selected: u32) -> gtk4::DropDown {
    let dd = gtk4::DropDown::new(Some(gtk4::StringList::new(labels)), gtk4::Expression::NONE);
    dd.add_css_class("alluvium-dropdown");
    dd.set_selected(selected);
    dd.set_hexpand(true);
    dd
}

fn labeled_field(label: &str, widget: &impl IsA<gtk4::Widget>) -> gtk4::Box {
    let col = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    col.set_hexpand(true);
    let lbl = gtk4::Label::new(Some(label));
    lbl.set_halign(gtk4::Align::Start);
    lbl.add_css_class("alluvium-field-label");
    col.append(&lbl);
    col.append(widget);
    col
}

fn make_check_row(label: &str, active: bool) -> (gtk4::Box, gtk4::CheckButton) {
    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    row.add_css_class("alluvium-check-row");
    let chk = gtk4::CheckButton::with_label(label);
    chk.set_active(active);
    chk.set_hexpand(true);
    row.append(&chk);
    (row, chk)
}

fn set_primary_btn_content(
    btn: &gtk4::Button,
    leading_icon: Option<&str>,
    label: &str,
    trailing_icon: Option<&str>,
    spinning: bool,
) {
    let inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    inner.set_halign(gtk4::Align::Center);
    if spinning {
        let sp = gtk4::Spinner::new();
        sp.start();
        inner.append(&sp);
    } else if let Some(ic) = leading_icon {
        let img = gtk4::Image::from_icon_name(ic);
        img.set_pixel_size(14);
        inner.append(&img);
    }
    inner.append(&gtk4::Label::new(Some(label)));
    if let Some(ic) = trailing_icon {
        let img = gtk4::Image::from_icon_name(ic);
        img.set_pixel_size(14);
        inner.append(&img);
    }
    btn.set_child(Some(&inner));
}

fn render_thumb(
    holder: &gtk4::Box,
    texture: Option<&gdk::Texture>,
    fallback_icon: &str,
    width: i32,
    height: i32,
    icon_size: i32,
    css_class: &str,
) {
    if let Some(tex) = texture {
        apply_thumb_texture(holder, tex, width, height);
    } else {
        clear_box(holder);
        holder.append(&make_icon_tile(
            fallback_icon,
            icon_size,
            width,
            height,
            css_class,
        ));
    }
}
