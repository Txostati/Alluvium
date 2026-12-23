use crate::core::types::{DownloadType, HistoryItem};
use crate::core::{history_manager, open_folder, AppCore};
use crate::i18n::I18n;
use crate::ui::{
    clear_box, format_bytes, format_relative_time, history_download_type, make_icon_tile,
    make_page_header, make_remote_thumb_box, CategoryFilter, FilterSyncCb,
};
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

struct FilterTabBtn {
    cat: CategoryFilter,
    btn: gtk4::Button,
    count_lbl: gtk4::Label,
}

#[derive(Clone)]
pub struct HistoryView {
    pub root: gtk4::Box,
    core: Arc<AppCore>,
    i18n: Rc<RefCell<I18n>>,
    window: adw::ApplicationWindow,
    filter: Rc<RefCell<CategoryFilter>>,
    vertical_mode: Rc<Cell<bool>>,
    filter_bar: gtk4::Box,
    filter_tabs: Rc<Vec<FilterTabBtn>>,
    search_entry: gtk4::SearchEntry,
    count_subtitle: gtk4::Label,
    cat_badge: gtk4::Label,
    clear_btn: gtk4::Button,
    list_box: gtk4::Box,
    scroll: gtk4::ScrolledWindow,
    empty_box: gtk4::Box,
    empty_title: gtk4::Label,
    empty_desc: gtk4::Label,
    empty_show_all_btn: gtk4::Button,
    on_redownload: Rc<dyn Fn(String)>,
    on_toast: Rc<dyn Fn(String)>,
    on_filter_sync: Rc<RefCell<Option<FilterSyncCb>>>,
}

impl HistoryView {
    pub fn new(
        window: adw::ApplicationWindow,
        core: Arc<AppCore>,
        i18n: Rc<RefCell<I18n>>,
        on_redownload: Rc<dyn Fn(String)>,
        on_toast: Rc<dyn Fn(String)>,
    ) -> Self {
        let t = |key: &str| i18n.borrow().t(key);
        let filter = Rc::new(RefCell::new(CategoryFilter::All));
        let vertical_mode = Rc::new(Cell::new(false));

        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);

        let (header, _title_lbl, count_subtitle, cat_badge) =
            make_page_header("alluvium-history-symbolic", &t("history.title"));

        let clear_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        let clear_icon = gtk4::Image::from_icon_name("alluvium-trash-2-symbolic");
        clear_icon.set_pixel_size(13);
        clear_content.append(&clear_icon);
        clear_content.append(&gtk4::Label::new(Some(&t("history.clear_all"))));
        let clear_btn = gtk4::Button::builder()
            .child(&clear_content)
            .valign(gtk4::Align::Center)
            .build();
        clear_btn.add_css_class("alluvium-ghost-btn");
        clear_btn.add_css_class("destructive-action");
        clear_btn.set_visible(false);
        header.append(&clear_btn);
        root.append(&header);

        // Category Filter Bar ABOVE Search input (matching HistoryPage.tsx)
        let controls = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        controls.set_vexpand(false);
        controls.set_margin_start(20);
        controls.set_margin_end(20);
        controls.set_margin_bottom(6);

        let filter_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        let cats = [
            (CategoryFilter::All, t("categories.all")),
            (CategoryFilter::Video, t("categories.video")),
            (CategoryFilter::Audio, t("categories.audio")),
            (CategoryFilter::Torrent, t("categories.torrent")),
        ];
        let mut filter_tabs = Vec::with_capacity(4);
        for (cat, label) in cats {
            let tab_inner = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
            let icon = gtk4::Image::from_icon_name(cat.icon_name());
            icon.set_pixel_size(12);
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
            filter_bar.append(&btn);
            filter_tabs.push(FilterTabBtn {
                cat,
                btn,
                count_lbl: cnt_lbl,
            });
        }
        let filter_tabs = Rc::new(filter_tabs);
        controls.append(&filter_bar);

        let search_entry = gtk4::SearchEntry::builder()
            .placeholder_text(t("history.search_placeholder"))
            .hexpand(true)
            .build();
        search_entry.add_css_class("alluvium-search");
        controls.append(&search_entry);
        root.append(&controls);

        // Scrollable list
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

        // Empty State
        let empty_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        empty_box.set_halign(gtk4::Align::Center);
        empty_box.set_valign(gtk4::Align::Center);
        empty_box.set_vexpand(true);

        let empty_icon_wrap = make_icon_tile(
            "alluvium-history-symbolic",
            26,
            58,
            58,
            "alluvium-empty-icon",
        );
        empty_icon_wrap.set_margin_bottom(10);
        empty_box.append(&empty_icon_wrap);

