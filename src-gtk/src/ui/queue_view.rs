use crate::core::queue_manager::is_active;
use crate::core::types::{DownloadJob, DownloadProgressEvent, DownloadType, JobStatus};
use crate::core::{open_folder, AppCore};
use crate::i18n::I18n;
use crate::ui::{
    clear_box, make_icon_tile, make_page_header, make_remote_thumb_box, CategoryFilter,
    FilterSyncCb,
};
use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

struct JobRowWidgets {
    progress_bar: gtk4::ProgressBar,
    stats_label: gtk4::Label,
    speed_pill: gtk4::Label,
    status_badge: gtk4::Label,
}

struct FilterTabBtn {
    cat: CategoryFilter,
    btn: gtk4::Button,
    count_lbl: gtk4::Label,
}

#[derive(Clone)]
pub struct QueueView {
    pub root: gtk4::Box,
    core: Arc<AppCore>,
    i18n: Rc<RefCell<I18n>>,
    filter: Rc<RefCell<CategoryFilter>>,
    vertical_mode: Rc<Cell<bool>>,
    filter_row_wrap: gtk4::Box,
    filter_tabs: Rc<Vec<FilterTabBtn>>,
    count_subtitle: gtk4::Label,
    cat_badge: gtk4::Label,
    header_clear_btn: gtk4::Button,
    bar_clear_btn: gtk4::Button,
    list_box: gtk4::Box,
    scroll: gtk4::ScrolledWindow,
    empty_box: gtk4::Box,
    empty_title: gtk4::Label,
    empty_desc: gtk4::Label,
    empty_add_btn: gtk4::Button,
    empty_show_all_btn: gtk4::Button,
    row_widgets: Rc<RefCell<HashMap<String, JobRowWidgets>>>,
    on_filter_sync: Rc<RefCell<Option<FilterSyncCb>>>,
}

impl QueueView {
    pub fn new(
        core: Arc<AppCore>,
        i18n: Rc<RefCell<I18n>>,
        on_add_download: Rc<dyn Fn()>,
        on_toast: Rc<dyn Fn(String)>,
    ) -> Self {
        let t = |key: &str| i18n.borrow().t(key);
        let filter = Rc::new(RefCell::new(CategoryFilter::All));
        let vertical_mode = Rc::new(Cell::new(false));

        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);

        // Page Header: 32x32 accent icon + title + vertical category pill + count + Clear (vertical) + Add Download
        let (header, _title_lbl, count_subtitle, cat_badge) =
            make_page_header("alluvium-download-symbolic", &t("queue.title"));

        let header_clear_btn = make_clear_btn(&t("common.clear"));
        header_clear_btn.set_valign(gtk4::Align::Center);
        header_clear_btn.set_visible(false);
        header.append(&header_clear_btn);

        let add_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let add_icon = gtk4::Image::from_icon_name("alluvium-plus-symbolic");
        add_icon.set_pixel_size(14);
        let add_lbl = gtk4::Label::new(Some(&t("download.add")));
        add_content.append(&add_icon);
        add_content.append(&add_lbl);
        let add_btn = gtk4::Button::builder()
            .child(&add_content)
            .valign(gtk4::Align::Center)
            .build();
        add_btn.add_css_class("alluvium-primary-btn");
        header.append(&add_btn);
        root.append(&header);

        // Category Filter Bar + Clear Completed (Horizontal mode)
        let filter_row_wrap = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        filter_row_wrap.set_vexpand(false);
        filter_row_wrap.set_margin_start(20);
        filter_row_wrap.set_margin_end(20);
        filter_row_wrap.set_margin_bottom(6);

