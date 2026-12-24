use crate::core::subtitle_generator::GeneratorPipeline;
use crate::core::types::{
    BinaryDownloadProgress, SubtitleCompleteEvent, SubtitleErrorEvent, SubtitleProgressEvent,
};
use crate::core::{binary_manager, downloader, emit, get_binaries_dir, open_folder, AppCore, AppEvent};
use crate::i18n::I18n;
use crate::ui::make_page_header;
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

const WHISPER_MODELS: &[(&str, &str)] = &[
    ("tiny", "ai_subtitles.whisper_config.tiny"),
    ("base", "ai_subtitles.whisper_config.base"),
    ("small", "ai_subtitles.whisper_config.small"),
    ("medium", "ai_subtitles.whisper_config.medium"),
    ("large-v3", "ai_subtitles.whisper_config.large_v3"),
];

#[derive(Clone)]
pub struct SubtitleView {
    pub root: gtk4::Box,
    core: Arc<AppCore>,
    selected_path: Rc<RefCell<Option<String>>>,
    running: Rc<Cell<bool>>,
    generate_btn: gtk4::Button,
    progress_card: gtk4::Box,
    stage_lbl: gtk4::Label,
    progress_bar: gtk4::ProgressBar,
    percent_lbl: gtk4::Label,
    result_card: gtk4::Box,
    result_path_lbl: gtk4::Label,
    result_srt: Rc<RefCell<Option<String>>>,
    error_card: gtk4::Box,
    error_lbl: gtk4::Label,
}

impl SubtitleView {
    pub fn new(
        window: adw::ApplicationWindow,
        core: Arc<AppCore>,
        i18n: Rc<RefCell<I18n>>,
    ) -> Self {
        let t = |key: &str| i18n.borrow().t(key);

        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);

        let (header, _, _, _) = make_page_header(
            "alluvium-message-square-symbolic",
            &t("sidebar.subtitle_generator"),
        );
        root.append(&header);

        let scroll = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vexpand(true)
            .build();
        let clamp = adw::Clamp::builder()
            .maximum_size(600)
            .tightening_threshold(460)
            .build();

        let body = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
        body.set_margin_top(12);
        body.set_margin_bottom(24);
        body.set_margin_start(20);
        body.set_margin_end(20);

        // Single clean Alluvium card matching SubtitleGeneratorPage.tsx
        let main_card = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
        main_card.add_css_class("alluvium-card");
        main_card.set_margin_top(4);

        // Video File input + Browse button
        let file_section = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        let file_lbl = gtk4::Label::new(Some(&t("download.type.video")));
        file_lbl.set_halign(gtk4::Align::Start);
        file_lbl.add_css_class("heading");
        file_section.append(&file_lbl);

        let file_input_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let file_entry = gtk4::Entry::builder()
            .placeholder_text(t("ai_subtitles.drop_zone_subtitle"))
            .editable(false)
            .hexpand(true)
            .build();
        file_entry.add_css_class("alluvium-input");

        let browse_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let browse_icon = gtk4::Image::from_icon_name("alluvium-upload-symbolic");
        browse_icon.set_pixel_size(14);
        browse_content.append(&browse_icon);
        browse_content.append(&gtk4::Label::new(Some(&t("common.browse"))));
        let browse_btn = gtk4::Button::builder().child(&browse_content).build();
        browse_btn.add_css_class("alluvium-secondary-btn");

        file_input_row.append(&file_entry);
        file_input_row.append(&browse_btn);
        file_section.append(&file_input_row);
        main_card.append(&file_section);

        // Side-by-side 2-column grid: Whisper Model + Language (Optional)
        let two_col = gtk4::Box::new(gtk4::Orientation::Horizontal, 14);
        two_col.set_homogeneous(true);

