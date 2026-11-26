//! Main Keyro manager window.

use crate::camera_preview::CameraPreview;
use crate::commands;
use crate::enroll_wizard::EnrollWizard;
use crate::tasks::run_background;
use gtk4::prelude::*;
use gtk4::{
    ApplicationWindow, Box, Button, HeaderBar, Label, ListBox, ListBoxRow, ScrolledWindow, Stack,
    StackSwitcher, Window,
};
use std::cell::RefCell;
use std::rc::Rc;

pub struct AppWindow {
    window: ApplicationWindow,
    camera: Option<CameraPreview>,
    stack: Stack,
    user_list: ListBox,
    status: Label,
    toggle_btn: Button,
    cam_scroll: ScrolledWindow,
    cam_placeholder: Label,
    start_cam_btn: Button,
    stop_cam_btn: Button,
    active_enroll: Option<Rc<RefCell<EnrollWizard>>>,
}

impl AppWindow {
    pub fn new(app: &gtk4::Application) -> Rc<RefCell<Self>> {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Keyro")
            .default_width(980)
            .default_height(680)
            .build();

        let cam_scroll = ScrolledWindow::new();
        cam_scroll.set_hexpand(true);
        cam_scroll.set_vexpand(true);
        cam_scroll.set_min_content_width(640);
        cam_scroll.set_min_content_height(420);

        let cam_placeholder = Label::new(Some("Start the camera to preview the capture device."));
        cam_placeholder.set_halign(gtk4::Align::Center);
        cam_placeholder.set_valign(gtk4::Align::Center);
        cam_placeholder.set_wrap(true);
        cam_scroll.set_child(Some(&cam_placeholder));

        let user_list = ListBox::new();
        user_list.set_selection_mode(gtk4::SelectionMode::Single);

        let this = Rc::new(RefCell::new(Self {
            window,
            camera: None,
            stack: Stack::new(),
            user_list,
            status: Label::new(Some("Connecting to Keyro…")),
            toggle_btn: Button::with_label("Checking status…"),
            cam_scroll,
            cam_placeholder,
            start_cam_btn: Button::with_label("Start camera"),
            stop_cam_btn: Button::with_label("Stop camera"),
            active_enroll: None,
        }));

        Self::build_ui(&this);
        Self::load_initial_state(&this);
        Self::refresh_users(&this);
        this.borrow().window.present();
        this
    }

    pub fn present(&self) {
        self.window.present();
    }

