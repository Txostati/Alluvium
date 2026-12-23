pub mod add_dialog;
pub mod history_view;
pub mod queue_view;
pub mod settings_view;
pub mod subtitle_view;
pub mod window;

use crate::core::types::{AppSettings, DownloadType, HistoryItem, Theme};
use chrono::Utc;
use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Once;

// 1x (108x24) wordmark textures keep GTK4 Picture natural height at 24px inside the thin titlebar
const WORDMARK_DARK_PNG: &[u8] = include_bytes!("../../../public/wordmark-dark-24.png");
const WORDMARK_LIGHT_PNG: &[u8] = include_bytes!("../../../public/wordmark-light-24.png");
const ICONS_GRESOURCE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icons.gresource"));

static ICONS_REGISTERED: Once = Once::new();

pub fn register_icons() {
    ICONS_REGISTERED.call_once(|| {
        let bytes = glib::Bytes::from_static(ICONS_GRESOURCE);
        if let Ok(resource) = gio::Resource::from_data(&bytes) {
            gio::resources_register(&resource);
            if let Some(display) = gdk::Display::default() {
                gtk4::IconTheme::for_display(&display)
                    .add_resource_path("/com/alluvium/desktop/icons");
            }
        }
    });
}

pub type FilterSyncCb = std::rc::Rc<dyn Fn(CategoryFilter)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryFilter {
    All,
    Video,
    Audio,
    Torrent,
}

impl CategoryFilter {
    pub fn matches_download_type(&self, dt: &DownloadType) -> bool {
        match self {
            Self::All => true,
            Self::Video => matches!(dt, DownloadType::Video | DownloadType::Playlist),
            Self::Audio => matches!(dt, DownloadType::Audio),
            Self::Torrent => matches!(dt, DownloadType::Torrent),
        }
    }

    pub fn matches_history_item(&self, item: &HistoryItem) -> bool {
        if *self == Self::All {
            return true;
        }
        let dt = history_download_type(item);
        self.matches_download_type(&dt)
    }

    pub fn key(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Torrent => "torrent",
        }
    }

    pub fn icon_name(&self) -> &'static str {
        match self {
            Self::All => "alluvium-layers-symbolic",
            Self::Video => "alluvium-film-symbolic",
            Self::Audio => "alluvium-music-symbolic",
            Self::Torrent => "alluvium-magnet-symbolic",
        }
    }
}

pub fn history_download_type(item: &HistoryItem) -> DownloadType {
    if item.platform.eq_ignore_ascii_case("BitTorrent")
        || item.url.starts_with("magnet:")
        || item.url.to_ascii_lowercase().ends_with(".torrent")
    {
        return DownloadType::Torrent;
    }
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&item.config_json) {
        if let Some(dt) = val.get("downloadType").and_then(|v| v.as_str()) {
            return match dt {
                "audio" => DownloadType::Audio,
                "torrent" => DownloadType::Torrent,
                "playlist" => DownloadType::Playlist,
                _ => DownloadType::Video,
            };
        }
    }
    DownloadType::Video
}

pub fn wordmark_texture(is_dark: bool) -> Option<gdk::Texture> {
    let bytes = if is_dark {
        WORDMARK_DARK_PNG
    } else {
        WORDMARK_LIGHT_PNG
    };
    gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)).ok()
}

pub fn make_icon_tile(icon_name: &str, pixel_size: i32, width: i32, height: i32, css_class: &str) -> gtk4::CenterBox {
    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(pixel_size);
    icon.set_halign(gtk4::Align::Center);
    icon.set_valign(gtk4::Align::Center);

    let tile = gtk4::CenterBox::new();
    tile.add_css_class(css_class);
    tile.set_size_request(width, height);
    tile.set_hexpand(false);
    tile.set_vexpand(false);
    tile.set_halign(gtk4::Align::Center);
    tile.set_valign(gtk4::Align::Center);
    tile.set_center_widget(Some(&icon));
    tile
}

struct PendingThumbTarget {
    holder: glib::WeakRef<gtk4::Box>,
    width: i32,
    height: i32,
}

thread_local! {
    static THUMB_CACHE: RefCell<HashMap<String, gdk::Texture>> = RefCell::new(HashMap::new());
    static THUMB_PENDING: RefCell<HashMap<String, Vec<PendingThumbTarget>>> = RefCell::new(HashMap::new());
}

pub fn cache_thumbnail(url: &str, texture: gdk::Texture) {
    if url.is_empty() {
        return;
    }
    THUMB_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        if map.len() >= 80 && !map.contains_key(url) {
            if let Some(first_key) = map.keys().next().cloned() {
                map.remove(&first_key);
            }
        }
        map.insert(url.to_string(), texture);
    });
}

pub fn apply_thumb_texture(holder: &gtk4::Box, texture: &gdk::Texture, width: i32, height: i32) {
    clear_box(holder);
    let overlay = gtk4::Overlay::new();
    overlay.set_overflow(gtk4::Overflow::Hidden);
    overlay.set_hexpand(false);
    overlay.set_vexpand(false);
    overlay.set_halign(gtk4::Align::Center);
    overlay.set_valign(gtk4::Align::Center);

    let sizer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    sizer.set_size_request(width, height);
    sizer.set_hexpand(false);
    sizer.set_vexpand(false);
    overlay.set_child(Some(&sizer));

    let pic = gtk4::Picture::for_paintable(texture);
    pic.set_content_fit(gtk4::ContentFit::Cover);
    pic.set_can_shrink(true);
    pic.set_hexpand(true);
    pic.set_vexpand(true);
    overlay.add_overlay(&pic);
    overlay.set_measure_overlay(&pic, false);
    overlay.set_clip_overlay(&pic, true);

    holder.append(&overlay);
}