        let model_col = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        let model_lbl = gtk4::Label::new(Some(&t("ai_subtitles.whisper_config.model")));
        model_lbl.set_halign(gtk4::Align::Start);
        model_lbl.add_css_class("heading");
        let model_labels: Vec<String> = WHISPER_MODELS.iter().map(|(_, key)| t(key)).collect();
        let model_refs: Vec<&str> = model_labels.iter().map(|s| s.as_str()).collect();
        let model_dropdown = gtk4::DropDown::new(
            Some(gtk4::StringList::new(&model_refs)),
            gtk4::Expression::NONE,
        );
        model_dropdown.add_css_class("alluvium-dropdown");
        model_dropdown.set_selected(1);
        model_dropdown.set_valign(gtk4::Align::Start);
        model_dropdown.set_hexpand(true);
        model_col.append(&model_lbl);
        model_col.append(&model_dropdown);

        let lang_col = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        let lang_lbl = gtk4::Label::new(Some(&t("ai_subtitles.whisper_config.language")));
        lang_lbl.set_halign(gtk4::Align::Start);
        lang_lbl.add_css_class("heading");
        let lang_entry = gtk4::Entry::builder()
            .placeholder_text("e.g. en, tr")
            .valign(gtk4::Align::Start)
            .build();
        lang_entry.add_css_class("alluvium-input");
        let lang_hint = gtk4::Label::new(Some(&t("ai_subtitles.whisper_config.language_hint")));
        lang_hint.set_halign(gtk4::Align::Start);
        lang_hint.add_css_class("alluvium-muted");
        lang_hint.add_css_class("alluvium-xs");
        lang_col.append(&lang_lbl);
        lang_col.append(&lang_entry);
        lang_col.append(&lang_hint);

        two_col.append(&model_col);
        two_col.append(&lang_col);
        main_card.append(&two_col);

        // Full-width Generate Subtitles primary button
        let gen_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        gen_content.set_halign(gtk4::Align::Center);
        let gen_icon = gtk4::Image::from_icon_name("alluvium-play-symbolic");
        gen_icon.set_pixel_size(14);
        gen_content.append(&gen_icon);
        gen_content.append(&gtk4::Label::new(Some(&t("ai_subtitles.generate"))));
        let generate_btn = gtk4::Button::builder()
            .child(&gen_content)
            .sensitive(false)
            .build();
        generate_btn.add_css_class("alluvium-primary-btn");
        generate_btn.set_margin_top(4);
        main_card.append(&generate_btn);

        body.append(&main_card);

        // Progress Card
        let progress_card = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        progress_card.add_css_class("alluvium-card");
        progress_card.set_visible(false);

        let prog_top = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let stage_lbl = gtk4::Label::new(Some(&t("ai_subtitles.stages.preparing")));
        stage_lbl.set_halign(gtk4::Align::Start);
        stage_lbl.set_hexpand(true);
        stage_lbl.add_css_class("heading");
        let percent_lbl = gtk4::Label::new(Some("0%"));
        percent_lbl.add_css_class("alluvium-muted");
        percent_lbl.add_css_class("alluvium-xs");
        prog_top.append(&stage_lbl);
        prog_top.append(&percent_lbl);

        let progress_bar = gtk4::ProgressBar::new();
        progress_bar.add_css_class("alluvium-progress");
        progress_card.append(&prog_top);
        progress_card.append(&progress_bar);
        body.append(&progress_card);

        // Result Card
        let result_card = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        result_card.add_css_class("alluvium-card");
        result_card.add_css_class("card-complete");
        result_card.set_visible(false);

        let ok_icon = gtk4::Image::from_icon_name("alluvium-check-circle-2-symbolic");
        ok_icon.add_css_class("success");
        result_card.append(&ok_icon);

        let res_col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
        res_col.set_hexpand(true);
        let res_heading = gtk4::Label::new(Some(&t("ai_subtitles.stages.complete")));
        res_heading.set_halign(gtk4::Align::Start);
        res_heading.add_css_class("heading");
        let result_path_lbl = gtk4::Label::new(None);
        result_path_lbl.set_halign(gtk4::Align::Start);
        result_path_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
        result_path_lbl.add_css_class("alluvium-muted");
        result_path_lbl.add_css_class("alluvium-xs");
        res_col.append(&res_heading);
        res_col.append(&result_path_lbl);
        result_card.append(&res_col);

        let open_srt_btn = gtk4::Button::builder()
            .label(t("queue.actions.open_folder"))
            .valign(gtk4::Align::Center)
            .build();
        open_srt_btn.add_css_class("alluvium-secondary-btn");
        result_card.append(&open_srt_btn);
        body.append(&result_card);