    fn build_ui(this: &Rc<RefCell<Self>>) {
        let state = this.borrow();
        let window = &state.window;

        let root = Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(0)
            .build();
        window.set_child(Some(&root));

        let header = HeaderBar::new();
        let brand = Label::new(Some("Keyro"));
        brand.add_css_class("title");
        header.set_title_widget(Some(&brand));

        let switcher = StackSwitcher::new();
        switcher.set_stack(Some(&state.stack));
        header.pack_end(&switcher);
        root.append(&header);

        state.stack.set_hexpand(true);
        state.stack.set_vexpand(true);
        state
            .stack
            .set_transition_type(gtk4::StackTransitionType::Crossfade);
        root.append(&state.stack);

        // Camera page
        let camera_page = Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(12)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(18)
            .margin_end(18)
            .build();

        let camera_title = Label::new(Some("Camera preview"));
        camera_title.add_css_class("title-2");
        camera_title.set_halign(gtk4::Align::Start);
        camera_page.append(&camera_title);

        let camera_description = Label::new(Some(
            "Preview the configured capture device before enrolling a face.",
        ));
        camera_description.set_halign(gtk4::Align::Start);
        camera_description.add_css_class("dim-label");
        camera_page.append(&camera_description);

        camera_page.append(&state.cam_scroll);

        let camera_controls = Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(8)
            .build();
        state.start_cam_btn.add_css_class("suggested-action");
        state.stop_cam_btn.set_sensitive(false);
        camera_controls.append(&state.start_cam_btn);
        camera_controls.append(&state.stop_cam_btn);
        camera_page.append(&camera_controls);

        state
            .stack
            .add_titled(&camera_page, Some("camera"), "Camera");

        // Enrolled users page
        let users_page = Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(12)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(18)
            .margin_end(18)
            .build();

        let users_title = Label::new(Some("Enrolled users"));
        users_title.add_css_class("title-2");
        users_title.set_halign(gtk4::Align::Start);
        users_page.append(&users_title);

        let users_description = Label::new(Some(
            "Face models are stored locally by Keyro. Select a user to remove their model.",
        ));
        users_description.set_halign(gtk4::Align::Start);
        users_description.add_css_class("dim-label");
        users_page.append(&users_description);

        let user_scroll = ScrolledWindow::new();
        user_scroll.set_hexpand(true);
        user_scroll.set_vexpand(true);
        user_scroll.set_min_content_height(280);
        user_scroll.set_child(Some(&state.user_list));
        users_page.append(&user_scroll);

        let user_controls = Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(8)
            .build();
        let add_btn = Button::with_label("Add face");
        add_btn.add_css_class("suggested-action");
        let remove_btn = Button::with_label("Remove selected");
        remove_btn.set_sensitive(false);
        let refresh_btn = Button::with_label("Refresh");
        user_controls.append(&add_btn);
        user_controls.append(&remove_btn);
        user_controls.append(&refresh_btn);
        users_page.append(&user_controls);

        state.stack.add_titled(&users_page, Some("users"), "Users");

        // Settings and status footer
        let footer = Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(8)
            .margin_top(10)
            .margin_bottom(12)
            .margin_start(18)
            .margin_end(18)
            .build();

        let settings_btn = Button::with_label("Configuration");
        let test_btn = Button::with_label("Test camera");
        footer.append(&settings_btn);
        footer.append(&test_btn);
        footer.append(&state.toggle_btn);
        root.append(&footer);

        let status_box = Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(8)
            .margin_bottom(10)
            .margin_start(18)
            .margin_end(18)
            .build();
        state.status.set_halign(gtk4::Align::Start);
        state.status.set_hexpand(true);
        state.status.set_wrap(true);
        state.status.add_css_class("dim-label");
        status_box.append(&state.status);
        root.append(&status_box);

        // Selection state
        let remove_btn_for_selection = remove_btn.clone();
        state.user_list.connect_row_selected(move |_, row| {
            remove_btn_for_selection.set_sensitive(row.is_some());
        });

        // Start/stop preview
        let weak = Rc::downgrade(this);
        state.start_cam_btn.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let state = app.borrow();
                if state.camera.is_some() || !state.start_cam_btn.is_sensitive() {
                    return;
                }
                state.start_cam_btn.set_sensitive(false);
                state
                    .status
                    .set_text("Reading the configured camera device…");
            }

