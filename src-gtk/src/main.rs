#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod i18n;
mod ui;

use crate::core::{AppCore, APP_ID};
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::RefCell;

fn main() -> glib::ExitCode {
    let rt_cell: RefCell<Option<tokio::runtime::Runtime>> = RefCell::new(None);
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_activate(move |app| {
        if let Some(win) = app.active_window() {
            win.present();
            return;
        }
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime");
        let (core, rx) = AppCore::new(rt.handle().clone());
        *rt_cell.borrow_mut() = Some(rt);
        ui::window::build_main_window(app, core, rx);
    });

    app.run()
}