        // Error Card
        let error_card = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        error_card.add_css_class("alluvium-card");
        error_card.add_css_class("card-failed");
        error_card.set_visible(false);
        let err_icon = gtk4::Image::from_icon_name("alluvium-alert-circle-symbolic");
        err_icon.add_css_class("error");
        let error_lbl = gtk4::Label::new(None);
        error_lbl.set_halign(gtk4::Align::Start);
        error_lbl.set_wrap(true);
        error_lbl.set_hexpand(true);
        error_lbl.add_css_class("error");
        error_card.append(&err_icon);
        error_card.append(&error_lbl);
        body.append(&error_card);

        clamp.set_child(Some(&body));
        scroll.set_child(Some(&clamp));
        root.append(&scroll);

        let selected_path = Rc::new(RefCell::new(None::<String>));
        let running = Rc::new(Cell::new(false));
        let result_srt = Rc::new(RefCell::new(None::<String>));

        let view = Self {
            root,
            core,
            selected_path,
            running,
            generate_btn,
            progress_card,
            stage_lbl,
            progress_bar,
            percent_lbl,
            result_card,
            result_path_lbl,
            result_srt,
            error_card,
            error_lbl,
        };

        // File chooser
        {
            let win = window.clone();
            let sel = view.selected_path.clone();
            let entry = file_entry.clone();
            let gen_btn = view.generate_btn.clone();
            let running = view.running.clone();
            let res_card = view.result_card.clone();
            let err_card = view.error_card.clone();
            let res_srt = view.result_srt.clone();
            let select_video_title = t("ai_subtitles.select_video");
            browse_btn.connect_clicked(move |_| {
                let filter = gtk4::FileFilter::new();
                filter.set_name(Some("Video & Audio"));
                for pat in [
                    "*.mp4", "*.mkv", "*.webm", "*.avi", "*.mov", "*.m4v", "*.flv", "*.ts",
                    "*.mp3", "*.m4a", "*.wav", "*.flac",
                ] {
                    filter.add_pattern(pat);
                }
                let filters = gio::ListStore::new::<gtk4::FileFilter>();
                filters.append(&filter);

                let fd = gtk4::FileDialog::builder()
                    .title(&select_video_title)
                    .filters(&filters)
                    .build();

                let sel = sel.clone();
                let entry = entry.clone();
                let gen_btn = gen_btn.clone();
                let running = running.clone();
                let res_card = res_card.clone();
                let err_card = err_card.clone();
                let res_srt = res_srt.clone();
                fd.open(Some(&win), gio::Cancellable::NONE, move |res| {
                    if let Ok(file) = res {
                        if let Some(path) = file.path() {
                            let full = path.to_string_lossy().to_string();
                            entry.set_text(&full);
                            *sel.borrow_mut() = Some(full);
                            *res_srt.borrow_mut() = None;
                            res_card.set_visible(false);
                            err_card.set_visible(false);
                            gen_btn.set_sensitive(!running.get());
                        }
                    }
                });
            });
        }

        // Open output folder
        {
            let srt = view.result_srt.clone();
            open_srt_btn.connect_clicked(move |_| {
                if let Some(ref path) = *srt.borrow() {
                    let _ = open_folder(path);
                }
            });
        }