pub fn make_remote_thumb_box(
    url: Option<&str>,
    fallback_icon: &str,
    width: i32,
    height: i32,
    icon_size: i32,
    css_class: &str,
    rt: &tokio::runtime::Handle,
) -> gtk4::Box {
    let holder = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    holder.add_css_class(css_class);
    holder.set_size_request(width, height);
    holder.set_hexpand(false);
    holder.set_vexpand(false);
    holder.set_halign(gtk4::Align::Center);
    holder.set_valign(gtk4::Align::Center);
    holder.set_overflow(gtk4::Overflow::Hidden);

    let clean_url = url.map(str::trim).filter(|u| !u.is_empty());
    if let Some(u) = clean_url {
        let cached = THUMB_CACHE.with(|c| c.borrow().get(u).cloned());
        if let Some(tex) = cached {
            apply_thumb_texture(&holder, &tex, width, height);
            return holder;
        }
    }

    holder.append(&make_icon_tile(
        fallback_icon,
        icon_size,
        width,
        height,
        css_class,
    ));

    if let Some(u) = clean_url {
        let url_owned = u.to_string();
        let target = PendingThumbTarget {
            holder: holder.downgrade(),
            width,
            height,
        };

        let should_fetch = THUMB_PENDING.with(|p| {
            let mut map = p.borrow_mut();
            if let Some(waiters) = map.get_mut(&url_owned) {
                waiters.push(target);
                false
            } else {
                map.insert(url_owned.clone(), vec![target]);
                true
            }
        });

        if should_fetch {
            let (tx, rx) = async_channel::bounded::<Option<Vec<u8>>>(1);
            let fetch_url = url_owned.clone();
            rt.spawn(async move {
                let client = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(10))
                    .build()
                    .ok();
                let bytes = match client {
                    Some(c) => match c.get(&fetch_url).send().await {
                        Ok(resp) if resp.status().is_success() => {
                            resp.bytes().await.ok().map(|b| b.to_vec())
                        }
                        _ => None,
                    },
                    None => None,
                };
                let _ = tx.send(bytes).await;
            });

            let key = url_owned;
            glib::spawn_future_local(async move {
                let maybe_bytes = rx.recv().await.ok().flatten();
                let waiters = THUMB_PENDING
                    .with(|p| p.borrow_mut().remove(&key))
                    .unwrap_or_default();
                if let Some(data) = maybe_bytes {
                    if let Ok(tex) = gdk::Texture::from_bytes(&glib::Bytes::from_owned(data)) {
                        cache_thumbnail(&key, tex.clone());
                        for w in waiters {
                            if let Some(box_widget) = w.holder.upgrade() {
                                apply_thumb_texture(&box_widget, &tex, w.width, w.height);
                            }
                        }
                    }
                }
            });
        }
    }

    holder
}

pub fn make_page_header(
    icon_name: &str,
    title: &str,
) -> (gtk4::Box, gtk4::Label, gtk4::Label, gtk4::Label) {
    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    header.add_css_class("alluvium-page-header");
    header.set_vexpand(false);
    header.set_hexpand(true);
    header.set_valign(gtk4::Align::Start);

    let icon_wrap = make_icon_tile(icon_name, 14, 30, 30, "alluvium-page-icon");
    header.append(&icon_wrap);

    let text_col = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    text_col.set_valign(gtk4::Align::Center);
    text_col.set_vexpand(false);
    text_col.set_hexpand(false);

    let title_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let title_lbl = gtk4::Label::new(Some(title));
    title_lbl.set_halign(gtk4::Align::Start);
    title_lbl.add_css_class("alluvium-page-title");
    title_row.append(&title_lbl);

    let cat_badge = gtk4::Label::new(None);
    cat_badge.add_css_class("alluvium-cat-badge");
    cat_badge.set_valign(gtk4::Align::Center);
    cat_badge.set_visible(false);
    title_row.append(&cat_badge);
    text_col.append(&title_row);

    let sub_lbl = gtk4::Label::new(None);
    sub_lbl.set_halign(gtk4::Align::Start);
    sub_lbl.add_css_class("alluvium-muted");
    sub_lbl.add_css_class("alluvium-xs");
    sub_lbl.set_visible(false);
    text_col.append(&sub_lbl);

    header.append(&text_col);

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    spacer.set_vexpand(false);
    header.append(&spacer);

    (header, title_lbl, sub_lbl, cat_badge)
}

pub struct ThemeController {
    provider: gtk4::CssProvider,
}