        let filter_tabs_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        let cats = [
            (CategoryFilter::All, t("categories.all")),
            (CategoryFilter::Video, t("categories.video")),
            (CategoryFilter::Audio, t("categories.audio")),
            (CategoryFilter::Torrent, t("categories.torrent")),
        ];
        let mut filter_tabs = Vec::with_capacity(4);
        for (cat, label) in cats {
            let tab_inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            let icon = gtk4::Image::from_icon_name(cat.icon_name());
            icon.set_pixel_size(13);
            let lbl = gtk4::Label::new(Some(&label));
            let cnt_lbl = gtk4::Label::new(None);
            cnt_lbl.add_css_class("tab-count-pill");
            cnt_lbl.set_visible(false);
            tab_inner.append(&icon);
            tab_inner.append(&lbl);
            tab_inner.append(&cnt_lbl);

            let btn = gtk4::Button::builder()
                .child(&tab_inner)
                .valign(gtk4::Align::Center)
                .build();
            btn.add_css_class("alluvium-filter-tab");
            if cat == CategoryFilter::All {
                btn.add_css_class("active-tab");
            }
            filter_tabs_box.append(&btn);
            filter_tabs.push(FilterTabBtn {
                cat,
                btn,
                count_lbl: cnt_lbl,
            });
        }
        let filter_tabs = Rc::new(filter_tabs);
        filter_row_wrap.append(&filter_tabs_box);

        let f_spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        f_spacer.set_hexpand(true);
        filter_row_wrap.append(&f_spacer);

        let bar_clear_btn = make_clear_btn(&t("common.clear"));
        bar_clear_btn.set_valign(gtk4::Align::Center);
        bar_clear_btn.set_visible(false);
        filter_row_wrap.append(&bar_clear_btn);
        root.append(&filter_row_wrap);

        // Scrollable job cards list
        let scroll = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vexpand(true)
            .build();
        let list_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        list_box.set_margin_top(4);
        list_box.set_margin_bottom(18);
        list_box.set_margin_start(20);
        list_box.set_margin_end(20);
        scroll.set_child(Some(&list_box));

        // Empty State (64x64 rounded-2xl accent icon tile)
        let empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        empty_box.set_halign(gtk4::Align::Center);
        empty_box.set_valign(gtk4::Align::Center);
        empty_box.set_vexpand(true);

        let empty_icon_wrap = make_icon_tile(
            "alluvium-download-symbolic",
            26,
            58,
            58,
            "alluvium-empty-icon",
        );
        empty_icon_wrap.set_margin_bottom(10);
        empty_box.append(&empty_icon_wrap);

        let empty_title = gtk4::Label::new(Some(&t("queue.empty")));
        empty_title.add_css_class("heading");
        empty_title.add_css_class("alluvium-muted");
        empty_box.append(&empty_title);

        let empty_desc = gtk4::Label::new(Some(&t("queue.empty_subtitle")));
        empty_desc.add_css_class("alluvium-muted");
        empty_desc.add_css_class("alluvium-xs");
        empty_box.append(&empty_desc);

        let empty_add_btn = gtk4::Button::with_label(&t("download.add"));
        empty_add_btn.add_css_class("alluvium-soft-btn");
        empty_add_btn.set_halign(gtk4::Align::Center);
        empty_add_btn.set_margin_top(14);
        empty_box.append(&empty_add_btn);

        let empty_show_all_btn = gtk4::Button::with_label(&t("categories.show_all"));
        empty_show_all_btn.add_css_class("alluvium-secondary-btn");
        empty_show_all_btn.set_halign(gtk4::Align::Center);
        empty_show_all_btn.set_margin_top(10);
        empty_show_all_btn.set_visible(false);
        empty_box.append(&empty_show_all_btn);

        root.append(&scroll);
        root.append(&empty_box);

        let view = Self {
            root,
            core,
            i18n,
            filter,
            vertical_mode,
            filter_row_wrap,
            filter_tabs,
            count_subtitle,
            cat_badge,
            header_clear_btn,
            bar_clear_btn,
            list_box,
            scroll,
            empty_box,
            empty_title,
            empty_desc,
            empty_add_btn,
            empty_show_all_btn,
            row_widgets: Rc::new(RefCell::new(HashMap::new())),
            on_filter_sync: Rc::new(RefCell::new(None)),
        };