        // Start generation
        {
            let v = view.clone();
            let model_dropdown = model_dropdown.clone();
            let lang_entry = lang_entry.clone();
            let checking_whisper = t("ai_subtitles.stages.checking_whisper");
            view.generate_btn.connect_clicked(move |_| {
                if v.running.get() {
                    return;
                }
                let Some(video_path) = v.selected_path.borrow().clone() else {
                    return;
                };
                let model = WHISPER_MODELS
                    .get(model_dropdown.selected() as usize)
                    .map(|(id, _)| (*id).to_string())
                    .unwrap_or_else(|| "base".to_string());
                let lang_txt = lang_entry.text().trim().to_string();
                let language = if lang_txt.is_empty() {
                    None
                } else {
                    Some(lang_txt)
                };

                v.running.set(true);
                v.generate_btn.set_sensitive(false);
                v.progress_card.set_visible(true);
                v.result_card.set_visible(false);
                v.error_card.set_visible(false);
                v.stage_lbl.set_text(&checking_whisper);
                v.progress_bar.set_fraction(0.0);
                v.percent_lbl.set_text("0%");

                let core = v.core.clone();
                let (whisper_path, ffmpeg_path, ffprobe_path) = {
                    let s = core.settings.read().unwrap();
                    (
                        s.whisper_path.clone(),
                        s.ffmpeg_path.clone(),
                        s.ffprobe_path.clone(),
                    )
                };
                let events = core.events.clone();

                core.rt.spawn(async move {
                    let local_dir = get_binaries_dir();
                    if binary_manager::get_whisper_path(whisper_path.as_deref(), Some(&local_dir))
                        .is_none()
                    {
                        if let Err(e) = downloader::download_whisper_cpp(&events).await {
                            emit(
                                &events,
                                AppEvent::SubtitleError(SubtitleErrorEvent {
                                    error: e.to_string(),
                                }),
                            );
                            return;
                        }
                    }

                    let resolved_whisper =
                        binary_manager::get_whisper_path(whisper_path.as_deref(), Some(&local_dir))
                            .unwrap_or_default();
                    let is_cpp = resolved_whisper.ends_with("whisper")
                        || resolved_whisper.ends_with("main")
                        || resolved_whisper.ends_with("whisper.cpp")
                        || resolved_whisper.ends_with("whisper-cli");

                    if is_cpp {
                        let model_file = local_dir.join(format!("ggml-{}.bin", model));
                        if !model_file.exists() {
                            if let Err(e) = downloader::download_whisper_model(&events, &model).await
                            {
                                emit(
                                    &events,
                                    AppEvent::SubtitleError(SubtitleErrorEvent {
                                        error: e.to_string(),
                                    }),
                                );
                                return;
                            }
                        }
                    }

                    let pipeline = GeneratorPipeline {
                        video_path,
                        model,
                        language,
                        events: events.clone(),
                        whisper_path,
                        ffmpeg_path,
                        ffprobe_path,
                    };

                    if let Err(e) = pipeline.run().await {
                        pipeline.emit_error(&e.to_string());
                    }
                });
            });
        }

        view
    }

    pub fn on_binary_progress(&self, ev: &BinaryDownloadProgress) {
        if !self.running.get() {
            return;
        }
        if ev.id == "whisper" || ev.id.starts_with("model-") {
            self.progress_card.set_visible(true);
            self.stage_lbl.set_text(&ev.status);
            self.progress_bar
                .set_fraction((ev.percent / 100.0).clamp(0.0, 1.0));
            self.percent_lbl.set_text(&format!("{:.0}%", ev.percent));
        }
    }

    pub fn on_progress(&self, ev: &SubtitleProgressEvent) {
        self.progress_card.set_visible(true);
        self.stage_lbl.set_text(&ev.stage);
        if let Some(pct) = ev.percent {
            self.progress_bar.set_fraction((pct / 100.0).clamp(0.0, 1.0));
            self.percent_lbl.set_text(&format!("{:.0}%", pct));
        } else {
            self.progress_bar.pulse();
            self.percent_lbl.set_text("...");
        }
    }

    pub fn on_complete(&self, ev: &SubtitleCompleteEvent) {
        self.running.set(false);
        self.generate_btn
            .set_sensitive(self.selected_path.borrow().is_some());
        self.progress_card.set_visible(false);
        self.error_card.set_visible(false);
        self.result_path_lbl.set_text(&ev.srt_path);
        *self.result_srt.borrow_mut() = Some(ev.srt_path.clone());
        self.result_card.set_visible(true);
    }

    pub fn on_error(&self, ev: &SubtitleErrorEvent) {
        self.running.set(false);
        self.generate_btn
            .set_sensitive(self.selected_path.borrow().is_some());
        self.progress_card.set_visible(false);
        self.result_card.set_visible(false);
        self.error_lbl.set_text(&ev.error);
        self.error_card.set_visible(true);
    }
}
