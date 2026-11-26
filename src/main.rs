//! Keyro GTK4 desktop application entry point.

mod camera_preview;
mod commands;
mod enroll_wizard;
mod tasks;
mod window;

use gtk4::prelude::*;
use gtk4::Application;
use std::cell::RefCell;
use std::rc::Rc;

const APP_ID: &str = "dev.abdou.keyro";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    let active_window = Rc::new(RefCell::new(None::<Rc<RefCell<window::AppWindow>>>));

    let active_window_on_activate = active_window.clone();
    app.connect_activate(move |app| {
        if let Some(existing) = active_window_on_activate.borrow().as_ref() {
            existing.borrow().present();
            return;
        }

        *active_window_on_activate.borrow_mut() = Some(window::AppWindow::new(app));
    });

    let active_window_on_shutdown = active_window.clone();
    app.connect_shutdown(move |_| {
        active_window_on_shutdown.borrow_mut().take();
    });

    app.run();
}