        {
            let on_add = on_add_download.clone();
            add_btn.connect_clicked(move |_| on_add());
        }
        {
            let on_add = on_add_download.clone();
            view.empty_add_btn.connect_clicked(move |_| on_add());
        }
        {
            let core = view.core.clone();
            view.bar_clear_btn.connect_clicked(move |_| {
                core.queue.clear_completed(&core.events);
            });
        }
        {
            let core = view.core.clone();
            view.header_clear_btn.connect_clicked(move |_| {
                core.queue.clear_completed(&core.events);
            });
        }
        {
            let v = view.clone();
            view.empty_show_all_btn.connect_clicked(move |_| {
                v.set_filter(CategoryFilter::All);
            });
        }

        for tab in view.filter_tabs.iter() {
            let v = view.clone();
            let c = tab.cat;
            tab.btn.connect_clicked(move |_| {
                v.set_filter(c);
            });
        }

        let _ = on_toast;
        view.refresh();
        view
    }

    pub fn set_on_filter_sync(&self, cb: FilterSyncCb) {
        *self.on_filter_sync.borrow_mut() = Some(cb);
    }

    pub fn set_vertical_mode(&self, vertical: bool) {
        self.vertical_mode.set(vertical);
        self.filter_row_wrap.set_visible(!vertical);
        self.refresh();
    }

    pub fn set_filter(&self, cat: CategoryFilter) {
        *self.filter.borrow_mut() = cat;
        for tab in self.filter_tabs.iter() {
            if tab.cat == cat {
                tab.btn.add_css_class("active-tab");
            } else {
                tab.btn.remove_css_class("active-tab");
            }
        }
        if let Some(ref cb) = *self.on_filter_sync.borrow() {
            cb(cat);
        }
        self.refresh();
    }

    pub fn active_count(&self) -> usize {
        self.core
            .queue
            .get_all_jobs()
            .iter()
            .filter(|j| is_active(&j.status))
            .count()
    }

    pub fn update_progress(&self, ev: &DownloadProgressEvent) {
        let active = self
            .core
            .queue
            .get_job(&ev.id)
            .map(|j| is_active(&j.status))
            .unwrap_or(false);
        if !active {
            return;
        }
        let map = self.row_widgets.borrow();
        if let Some(w) = map.get(&ev.id) {
            let frac = (ev.percent / 100.0).clamp(0.0, 1.0);
            w.progress_bar.set_visible(true);
            w.progress_bar.set_fraction(frac);
            let mut left = format!("{:.1}%", ev.percent);
            if let Some(ref sz) = ev.file_size {
                left.push_str(&format!(" of {}", sz));
            }
            if let Some(ref eta) = ev.eta {
                left.push_str(&format!("  ·  ETA {}", eta));
            }
            w.stats_label.set_text(&left);
            w.stats_label.set_visible(true);

            if let Some(ref spd) = ev.speed {
                w.speed_pill.set_text(spd);
                w.speed_pill.set_visible(true);
            } else {
                w.speed_pill.set_visible(false);
            }
            w.status_badge.remove_css_class("status-queued");
            w.status_badge.remove_css_class("status-postprocessing");
            w.status_badge.add_css_class("status-downloading");
            w.status_badge
                .set_text(&self.i18n.borrow().t("queue.status.downloading"));
        }
    }

    pub fn update_stage(&self, id: &str, stage: &str) {
        let active = self
            .core
            .queue
            .get_job(id)
            .map(|j| is_active(&j.status))
            .unwrap_or(false);
        if !active {
            return;
        }
        let map = self.row_widgets.borrow();
        if let Some(w) = map.get(id) {
            w.progress_bar.set_visible(true);
            w.progress_bar.set_fraction(1.0);
            w.stats_label.set_text(stage);
            w.stats_label.set_visible(true);
            w.speed_pill.set_visible(false);
            w.status_badge.remove_css_class("status-queued");
            w.status_badge.remove_css_class("status-downloading");
            w.status_badge.add_css_class("status-postprocessing");
            w.status_badge
                .set_text(&self.i18n.borrow().t("queue.status.postprocessing"));
        }
    }

    pub fn refresh(&self) {
        let all_jobs = self.core.queue.get_all_jobs();
        let total = all_jobs.len();
        let finished_cnt = all_jobs
            .iter()
            .filter(|j| {
                matches!(
                    j.status,
                    JobStatus::Complete | JobStatus::Failed | JobStatus::Cancelled
                )
            })
            .count();

        if total > 0 {
            let word = if total == 1 { "download" } else { "downloads" };
            self.count_subtitle.set_text(&format!("{} {}", total, word));
            self.count_subtitle.set_visible(true);
        } else {
            self.count_subtitle.set_visible(false);
        }

        let is_vert = self.vertical_mode.get();
        self.bar_clear_btn.set_visible(!is_vert && finished_cnt > 0);
        self.header_clear_btn.set_visible(is_vert && finished_cnt > 0);

        let current_filter = *self.filter.borrow();
        let tr = self.i18n.borrow();
        if is_vert && current_filter != CategoryFilter::All {
            self.cat_badge
                .set_text(&tr.t(&format!("categories.{}", current_filter.key())));
            self.cat_badge.set_visible(true);
        } else {
            self.cat_badge.set_visible(false);
        }

        let video_cnt = all_jobs
            .iter()
            .filter(|j| CategoryFilter::Video.matches_download_type(&j.config.download_type))
            .count();
        let audio_cnt = all_jobs
            .iter()
            .filter(|j| CategoryFilter::Audio.matches_download_type(&j.config.download_type))
            .count();
        let torrent_cnt = all_jobs
            .iter()
            .filter(|j| CategoryFilter::Torrent.matches_download_type(&j.config.download_type))
            .count();

        for tab in self.filter_tabs.iter() {
            let cnt = match tab.cat {
                CategoryFilter::All => total,
                CategoryFilter::Video => video_cnt,
                CategoryFilter::Audio => audio_cnt,
                CategoryFilter::Torrent => torrent_cnt,
            };
            if cnt > 0 {
                tab.count_lbl.set_text(&cnt.to_string());
                tab.count_lbl.set_visible(true);
            } else {
                tab.count_lbl.set_visible(false);
            }
        }

        let filtered: Vec<DownloadJob> = all_jobs
            .into_iter()
            .filter(|j| current_filter.matches_download_type(&j.config.download_type))
            .collect();

        clear_box(&self.list_box);
        self.row_widgets.borrow_mut().clear();

        if filtered.is_empty() {
            self.scroll.set_visible(false);
            self.empty_box.set_visible(true);
            if current_filter == CategoryFilter::All {
                self.empty_title.set_text(&tr.t("queue.empty"));
                self.empty_desc.set_text(&tr.t("queue.empty_subtitle"));
                self.empty_desc.set_visible(true);
                self.empty_add_btn.set_visible(true);
                self.empty_show_all_btn.set_visible(false);
            } else {
                let cat_name = tr.t(&format!("categories.{}", current_filter.key()));
                self.empty_title.set_text(&tr.t_fmt(
                    "categories.empty_category",
                    &[("category", &cat_name)],
                ));
                self.empty_desc.set_visible(false);
                self.empty_add_btn.set_visible(false);
                self.empty_show_all_btn.set_visible(true);
            }
            return;
        }

        self.scroll.set_visible(true);
        self.empty_box.set_visible(false);
        drop(tr);

        for job in filtered {
            let active = is_active(&job.status);
            let (card, widgets) = self.build_job_card(&job);
            self.list_box.append(&card);
            if active {
                self.row_widgets.borrow_mut().insert(job.id.clone(), widgets);
            }
        }
    }

    fn build_job_card(&self, job: &DownloadJob) -> (gtk4::Box, JobRowWidgets) {
        let tr = self.i18n.borrow();

        let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        card.add_css_class("alluvium-card");
        if job.status == JobStatus::Complete {
            card.add_css_class("card-complete");
        } else if job.status == JobStatus::Failed {
            card.add_css_class("card-failed");
        }

        let icon_name = match job.config.download_type {
            DownloadType::Audio => "alluvium-music-symbolic",
            DownloadType::Torrent => "alluvium-magnet-symbolic",
            _ => "alluvium-film-symbolic",
        };
        let thumb_box = make_remote_thumb_box(
            job.thumbnail.as_deref(),
            icon_name,
            84,
            50,
            22,
            "alluvium-thumb-box",
            &self.core.rt,
        );
        thumb_box.set_valign(gtk4::Align::Start);
        card.append(&thumb_box);

        let center = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        center.set_hexpand(true);

        let top_line = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let title_lbl = gtk4::Label::new(Some(&job.title));
        title_lbl.set_halign(gtk4::Align::Start);
        title_lbl.set_hexpand(true);
        title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        title_lbl.add_css_class("heading");
        top_line.append(&title_lbl);

        let (status_text, status_class) = match job.status {
            JobStatus::Queued => (tr.t("queue.status.queued"), "status-queued"),
            JobStatus::FetchingInfo => (tr.t("queue.status.fetching"), "status-queued"),
            JobStatus::Downloading => (tr.t("queue.status.downloading"), "status-downloading"),
            JobStatus::PostProcessing => {
                (tr.t("queue.status.postprocessing"), "status-postprocessing")
            }
            JobStatus::Complete => (tr.t("queue.status.complete"), "status-complete"),
            JobStatus::Failed => (tr.t("queue.status.failed"), "status-failed"),
            JobStatus::Cancelled => (tr.t("queue.status.cancelled"), "status-cancelled"),
            JobStatus::Paused => (tr.t("queue.status.paused"), "status-postprocessing"),
        };
        let status_badge = gtk4::Label::new(Some(&status_text));
        status_badge.add_css_class("alluvium-badge");
        status_badge.add_css_class(status_class);
        status_badge.set_valign(gtk4::Align::Center);
        top_line.append(&status_badge);
        center.append(&top_line);

        let format_tag = if job.config.download_type == DownloadType::Torrent {
            "BitTorrent".to_string()
        } else {
            format!(
                "{} · {}",
                job.platform,
                format!("{:?}", job.config.container).to_uppercase()
            )
        };
        let meta_lbl = gtk4::Label::new(Some(&format_tag));
        meta_lbl.set_halign(gtk4::Align::Start);
        meta_lbl.add_css_class("alluvium-muted");
        meta_lbl.add_css_class("alluvium-xs");
        center.append(&meta_lbl);

        let progress_bar = gtk4::ProgressBar::new();
        progress_bar.add_css_class("alluvium-progress");
        progress_bar.set_margin_top(4);
        progress_bar.set_fraction((job.progress / 100.0).clamp(0.0, 1.0));
        progress_bar.set_visible(is_active(&job.status));
        center.append(&progress_bar);

        let stats_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        stats_row.set_margin_top(2);

        let stats_text = if job.status == JobStatus::Complete {
            job.output_path.clone().unwrap_or_default()
        } else if job.status == JobStatus::PostProcessing {
            format!("{}...", tr.t("queue.status.postprocessing"))
        } else if is_active(&job.status) {
            if job.progress > 0.0 {
                let mut s = format!("{:.1}%", job.progress);
                if let Some(ref sz) = job.file_size {
                    s.push_str(&format!(" of {}", sz));
                }
                if let Some(ref eta) = job.eta {
                    s.push_str(&format!("  ·  ETA {}", eta));
                }
                s
            } else {
                "Starting download...".to_string()
            }
        } else {
            String::new()
        };

        let stats_label = gtk4::Label::new(Some(&stats_text));
        stats_label.set_halign(gtk4::Align::Start);
        stats_label.set_hexpand(true);
        stats_label.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
        stats_label.add_css_class("alluvium-muted");
        stats_label.add_css_class("alluvium-xs");
        stats_label.set_visible(!stats_text.is_empty());
        stats_row.append(&stats_label);

        let speed_pill = gtk4::Label::new(job.speed.as_deref());
        speed_pill.add_css_class("alluvium-speed-pill");
        speed_pill.set_visible(is_active(&job.status) && job.speed.is_some());
        stats_row.append(&speed_pill);
        center.append(&stats_row);

        if let Some(ref err) = job.error {
            let err_lbl = gtk4::Label::new(Some(err));
            err_lbl.set_halign(gtk4::Align::Start);
            err_lbl.set_wrap(true);
            err_lbl.add_css_class("error");
            err_lbl.add_css_class("alluvium-xs");
            center.append(&err_lbl);
        }

        card.append(&center);

        let actions = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        actions.set_valign(gtk4::Align::Start);

        if is_active(&job.status) {
            let cancel_btn = gtk4::Button::builder()
                .icon_name("alluvium-x-symbolic")
                .tooltip_text(tr.t("queue.actions.cancel"))
                .build();
            cancel_btn.add_css_class("alluvium-ghost-btn");
            let core = self.core.clone();
            let id = job.id.clone();
            cancel_btn.connect_clicked(move |_| {
                let _ = core.queue.cancel_job(&id, &core.events);
            });
            actions.append(&cancel_btn);
        } else {
            let remove_btn = gtk4::Button::builder()
                .icon_name("alluvium-x-symbolic")
                .tooltip_text(tr.t("queue.actions.remove"))
                .build();
            remove_btn.add_css_class("alluvium-ghost-btn");
            let core = self.core.clone();
            let id = job.id.clone();
            remove_btn.connect_clicked(move |_| {
                core.queue.remove_job(&id, &core.events);
            });
            actions.append(&remove_btn);

            if matches!(job.status, JobStatus::Failed | JobStatus::Cancelled) {
                let retry_btn = gtk4::Button::builder()
                    .icon_name("alluvium-refresh-cw-symbolic")
                    .tooltip_text(tr.t("queue.actions.retry"))
                    .build();
                retry_btn.add_css_class("alluvium-ghost-btn");
                let core = self.core.clone();
                let j_url = job.url.clone();
                let j_cfg = job.config.clone();
                let j_title = job.title.clone();
                let j_thumb = job.thumbnail.clone();
                let j_plat = job.platform.clone();
                let j_id = job.id.clone();
                retry_btn.connect_clicked(move |_| {
                    core.queue.remove_job(&j_id, &core.events);
                    core.queue.enqueue(
                        &core.rt,
                        j_url.clone(),
                        j_cfg.clone(),
                        j_title.clone(),
                        j_thumb.clone(),
                        j_plat.clone(),
                        core.settings.clone(),
                        core.db.clone(),
                        core.events.clone(),
                    );
                });
                actions.append(&retry_btn);
            }

            if job.status == JobStatus::Complete {
                let open_btn = gtk4::Button::builder()
                    .icon_name("alluvium-folder-open-symbolic")
                    .tooltip_text(tr.t("queue.actions.open_folder"))
                    .build();
                open_btn.add_css_class("alluvium-ghost-btn");
                let path = job
                    .output_path
                    .clone()
                    .unwrap_or_else(|| job.config.output_dir.clone());
                open_btn.connect_clicked(move |_| {
                    let _ = open_folder(&path);
                });
                actions.append(&open_btn);
            }
        }
        card.append(&actions);

        (
            card,
            JobRowWidgets {
                progress_bar,
                stats_label,
                speed_pill,
                status_badge,
            },
        )
    }
}

fn make_clear_btn(label: &str) -> gtk4::Button {
    let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
    let icon = gtk4::Image::from_icon_name("alluvium-trash-2-symbolic");
    icon.set_pixel_size(13);
    content.append(&icon);
    content.append(&gtk4::Label::new(Some(label)));
    let btn = gtk4::Button::builder().child(&content).build();
    btn.add_css_class("alluvium-ghost-btn");
    btn
}