            let weak_done = Rc::downgrade(&app);
            run_background(commands::get_config, move |result| {
                let device = result
                    .ok()
                    .and_then(|configuration| {
                        configuration
                            .get("device_path")
                            .and_then(serde_json::Value::as_str)
                            .map(str::to_owned)
                    })
                    .filter(|device| !device.is_empty())
                    .unwrap_or_else(|| "/dev/video0".to_string());

                let Some(app) = weak_done.upgrade() else {
                    return;
                };
                let mut state = app.borrow_mut();
                match CameraPreview::new(&device) {
                    Ok(camera) => {
                        let picture = camera.widget().clone();
                        state.cam_scroll.set_child(Some(&picture));
                        state.camera = Some(camera);
                        state.start_cam_btn.set_sensitive(false);
                        state.stop_cam_btn.set_sensitive(true);
                        state
                            .status
                            .set_text(&format!("Camera preview started using {device}."));
                    }
                    Err(error) => {
                        state.start_cam_btn.set_sensitive(true);
                        state
                            .status
                            .set_text(&format!("Could not start camera ({device}): {error}"));
                    }
                }
            });
        });

        let weak = Rc::downgrade(this);
        state.stop_cam_btn.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                let mut state = app.borrow_mut();
                state.camera.take();
                let placeholder = state.cam_placeholder.clone();
                state.cam_scroll.set_child(Some(&placeholder));
                state.start_cam_btn.set_sensitive(true);
                state.stop_cam_btn.set_sensitive(false);
                state.status.set_text("Camera preview stopped.");
            }
        });

        // Open the enrollment wizard
        let weak = Rc::downgrade(this);
        add_btn.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else {
                return;
            };

            let parent: Window = app.borrow().window.clone().upcast();
            let complete_weak = Rc::downgrade(&app);
            let close_weak = Rc::downgrade(&app);

            let wizard = EnrollWizard::new(
                &parent,
                move |user| {
                    if let Some(app) = complete_weak.upgrade() {
                        app.borrow()
                            .status
                            .set_text(&format!("Enrolled face model for {user}."));
                        Self::refresh_users(&app);
                    }
                },
                move || {
                    if let Some(app) = close_weak.upgrade() {
                        app.borrow_mut().active_enroll = None;
                    }
                },
            );

            app.borrow_mut().active_enroll = Some(wizard.clone());
            wizard.borrow().present();
        });

        // Remove selected enrollment
        let weak = Rc::downgrade(this);
        remove_btn.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else {
                return;
            };

            let user = {
                let state = app.borrow();
                let Some(row) = state.user_list.selected_row() else {
                    return;
                };
                let Some(child) = row.child() else {
                    return;
                };
                let Ok(label) = child.downcast::<Label>() else {
                    return;
                };
                label.text().to_string()
            };

            let status = app.borrow().status.clone();
            let user_for_ui = user.clone();
            let weak_done = Rc::downgrade(&app);
            status.set_text(&format!("Removing the face model for {user}…"));
            run_background(
                move || commands::remove_user(&user),
                move |result| {
                    if let Some(app) = weak_done.upgrade() {
                        match result {
                            Ok(()) => {
                                app.borrow().status.set_text(&format!(
                                    "Removed the face model for {user_for_ui}."
                                ));
                                Self::refresh_users(&app);
                            }
                            Err(error) => {
                                app.borrow()
                                    .status
                                    .set_text(&format!("Could not remove face model: {error}"));
                            }
                        }
                    }
                },
            );
        });

        // Refresh enrolled user list
        let weak = Rc::downgrade(this);
        refresh_btn.connect_clicked(move |_| {
            if let Some(app) = weak.upgrade() {
                Self::refresh_users(&app);
            }
        });

        // Read configuration
        let weak = Rc::downgrade(this);
        settings_btn.connect_clicked(move |_| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let parent: Window = app.borrow().window.clone().upcast();
            let status = app.borrow().status.clone();
            status.set_text("Loading Keyro configuration…");

            run_background(commands::get_config, move |result| match result {
                Ok(configuration) => {
                    status.set_text("Configuration loaded.");
                    Self::show_configuration(&parent, &configuration);
                }
                Err(error) => {
                    status.set_text(&format!("Could not load configuration: {error}"));
                }
            });
        });

        // Camera test
        let weak = Rc::downgrade(this);
        test_btn.connect_clicked(move |button| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            button.set_sensitive(false);
            app.borrow().status.set_text("Testing camera…");

            let button = button.clone();
            let weak_done = Rc::downgrade(&app);
            run_background(commands::test_camera, move |result| {
                button.set_sensitive(true);
                if let Some(app) = weak_done.upgrade() {
                    match result {
                        Ok(()) => app.borrow().status.set_text("Camera test passed."),
                        Err(error) => app
                            .borrow()
                            .status
                            .set_text(&format!("Camera test failed: {error}")),
                    }
                }
            });
        });

        // Enable/disable Keyro
        let weak = Rc::downgrade(this);
        state.toggle_btn.connect_clicked(move |button| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let currently_enabled = button.label().as_deref() == Some("Disable Keyro");
            button.set_sensitive(false);
            let button = button.clone();
            let weak_done = Rc::downgrade(&app);
            app.borrow().status.set_text(if currently_enabled {
                "Disabling Keyro…"
            } else {
                "Enabling Keyro…"
            });

            run_background(
                move || commands::set_enabled(!currently_enabled),
                move |result| {
                    button.set_sensitive(true);
                    if let Some(app) = weak_done.upgrade() {
                        match result {
                            Ok(()) => {
                                button.set_label(if currently_enabled {
                                    "Enable Keyro"
                                } else {
                                    "Disable Keyro"
                                });
                                app.borrow().status.set_text(if currently_enabled {
                                    "Keyro disabled."
                                } else {
                                    "Keyro enabled."
                                });
                            }
                            Err(error) => {
                                app.borrow()
                                    .status
                                    .set_text(&format!("Could not change Keyro state: {error}"));
                            }
                        }
                    }
                },
            );
        });

        // Do not close the application while a privileged enrollment is still running.
        let weak = Rc::downgrade(this);
        state.window.connect_close_request(move |_| {
            let Some(app) = weak.upgrade() else {
                return gtk4::glib::Propagation::Proceed;
            };

            let wizard = {
                let mut state = app.borrow_mut();
                state.camera.take();
                state.active_enroll.take()
            };

            if let Some(wizard) = wizard {
                if wizard.borrow().is_busy() {
                    app.borrow_mut().active_enroll = Some(wizard);
                    app.borrow().status.set_text(
                        "Wait for the enrollment operation to finish before closing Keyro.",
                    );
                    return gtk4::glib::Propagation::Stop;
                }

                wizard.borrow().close();
            }

            gtk4::glib::Propagation::Proceed
        });
    }

    fn load_initial_state(this: &Rc<RefCell<Self>>) {
        let status = this.borrow().status.clone();
        let toggle_btn = this.borrow().toggle_btn.clone();
        status.set_text("Checking Keyro installation…");

        run_background(
            || Ok((commands::keyro_version()?, commands::get_config()?)),
            move |result| match result {
                Ok((version, configuration)) => {
                    let disabled = configuration
                        .get("disabled")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false);
                    toggle_btn.set_label(if disabled {
                        "Enable Keyro"
                    } else {
                        "Disable Keyro"
                    });
                    status.set_text(&format!("{version} connected."));
                }
                Err(error) => {
                    toggle_btn.set_label("Keyro unavailable");
                    toggle_btn.set_sensitive(false);
                    status.set_text(&format!("Keyro configuration unavailable: {error}"));
                }
            },
        );
    }

    fn refresh_users(this: &Rc<RefCell<Self>>) {
        let (list, status) = {
            let state = this.borrow();
            (state.user_list.clone(), state.status.clone())
        };

        while let Some(child) = list.first_child() {
            list.remove(&child);
        }
        status.set_text("Loading enrolled users…");

        run_background(commands::list_users, move |result| match result {
            Ok(users) => {
                for user in &users {
                    let row = ListBoxRow::new();
                    let label = Label::new(Some(user));
                    label.set_halign(gtk4::Align::Start);
                    label.set_margin_top(8);
                    label.set_margin_bottom(8);
                    label.set_margin_start(10);
                    label.set_margin_end(10);
                    row.set_child(Some(&label));
                    list.append(&row);
                }

                let message = if users.is_empty() {
                    "No face models are enrolled yet.".to_string()
                } else {
                    format!("{} enrolled user(s).", users.len())
                };
                status.set_text(&message);
            }
            Err(error) => {
                status.set_text(&format!("Could not load enrolled users: {error}"));
            }
        });
    }

    fn show_configuration(parent: &Window, configuration: &serde_json::Value) {
        let window = Window::builder()
            .title("Keyro configuration")
            .transient_for(parent)
            .modal(true)
            .default_width(560)
            .default_height(520)
            .build();

        let content = Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(8)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        window.set_child(Some(&content));

        let description = Label::new(Some("Current configuration read from the Keyro backend."));
        description.set_halign(gtk4::Align::Start);
        content.append(&description);

        let scroll = ScrolledWindow::new();
        scroll.set_hexpand(true);
        scroll.set_vexpand(true);
        let text_view = gtk4::TextView::new();
        text_view.set_editable(false);
        text_view.set_cursor_visible(false);
        text_view.set_monospace(true);
        text_view.buffer().set_text(
            &serde_json::to_string_pretty(configuration)
                .unwrap_or_else(|_| configuration.to_string()),
        );
        scroll.set_child(Some(&text_view));
        content.append(&scroll);

        let close_btn = Button::with_label("Close");
        close_btn.set_halign(gtk4::Align::End);
        let window_for_close = window.clone();
        close_btn.connect_clicked(move |_| window_for_close.close());
        content.append(&close_btn);

        window.present();
    }
}