        let empty_title = gtk4::Label::new(Some(&t("history.empty")));
        empty_title.add_css_class("heading");
        empty_title.add_css_class("alluvium-muted");
        empty_box.append(&empty_title);

        let empty_desc = gtk4::Label::new(Some(&t("history.empty_subtitle")));
        empty_desc.add_css_class("alluvium-muted");
        empty_desc.add_css_class("alluvium-xs");
        empty_box.append(&empty_desc);

        let empty_show_all_btn = gtk4::Button::with_label(&t("categories.show_all"));
        empty_show_all_btn.add_css_class("alluvium-secondary-btn");
        empty_show_all_btn.set_halign(gtk4::Align::Center);
        empty_show_all_btn.set_margin_top(12);
        empty_show_all_btn.set_visible(false);
        empty_box.append(&empty_show_all_btn);

        root.append(&scroll);
        root.append(&empty_box);

        let view = Self {
            root,
            core,
            i18n,
            window,
            filter,
            vertical_mode,
            filter_bar,
            filter_tabs,
            search_entry,
            count_subtitle,
            cat_badge,
            clear_btn,
            list_box,
            scroll,
            empty_box,
            empty_title,
            empty_desc,
            empty_show_all_btn,
            on_redownload,
            on_toast,
            on_filter_sync: Rc::new(RefCell::new(None)),
        };

        {
            let v = view.clone();
            view.search_entry.connect_search_changed(move |_| {
                v.refresh();
            });
        }

        for tab in view.filter_tabs.iter() {
            let v = view.clone();
            let c = tab.cat;
            tab.btn.connect_clicked(move |_| {
                v.set_filter(c);
            });
        }

        {
            let v = view.clone();
            view.empty_show_all_btn.connect_clicked(move |_| {
                v.set_filter(CategoryFilter::All);
            });
        }

        {
            let v = view.clone();
            view.clear_btn.connect_clicked(move |_| {
                let tr = v.i18n.borrow();
                let dlg = adw::AlertDialog::new(
                    Some(&tr.t("history.clear_all")),
                    Some(&tr.t("history.clear_confirm")),
                );
                dlg.add_response("cancel", &tr.t("common.cancel"));
                dlg.add_response("clear", &tr.t("common.clear"));
                dlg.set_response_appearance("clear", adw::ResponseAppearance::Destructive);
                dlg.set_default_response(Some("cancel"));
                dlg.set_close_response("cancel");
                drop(tr);

                let v_inner = v.clone();
                dlg.choose(Some(&v.window), gio::Cancellable::NONE, move |resp| {
                    if resp == "clear" {
                        if let Ok(ref conn) = v_inner.core.db.lock() {
                            let _ = history_manager::clear_history(conn);
                        }
                        v_inner.refresh();
                        (v_inner.on_toast)("History cleared".to_string());
                    }
                });
            });
        }