impl ThemeController {
    pub fn new() -> Self {
        let provider = gtk4::CssProvider::new();
        provider.connect_parsing_error(|_, section, err| {
            eprintln!(
                "[CSS warning] line {}: {}",
                section.start_location().lines() + 1,
                err
            );
        });
        if let Some(display) = gdk::Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk4::STYLE_PROVIDER_PRIORITY_USER,
            );
        }
        Self { provider }
    }

    pub fn apply(&self, settings: &AppSettings) {
        let style_manager = adw::StyleManager::default();
        let scheme = match settings.theme {
            Theme::Dark => adw::ColorScheme::ForceDark,
            Theme::Light => adw::ColorScheme::ForceLight,
            Theme::System => adw::ColorScheme::Default,
        };
        style_manager.set_color_scheme(scheme);

        let is_dark = style_manager.is_dark();
        self.load_accent_css(&settings.accent_color, is_dark);
    }

    pub fn load_accent_css(&self, accent: &str, is_dark: bool) {
        let (bg, fg_dark, fg_light) = match accent {
            "turquoise" => ("#14d4bf", "#5eead4", "#0d9488"),
            "violet" => ("#9b6dff", "#c4b5fd", "#7c3aed"),
            "emerald" => ("#22d366", "#4ade80", "#16a34a"),
            "rose" => ("#ff4d6d", "#fda4af", "#e11d48"),
            "amber" => ("#fbbf24", "#fcd34d", "#d97706"),
            _ => ("#468cff", "#7ab3ff", "#2563eb"),
        };
        let accent_text = if is_dark { fg_dark } else { fg_light };

        let (
            win_bg,
            card_bg,
            popover_bg,
            secondary_bg,
            hover_bg,
            border_col,
            fg_col,
            muted_col,
            trough_bg,
        ) = if is_dark {
            (
                "#0c0c10",
                "#14141b",
                "#1a1a23",
                "#23232e",
                "#2e2e3b",
                "#343442",
                "#ffffff",
                "#b8b8c6",
                "#1d1d26",
            )
        } else {
            (
                "#ffffff",
                "#ffffff",
                "#ffffff",
                "#f3f4f7",
                "#e4e6ec",
                "#dfe2ea",
                "#09090b",
                "#52525b",
                "#e4e6ec",
            )
        };

        let (amber_text, green_text) = if is_dark {
            ("#fcd34d", "#4ade80")
        } else {
            ("#b45309", "#15803d")
        };

        let window_controls_css = build_window_controls_css(win_bg, fg_col, hover_bg);

        let css = format!(
            r#"
@define-color accent_bg_color {bg};
@define-color accent_fg_color #ffffff;
@define-color accent_color {accent_text};

@define-color window_bg_color {win_bg};
@define-color window_fg_color {fg_col};
@define-color view_bg_color {win_bg};
@define-color view_fg_color {fg_col};
@define-color headerbar_bg_color {win_bg};
@define-color headerbar_fg_color {fg_col};
@define-color headerbar_border_color transparent;
@define-color headerbar_backdrop_color {win_bg};
@define-color headerbar_shade_color transparent;
@define-color card_bg_color {card_bg};
@define-color card_fg_color {fg_col};
@define-color card_shade_color transparent;
@define-color dialog_bg_color {win_bg};
@define-color dialog_fg_color {fg_col};
@define-color popover_bg_color {popover_bg};
@define-color popover_fg_color {fg_col};

window.background {{
    background-color: {win_bg};
    color: {fg_col};
}}

/* Compact seamless Alluvium TitleBar (~38px, matching original h-10) */
headerbar.alluvium-headerbar {{
    background-color: {win_bg};
    background-image: none;
    box-shadow: none;
    border: none;
    min-height: 36px;
    padding: 0px 8px;
}}
headerbar.alluvium-headerbar > windowhandle > box {{
    min-height: 36px;
    padding: 0px 4px;
}}
{window_controls_css}

/* Sleek compact Popovers & Dropdown Menus (matching Select.tsx) */
popover.background {{
    background-color: transparent;
}}
popover > contents {{
    background-color: {popover_bg};
    color: {fg_col};
    border: 1px solid {border_col};
    border-radius: 12px;
    padding: 4px;
}}
popover > arrow {{
    background-color: {popover_bg};
    border: 1px solid {border_col};
}}
popover listview > row,
popover list > row,
popover modelbutton {{
    min-height: 34px;
    padding: 5px 12px;
    border-radius: 8px;
    font-size: 14px;
}}
popover listview > row:selected,
popover list > row:selected {{
    background-color: alpha(@accent_bg_color, 0.22);
    color: @accent_color;
}}

scrollbar slider {{
    background-color: alpha(@accent_bg_color, 0.80);
    min-width: 6px;
    min-height: 6px;
    border-radius: 999px;
}}
scrollbar slider:hover {{
    background-color: @accent_bg_color;
}}

/* Compact Alluvium Toggle Switch (matching Toggle.tsx 36x20px) */
switch {{
    min-width: 36px;
    min-height: 20px;
    border-radius: 999px;
    background-color: {secondary_bg};
    border: 1px solid {border_col};
    padding: 0px;
}}
switch:checked {{
    background-color: @accent_bg_color;
    border-color: @accent_bg_color;
}}
switch > slider {{
    min-width: 14px;
    min-height: 14px;
    margin: 2px;
    border-radius: 999px;
    background-color: #ffffff;
    box-shadow: none;
}}

/* Crisp Alluvium bordered preference sections (matching SettingsPage Section & SettingRow) */
list.boxed-list {{
    background-color: {card_bg};
    border: 1px solid {border_col};
    border-radius: 12px;
    box-shadow: none;
}}
list.boxed-list > row {{
    min-height: 48px;
    padding: 4px 6px;
    background-color: transparent;
    border-bottom: 1px solid alpha({border_col}, 0.65);
}}
list.boxed-list > row:last-child {{
    border-bottom: none;
}}
list.boxed-list > row .title {{
    font-size: 14.5px;
    font-weight: 500;
}}
list.boxed-list > row .subtitle {{
    font-size: 12.5px;
    color: {muted_col};
}}
list.boxed-list > row spinbutton {{
    min-height: 32px;
    font-size: 14px;
}}
list.boxed-list > row spinbutton > button {{
    min-width: 28px;
    min-height: 28px;
    padding: 0px;
    border-radius: 8px;
}}
preferencesgroup > box > box > label.heading {{
    font-size: 12.5px;
    font-weight: 700;
    color: @accent_color;
    letter-spacing: 0.5px;
    text-transform: uppercase;
}}
preferencesgroup > box > box > label.description {{
    font-size: 12.5px;
    color: {muted_col};
}}

/* Top horizontal navigation bar (seamless, matching Sidebar.tsx) */
.alluvium-topbar-nav {{
    background-color: {win_bg};
    padding: 2px 16px 6px 16px;
}}

/* Vertical left sidebar */
.alluvium-sidebar {{
    background-color: {win_bg};
    border-right: 1px solid {border_col};
    padding: 8px 8px 10px 8px;
}}

button.alluvium-nav-btn {{
    min-height: 0px;
    min-width: 0px;
    padding: 7px 12px;
    border-radius: 11px;
    font-size: 14px;
    font-weight: 500;
    color: {muted_col};
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease, border-color 140ms ease;
}}
button.alluvium-nav-btn:hover {{
    color: {fg_col};
    background-color: alpha({secondary_bg}, 0.90);
}}
button.alluvium-nav-btn.active-nav {{
    color: @accent_color;
    background-color: alpha(@accent_bg_color, 0.22);
    border: 1px solid alpha(@accent_bg_color, 0.52);
}}

/* Unified vertical nav item with expand chevron inside the same rounded button frame */
.alluvium-nav-group {{
    border-radius: 11px;
    border: 1px solid transparent;
    background-color: transparent;
    color: {muted_col};
    transition: background-color 140ms ease, color 140ms ease, border-color 140ms ease;
}}
.alluvium-nav-group:hover {{
    color: {fg_col};
    background-color: alpha({secondary_bg}, 0.90);
}}
.alluvium-nav-group.active-nav {{
    color: @accent_color;
    background-color: alpha(@accent_bg_color, 0.22);
    border: 1px solid alpha(@accent_bg_color, 0.52);
}}
.alluvium-nav-group.active-nav:hover {{
    background-color: alpha(@accent_bg_color, 0.28);
}}
button.alluvium-nav-group-main {{
    min-height: 0px;
    min-width: 0px;
    padding: 7px 4px 7px 12px;
    border-radius: 10px;
    font-size: 14px;
    font-weight: 500;
    color: inherit;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
}}
button.alluvium-nav-group-chev {{
    min-width: 24px;
    min-height: 24px;
    padding: 2px;
    margin-right: 5px;
    border-radius: 8px;
    color: inherit;
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    transition: background-color 120ms ease;
}}
button.alluvium-nav-group-chev:hover {{
    background-color: alpha({fg_col}, 0.12);
}}
.alluvium-nav-group.active-nav button.alluvium-nav-group-chev:hover {{
    background-color: alpha(@accent_color, 0.22);
}}

button.alluvium-subfilter {{
    min-height: 0px;
    min-width: 0px;
    padding: 5px 10px 5px 26px;
    border-radius: 10px;
    font-size: 13px;
    font-weight: 500;
    color: {muted_col};
    background-color: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
}}
button.alluvium-subfilter:hover {{
    color: {fg_col};
    background-color: alpha({secondary_bg}, 0.85);
}}
button.alluvium-subfilter.active-nav {{
    color: @accent_color;
    background-color: alpha(@accent_bg_color, 0.22);
}}

/* Category filter & Settings tabs */
button.alluvium-filter-tab {{
    min-height: 0px;
    min-width: 0px;
    padding: 5px 11px;
    border-radius: 11px;
    font-size: 13px;
    font-weight: 500;
    color: {muted_col};
    background-color: transparent;
    background-image: none;
    border: 1px solid transparent;
    box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease, border-color 140ms ease;
}}
button.alluvium-filter-tab:hover {{
    color: {fg_col};
    background-color: alpha({secondary_bg}, 0.88);
}}
button.alluvium-filter-tab.active-tab {{
    color: @accent_color;
    background-color: alpha(@accent_bg_color, 0.22);
    border: 1px solid alpha(@accent_bg_color, 0.52);
}}

/* Consistent Alluvium page header */
.alluvium-page-header {{
    padding: 10px 20px 6px 20px;
}}
.alluvium-page-icon {{
    min-width: 32px;
    min-height: 32px;
    border-radius: 10px;
    background-color: alpha(@accent_bg_color, 0.22);
    border: 1px solid alpha(@accent_bg_color, 0.36);
    color: @accent_color;
}}
.alluvium-page-title {{
    font-size: 18px;
    font-weight: 600;
    color: {fg_col};
}}
.alluvium-cat-badge {{
    padding: 2px 9px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    background-color: alpha(@accent_bg_color, 0.24);
    color: @accent_color;
}}
.alluvium-muted {{
    color: {muted_col};
}}
.alluvium-xs {{
    font-size: 12.5px;
}}

/* Empty state icon tile */
.alluvium-empty-icon {{
    min-width: 60px;
    min-height: 60px;
    border-radius: 16px;
    background-color: alpha(@accent_bg_color, 0.26);
    border: 1px solid alpha(@accent_bg_color, 0.46);
    color: @accent_color;
}}

/* Crisp readable rounded Alluvium buttons */
button.alluvium-primary-btn {{
    min-height: 0px;
    min-width: 0px;
    background-color: @accent_bg_color;
    background-image: none;
    color: #ffffff;
    border-radius: 12px;
    padding: 6px 15px;
    font-size: 13.5px;
    font-weight: 600;
    border: 1px solid alpha(@accent_bg_color, 0.95);
    box-shadow: none;
    transition: background-color 140ms ease;
}}
button.alluvium-primary-btn:hover {{
    background-color: mix(@accent_bg_color, #ffffff, 0.14);
}}
button.alluvium-primary-btn:disabled {{
    opacity: 0.45;
}}

button.alluvium-soft-btn {{
    min-height: 0px;
    min-width: 0px;
    background-color: alpha(@accent_bg_color, 0.22);
    background-image: none;
    color: @accent_color;
    border: 1px solid alpha(@accent_bg_color, 0.46);
    border-radius: 12px;
    padding: 7px 17px;
    font-size: 13.5px;
    font-weight: 500;
    box-shadow: none;
    transition: background-color 140ms ease;
}}
button.alluvium-soft-btn:hover {{
    background-color: alpha(@accent_bg_color, 0.32);
}}

button.alluvium-secondary-btn {{
    min-height: 0px;
    min-width: 0px;
    background-color: {secondary_bg};
    background-image: none;
    color: {fg_col};
    border: 1px solid {border_col};
    border-radius: 11px;
    padding: 5px 13px;
    font-size: 13px;
    font-weight: 500;
    box-shadow: none;
    transition: background-color 140ms ease;
}}
button.alluvium-secondary-btn:hover {{
    background-color: {hover_bg};
}}

button.alluvium-ghost-btn {{
    min-height: 0px;
    min-width: 0px;
    background-color: transparent;
    background-image: none;
    color: {muted_col};
    border: none;
    border-radius: 10px;
    padding: 5px 9px;
    font-size: 13px;
    font-weight: 500;
    box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease;
}}
button.alluvium-ghost-btn:hover {{
    color: {fg_col};
    background-color: alpha({secondary_bg}, 0.90);
}}
button.alluvium-ghost-btn.destructive-action {{
    color: #f87171;
}}
button.alluvium-ghost-btn.destructive-action:hover {{
    background-color: alpha(#ef4444, 0.16);
}}

/* Cards & inputs */
.alluvium-card {{
    background-color: {card_bg};
    border: 1px solid {border_col};
    border-radius: 12px;
    padding: 12px 14px;
    box-shadow: none;
}}
.alluvium-card:hover {{
    border-color: alpha(@accent_bg_color, 0.45);
}}
.alluvium-card.card-complete {{
    border-color: alpha(#22d366, 0.42);
    background-color: alpha(#22d366, 0.08);
}}
.alluvium-card.card-failed {{
    border-color: alpha(#ff4d6d, 0.45);
    background-color: alpha(#ff4d6d, 0.08);
}}

.alluvium-thumb-box {{
    min-width: 80px;
    min-height: 48px;
    border-radius: 9px;
    background-color: {secondary_bg};
    border: 1px solid alpha({border_col}, 0.85);
    color: {muted_col};
}}

entry.alluvium-input,
entry.alluvium-search,
.alluvium-search {{
    min-height: 36px;
    background-color: {card_bg};
    background-image: none;
    border: 1px solid {border_col};
    border-radius: 11px;
    padding: 4px 11px;
    font-size: 14px;
    color: {fg_col};
    box-shadow: none;
}}
entry.alluvium-input:focus-within,
entry.alluvium-search:focus-within,
.alluvium-search:focus-within {{
    border-color: @accent_bg_color;
    box-shadow: 0 0 0 1px alpha(@accent_bg_color, 0.45);
}}

dropdown.alluvium-dropdown > button {{
    min-height: 36px;
    background-color: {card_bg};
    background-image: none;
    border: 1px solid {border_col};
    border-radius: 11px;
    padding: 4px 11px;
    font-size: 14px;
    color: {fg_col};
    box-shadow: none;
}}
dropdown.alluvium-dropdown > button:hover {{
    background-color: {secondary_bg};
}}

/* Status badges & counts */
.alluvium-badge {{
    padding: 2px 9px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 600;
}}
.status-queued {{
    background-color: alpha({secondary_bg}, 0.95);
    color: {muted_col};
}}
.status-downloading {{
    background-color: alpha(@accent_bg_color, 0.28);
    color: @accent_color;
}}
.status-postprocessing {{
    background-color: alpha(#fbbf24, 0.24);
    color: #fbbf24;
}}
.status-complete {{
    background-color: alpha(#22d366, 0.22);
    color: #4ade80;
}}
.status-failed {{
    background-color: alpha(#ff4d6d, 0.22);
    color: #fb7185;
}}
.status-cancelled {{
    background-color: alpha({secondary_bg}, 0.75);
    color: {muted_col};
}}

.count-pill {{
    padding: 1px 6px;
    border-radius: 999px;
    font-size: 10.5px;
    font-weight: 700;
    background-color: @accent_bg_color;
    color: #ffffff;
}}

.tab-count-pill {{
    padding: 0px 6px;
    border-radius: 999px;
    font-size: 10.5px;
    font-weight: 600;
    background-color: alpha({secondary_bg}, 0.95);
    color: {muted_col};
}}
button.active-tab .tab-count-pill {{
    background-color: alpha(@accent_bg_color, 0.28);
    color: @accent_color;
}}

/* Fluid Gradient Progress Bar */
progressbar.alluvium-progress trough {{
    min-height: 7px;
    border-radius: 999px;
    background-color: {trough_bg};
    border: 1px solid alpha({border_col}, 0.7);
}}
progressbar.alluvium-progress progress {{
    min-height: 7px;
    border-radius: 999px;
    background-image: linear-gradient(90deg, @accent_bg_color, #c084fc, #f472b6);
    background-color: @accent_bg_color;
}}

.alluvium-speed-pill {{
    padding: 1px 6px;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 600;
    font-family: monospace;
    background-color: alpha({secondary_bg}, 0.95);
    border: 1px solid alpha({border_col}, 0.85);
    color: {fg_col};
}}

.step-pill {{
    padding: 4px 11px;
    border-radius: 10px;
    font-size: 12.5px;
    font-weight: 600;
    background-color: {secondary_bg};
    color: {muted_col};
}}
.step-pill.step-active {{
    background-color: @accent_bg_color;
    color: #ffffff;
}}
.step-pill.step-done {{
    background-color: alpha(@accent_bg_color, 0.24);
    color: @accent_color;
}}

/* Toggle chips in Add Download dialog */
togglebutton.alluvium-chip {{
    min-height: 0px;
    min-width: 0px;
    padding: 5px 12px;
    border-radius: 10px;
    font-size: 13px;
    font-weight: 500;
    background-color: {secondary_bg};
    background-image: none;
    border: 1px solid {border_col};
    color: {muted_col};
    box-shadow: none;
}}
togglebutton.alluvium-chip:checked {{
    background-color: alpha(@accent_bg_color, 0.24);
    color: @accent_color;
    border-color: alpha(@accent_bg_color, 0.55);
}}

togglebutton.alluvium-sb-chip {{
    min-height: 0px;
    min-width: 0px;
    padding: 5px 11px;
    border-radius: 9px;
    font-size: 12.5px;
    font-weight: 500;
    background-color: alpha({secondary_bg}, 0.65);
    background-image: none;
    border: 1px solid {border_col};
    color: {muted_col};
    box-shadow: none;
}}
togglebutton.alluvium-sb-chip:hover {{
    color: {fg_col};
}}
togglebutton.alluvium-sb-chip:checked {{
    background-color: alpha(#f59e0b, 0.22);
    color: {amber_text};
    border-color: alpha(#f59e0b, 0.58);
}}

/* Add Download Modal (matching original AddDownloadDialog.tsx) */
.alluvium-modal-root {{
    background-color: {card_bg};
    color: {fg_col};
}}
.alluvium-modal-header {{
    padding: 14px 20px;
    border-bottom: 1px solid {border_col};
    background-color: {card_bg};
}}
.alluvium-modal-title {{
    font-size: 16px;
    font-weight: 600;
    color: {fg_col};
}}
.alluvium-step-dot {{
    min-width: 7px;
    min-height: 7px;
    border-radius: 999px;
    background-color: {hover_bg};
    transition: background-color 150ms ease;
}}
.alluvium-step-dot.dot-active {{
    background-color: @accent_bg_color;
}}
.alluvium-step-caption {{
    font-size: 12px;
    color: {muted_col};
}}
.alluvium-modal-preview {{
    padding: 10px 20px;
    background-color: alpha({secondary_bg}, 0.50);
    border-bottom: 1px solid {border_col};
}}
.alluvium-modal-footer {{
    padding: 12px 20px;
    border-top: 1px solid {border_col};
    background-color: {card_bg};
}}

.alluvium-url-field {{
    min-height: 40px;
    background-color: {secondary_bg};
    border: 1px solid {border_col};
    border-radius: 11px;
    padding: 2px 6px 2px 11px;
    transition: border-color 140ms ease;
}}
.alluvium-url-field:focus-within {{
    border-color: @accent_bg_color;
    box-shadow: 0 0 0 1px alpha(@accent_bg_color, 0.42);
}}
entry.alluvium-url-entry {{
    background: transparent;
    border: none;
    box-shadow: none;
    outline: none;
    padding: 4px 6px;
    font-family: monospace;
    font-size: 13.5px;
    color: {fg_col};
}}
entry.alluvium-url-entry:focus-within {{
    box-shadow: none;
    border: none;
    outline: none;
}}

.alluvium-error-banner {{
    padding: 10px 12px;
    border-radius: 10px;
    background-color: alpha(#ef4444, 0.14);
    border: 1px solid alpha(#ef4444, 0.42);
    color: #f87171;
    font-size: 13px;
}}

.alluvium-subtle-box {{
    padding: 12px 14px;
    border-radius: 12px;
    background-color: alpha({secondary_bg}, 0.45);
    border: 1px solid alpha({border_col}, 0.72);
}}

.alluvium-platform-pill {{
    padding: 3px 9px;
    border-radius: 8px;
    background-color: alpha({hover_bg}, 0.78);
    color: {muted_col};
    font-size: 11.5px;
    font-weight: 500;
}}

.alluvium-field-label {{
    font-size: 12.5px;
    font-weight: 500;
    color: {muted_col};
}}
.alluvium-accent-icon {{
    color: @accent_color;
}}
.alluvium-accent-text {{
    color: @accent_color;
    font-weight: 600;
}}
.alluvium-mono {{
    font-family: monospace;
}}

button.alluvium-seg-btn {{
    min-height: 0px;
    min-width: 0px;
    padding: 8px 12px;
    border-radius: 10px;
    font-size: 13.5px;
    font-weight: 500;
    background-color: alpha({secondary_bg}, 0.65);
    background-image: none;
    border: 1px solid {border_col};
    color: {muted_col};
    box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease, border-color 140ms ease;
}}
button.alluvium-seg-btn:hover {{
    color: {fg_col};
    background-color: {hover_bg};
}}
button.alluvium-seg-btn.seg-active {{
    background-color: alpha(@accent_bg_color, 0.22);
    border-color: alpha(@accent_bg_color, 0.55);
    color: @accent_color;
}}

.alluvium-trim-summary {{
    padding: 6px 12px;
    border-radius: 9px;
    background-color: alpha({secondary_bg}, 0.65);
    border: 1px solid alpha({border_col}, 0.65);
    font-size: 12px;
}}

button.alluvium-preset-btn {{
    min-height: 0px;
    min-width: 0px;
    padding: 3px 9px;
    border-radius: 8px;
    font-size: 11.5px;
    font-weight: 500;
    background-color: {secondary_bg};
    background-image: none;
    border: 1px solid alpha({border_col}, 0.85);
    color: {fg_col};
    box-shadow: none;
}}
button.alluvium-preset-btn:hover {{
    background-color: {hover_bg};
}}

.alluvium-check-row {{
    padding: 8px 12px;
    border-radius: 10px;
    background-color: alpha({secondary_bg}, 0.42);
    border: 1px solid alpha({border_col}, 0.58);
    transition: background-color 120ms ease;
}}
.alluvium-check-row:hover {{
    background-color: alpha({secondary_bg}, 0.78);
}}

.alluvium-review-table {{
    border-radius: 12px;
    border: 1px solid alpha({border_col}, 0.85);
    background-color: alpha({secondary_bg}, 0.22);
}}
.alluvium-review-row {{
    padding: 9px 14px;
    border-bottom: 1px solid alpha({border_col}, 0.55);
}}
.alluvium-review-row.review-row-alt {{
    background-color: alpha({secondary_bg}, 0.40);
}}
.alluvium-review-row.review-row-last {{
    border-bottom: none;
}}
.alluvium-ready-row {{
    color: {green_text};
    font-size: 12.5px;
    font-weight: 500;
}}
.alluvium-mini-thumb {{
    min-width: 76px;
    min-height: 48px;
    border-radius: 9px;
    background-color: {secondary_bg};
    border: 1px solid alpha({border_col}, 0.85);
    color: @accent_color;
}}
"#
        );

        self.provider.load_from_string(&css);
    }
}

fn detect_desktop_env() -> String {
    std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn build_window_controls_css(win_bg: &str, fg_col: &str, hover_bg: &str) -> String {
    // Respect custom KDE Aurorae/Klassy window decoration SVGs if kde-gtk-config exported them
    if let Some(cfg_dir) = dirs_next::config_dir() {
        let assets_dir = cfg_dir.join("gtk-4.0").join("assets");
        if assets_dir.join("close-normal.svg").is_file() {
            let base = assets_dir.to_string_lossy().replace('\\', "/");
            return format!(
                r#"
headerbar.alluvium-headerbar windowcontrols {{
    border-spacing: 6px;
}}
headerbar.alluvium-headerbar windowcontrols > button {{
    min-width: 22px;
    min-height: 22px;
    padding: 0px;
    margin: 0px;
    background-color: transparent;
    background-position: center;
    background-repeat: no-repeat;
    background-size: 18px 18px;
    border: none;
    box-shadow: none;
}}
headerbar.alluvium-headerbar windowcontrols > button > image {{
    opacity: 0;
    background: none;
    box-shadow: none;
    padding: 0px;
}}
headerbar.alluvium-headerbar windowcontrols > button.close {{ background-image: url("file://{base}/close-normal.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.close:hover {{ background-image: url("file://{base}/close-hover.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.close:active {{ background-image: url("file://{base}/close-active.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.close:backdrop {{ background-image: url("file://{base}/close-backdrop-normal.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.maximize {{ background-image: url("file://{base}/maximize-normal.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.maximize:hover {{ background-image: url("file://{base}/maximize-hover.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.maximize:active {{ background-image: url("file://{base}/maximize-active.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.maximize:backdrop {{ background-image: url("file://{base}/maximize-backdrop-normal.svg"); }}
.maximized headerbar.alluvium-headerbar windowcontrols > button.maximize {{ background-image: url("file://{base}/maximized-normal.svg"); }}
.maximized headerbar.alluvium-headerbar windowcontrols > button.maximize:hover {{ background-image: url("file://{base}/maximized-hover.svg"); }}
.maximized headerbar.alluvium-headerbar windowcontrols > button.maximize:active {{ background-image: url("file://{base}/maximized-active.svg"); }}
.maximized headerbar.alluvium-headerbar windowcontrols > button.maximize:backdrop {{ background-image: url("file://{base}/maximized-backdrop-normal.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.minimize {{ background-image: url("file://{base}/minimize-normal.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.minimize:hover {{ background-image: url("file://{base}/minimize-hover.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.minimize:active {{ background-image: url("file://{base}/minimize-active.svg"); }}
headerbar.alluvium-headerbar windowcontrols > button.minimize:backdrop {{ background-image: url("file://{base}/minimize-backdrop-normal.svg"); }}
"#
            );
        }
    }

    if cfg!(target_os = "windows") {
        return format!(
            r#"
headerbar.alluvium-headerbar windowcontrols {{
    border-spacing: 0px;
}}
headerbar.alluvium-headerbar windowcontrols > button {{
    min-width: 36px;
    min-height: 30px;
    padding: 0px;
    border-radius: 0px;
    background: none;
    box-shadow: none;
}}
headerbar.alluvium-headerbar windowcontrols > button > image {{
    min-width: 36px;
    min-height: 30px;
    padding: 0px;
    border-radius: 0px;
    background-color: transparent;
    color: {fg_col};
    box-shadow: none;
}}
headerbar.alluvium-headerbar windowcontrols > button:hover > image {{
    background-color: {hover_bg};
}}
headerbar.alluvium-headerbar windowcontrols > button.close:hover > image {{
    background-color: #c42b1c;
    color: #ffffff;
}}
"#
        );
    }

    if cfg!(target_os = "macos") {
        return r#"
headerbar.alluvium-headerbar windowcontrols {
    border-spacing: 6px;
}
headerbar.alluvium-headerbar windowcontrols > button {
    min-width: 14px;
    min-height: 14px;
    padding: 0px;
    background: none;
    box-shadow: none;
}
headerbar.alluvium-headerbar windowcontrols > button > image {
    min-width: 12px;
    min-height: 12px;
    padding: 1px;
    border-radius: 999px;
    color: transparent;
    box-shadow: none;
}
headerbar.alluvium-headerbar windowcontrols > button.close > image { background-color: #ff5f57; }
headerbar.alluvium-headerbar windowcontrols > button.minimize > image { background-color: #febc2e; }
headerbar.alluvium-headerbar windowcontrols > button.maximize > image { background-color: #28c840; }
headerbar.alluvium-headerbar windowcontrols:hover > button > image { color: rgba(0, 0, 0, 0.55); }
"#
        .to_string();
    }

    let desktop = detect_desktop_env();

    // KDE Plasma (Breeze): flat icons at rest, inverted hover disc, crimson close disc
    if desktop.contains("kde") || desktop.contains("plasma") {
        return format!(
            r#"
headerbar.alluvium-headerbar windowcontrols {{
    border-spacing: 6px;
}}
headerbar.alluvium-headerbar windowcontrols > button {{
    min-width: 24px;
    min-height: 24px;
    padding: 0px;
    margin: 0px;
    background: none;
    border: none;
    box-shadow: none;
}}
headerbar.alluvium-headerbar windowcontrols > button > image {{
    min-width: 18px;
    min-height: 18px;
    padding: 3px;
    border-radius: 999px;
    background-color: transparent;
    color: {fg_col};
    box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease;
}}
headerbar.alluvium-headerbar windowcontrols > button:backdrop > image {{
    opacity: 0.48;
}}
headerbar.alluvium-headerbar windowcontrols > button:hover > image {{
    background-color: {fg_col};
    color: {win_bg};
}}
headerbar.alluvium-headerbar windowcontrols > button:active > image {{
    background-color: alpha({fg_col}, 0.72);
    color: {win_bg};
}}
headerbar.alluvium-headerbar windowcontrols > button.close:hover > image {{
    background-color: #da4453;
    color: #ffffff;
}}
headerbar.alluvium-headerbar windowcontrols > button.close:active > image {{
    background-color: #b53442;
    color: #ffffff;
}}
"#
        );
    }

    // GNOME / Pantheons / Budgie keep native Libadwaita windowcontrols
    if desktop.contains("gnome") || desktop.contains("budgie") || desktop.contains("pantheon") {
        return r#"
headerbar.alluvium-headerbar windowcontrols > button {
    min-width: 24px;
    min-height: 24px;
    padding: 0px;
}
"#
        .to_string();
    }

    // Other Linux desktops (XFCE, Cinnamon, MATE, LXQt, Hyprland, etc.): clean flat icons
    format!(
        r#"
headerbar.alluvium-headerbar windowcontrols {{
    border-spacing: 4px;
}}
headerbar.alluvium-headerbar windowcontrols > button {{
    min-width: 24px;
    min-height: 24px;
    padding: 0px;
    background: none;
    border: none;
    box-shadow: none;
}}
headerbar.alluvium-headerbar windowcontrols > button > image {{
    min-width: 18px;
    min-height: 18px;
    padding: 3px;
    border-radius: 999px;
    background-color: transparent;
    color: {fg_col};
    box-shadow: none;
    transition: background-color 140ms ease, color 140ms ease;
}}
headerbar.alluvium-headerbar windowcontrols > button:hover > image {{
    background-color: {hover_bg};
}}
headerbar.alluvium-headerbar windowcontrols > button.close:hover > image {{
    background-color: #dc2626;
    color: #ffffff;
}}
"#
    )
}

pub fn clear_box(container: &gtk4::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

pub fn is_torrent_input(input: &str) -> bool {
    let trimmed = input.trim();
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("magnet:?") || lower.ends_with(".torrent")
}

pub fn extract_torrent_name(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.to_ascii_lowercase().starts_with("magnet:?") {
        for part in trimmed[8..].split('&') {
            if let Some(val) = part.strip_prefix("dn=") {
                let decoded = url_decode_simple(val);
                if !decoded.trim().is_empty() {
                    return decoded;
                }
            }
        }
        return "Magnet Download".to_string();
    }
    std::path::Path::new(trimmed)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Torrent Download".to_string())
}

fn url_decode_simple(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn format_duration(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{}:{:02}", m, s)
    }
}

pub fn format_relative_time(ts: i64) -> String {
    let now = Utc::now().timestamp();
    let diff = (now - ts).max(0);
    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else if diff < 86400 * 30 {
        format!("{}d ago", diff / 86400)
    } else {
        chrono::DateTime::from_timestamp(ts, 0)
            .map(|dt| dt.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "unknown".to_string())
    }
}

pub fn format_bytes(bytes: i64) -> String {
    if bytes < 0 {
        return String::new();
    }
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.2} GB", b / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / (1024.0 * 1024.0))
    } else if b >= 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}