        view.refresh();
        view
    }

    pub fn set_on_filter_sync(&self, cb: FilterSyncCb) {
        *self.on_filter_sync.borrow_mut() = Some(cb);
    }

    pub fn set_vertical_mode(&self, vertical: bool) {
        self.vertical_mode.set(vertical);
        self.filter_bar.set_visible(!vertical);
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

    pub fn refresh(&self) {
        let query = self.search_entry.text().trim().to_string();
        let items: Vec<HistoryItem> = {
            if let Ok(ref conn) = self.core.db.lock() {
                if query.is_empty() {
                    history_manager::get_history(conn, 0, 80).unwrap_or_default()
                } else {
                    history_manager::search_history(conn, &query).unwrap_or_default()
                }
            } else {
                Vec::new()
            }
        };

        let total = items.len();
        if total > 0 {
            let word = if total == 1 { "item" } else { "items" };
            self.count_subtitle.set_text(&format!("{} {}", total, word));
            self.count_subtitle.set_visible(true);
            self.clear_btn.set_visible(true);
        } else {
            self.count_subtitle.set_visible(false);
            self.clear_btn.set_visible(false);
        }

        let cur_filter = *self.filter.borrow();
        let tr = self.i18n.borrow();
        if self.vertical_mode.get() && cur_filter != CategoryFilter::All {
            self.cat_badge
                .set_text(&tr.t(&format!("categories.{}", cur_filter.key())));
            self.cat_badge.set_visible(true);
        } else {
            self.cat_badge.set_visible(false);
        }

        let video_cnt = items
            .iter()
            .filter(|i| CategoryFilter::Video.matches_history_item(i))
            .count();
        let audio_cnt = items
            .iter()
            .filter(|i| CategoryFilter::Audio.matches_history_item(i))
            .count();
        let torrent_cnt = items
            .iter()
            .filter(|i| CategoryFilter::Torrent.matches_history_item(i))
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

        let filtered: Vec<HistoryItem> = items
            .into_iter()
            .filter(|i| cur_filter.matches_history_item(i))
            .collect();

        clear_box(&self.list_box);

        if filtered.is_empty() {
            self.scroll.set_visible(false);
            self.empty_box.set_visible(true);
            if !query.is_empty() {
                self.empty_title.set_text(&tr.t("ai_discovery.no_results"));
                self.empty_desc.set_visible(false);
                self.empty_show_all_btn.set_visible(false);
            } else if cur_filter == CategoryFilter::All {
                self.empty_title.set_text(&tr.t("history.empty"));
                self.empty_desc.set_text(&tr.t("history.empty_subtitle"));
                self.empty_desc.set_visible(true);
                self.empty_show_all_btn.set_visible(false);
            } else {
                let cat_name = tr.t(&format!("categories.{}", cur_filter.key()));
                self.empty_title.set_text(&tr.t_fmt(
                    "categories.empty_history",
                    &[("category", &cat_name)],
                ));
                self.empty_desc.set_visible(false);
                self.empty_show_all_btn.set_visible(true);
            }
            return;
        }

        self.scroll.set_visible(true);
        self.empty_box.set_visible(false);
        drop(tr);

        for item in filtered {
            self.list_box.append(&self.build_history_card(&item));
        }
    }

    fn build_history_card(&self, item: &HistoryItem) -> gtk4::Box {
        let tr = self.i18n.borrow();

        let card = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
        card.add_css_class("alluvium-card");

        let icon_name = match history_download_type(item) {
            DownloadType::Audio => "alluvium-music-symbolic",
            DownloadType::Torrent => "alluvium-magnet-symbolic",
            _ => "alluvium-film-symbolic",
        };
        let thumb_box = make_remote_thumb_box(
            item.thumbnail.as_deref(),
            icon_name,
            84,
            50,
            20,
            "alluvium-thumb-box",
            &self.core.rt,
        );
        card.append(&thumb_box);

        let info_col = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
        info_col.set_hexpand(true);
        info_col.set_valign(gtk4::Align::Center);

        let title_lbl = gtk4::Label::new(Some(&item.title));
        title_lbl.set_halign(gtk4::Align::Start);
        title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        title_lbl.add_css_class("heading");
        info_col.append(&title_lbl);

        let mut meta = vec![item.platform.clone(), format_relative_time(item.completed_at)];
        if let Some(sz) = item.file_size {
            if sz > 0 {
                meta.push(format_bytes(sz));
            }
        }
        let meta_lbl = gtk4::Label::new(Some(&meta.join("  ·  ")));
        meta_lbl.set_halign(gtk4::Align::Start);
        meta_lbl.add_css_class("alluvium-muted");
        meta_lbl.add_css_class("alluvium-xs");
        info_col.append(&meta_lbl);

        card.append(&info_col);

        let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
        actions.set_valign(gtk4::Align::Center);

        let redl_btn = gtk4::Button::builder()
            .icon_name("alluvium-refresh-cw-symbolic")
            .tooltip_text(tr.t("history.redownload"))
            .build();
        redl_btn.add_css_class("alluvium-ghost-btn");
        {
            let cb = self.on_redownload.clone();
            let url = item.url.clone();
            redl_btn.connect_clicked(move |_| cb(url.clone()));
        }
        actions.append(&redl_btn);

        let open_btn = gtk4::Button::builder()
            .icon_name("alluvium-folder-open-symbolic")
            .tooltip_text(tr.t("queue.actions.open_folder"))
            .build();
        open_btn.add_css_class("alluvium-ghost-btn");
        {
            let path = item.output_path.clone();
            open_btn.connect_clicked(move |_| {
                let _ = open_folder(&path);
            });
        }
        actions.append(&open_btn);

        let del_btn = gtk4::Button::builder()
            .icon_name("alluvium-trash-2-symbolic")
            .tooltip_text(tr.t("common.delete"))
            .build();
        del_btn.add_css_class("alluvium-ghost-btn");
        {
            let v = self.clone();
            let id = item.id.clone();
            del_btn.connect_clicked(move |_| {
                if let Ok(ref conn) = v.core.db.lock() {
                    let _ = history_manager::delete_history_item(conn, &id);
                }
                v.refresh();
            });
        }
        actions.append(&del_btn);

        card.append(&actions);
        card
    }
}
