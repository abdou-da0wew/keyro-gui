//! Multi-pose enrollment window backed by the Keyro CLI.

use crate::commands;
use crate::tasks::run_background;
use gtk4::prelude::*;
use gtk4::{Box, Button, Entry, Label, Window};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{SystemTime, UNIX_EPOCH};

const POSES: &[(&str, &str)] = &[
    ("front", "Look straight at the camera"),
    ("left", "Turn your head slightly left"),
    ("right", "Turn your head slightly right"),
    ("up", "Tilt your head slightly up"),
    ("down", "Tilt your head slightly down"),
    ("glasses", "Put on glasses, if you wear them"),
    ("dim", "Dim the lights"),
    ("bright", "Turn on more light"),
];

pub struct EnrollWizard {
    window: Window,
    entry: Entry,
    status: Label,
    pose_label: Label,
    capture_btn: Button,
    enroll_btn: Button,
    cancel_btn: Button,
    pose_buttons: Vec<Button>,
    current_pose: usize,
    temp_dir: Option<PathBuf>,
    busy: bool,
    on_complete: Option<std::boxed::Box<dyn Fn(String)>>,
    on_close: Option<std::boxed::Box<dyn Fn()>>,
}

impl EnrollWizard {
    pub fn new(
        parent: &Window,
        on_complete: impl Fn(String) + 'static,
        on_close: impl Fn() + 'static,
    ) -> Rc<RefCell<Self>> {
        let window = Window::builder()
            .title("Enroll a face")
            .modal(true)
            .transient_for(parent)
            .default_width(620)
            .default_height(560)
            .build();

        let content = Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(10)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(18)
            .margin_end(18)
            .build();
        window.set_child(Some(&content));

        let intro = Label::new(Some(
            "Create a local face model. Capture each pose in order, keeping only one face in the camera frame.",
        ));
        intro.set_wrap(true);
        intro.set_halign(gtk4::Align::Start);
        content.append(&intro);

        let user_label = Label::new(Some("Linux username"));
        user_label.set_halign(gtk4::Align::Start);
        content.append(&user_label);

        let entry = Entry::builder()
            .placeholder_text("e.g. abdou")
            .hexpand(true)
            .build();
        content.append(&entry);

        let pose_label = Label::new(Some(&format!("Pose 1 of {}: {}", POSES.len(), POSES[0].1)));
        pose_label.set_wrap(true);
        pose_label.add_css_class("title-3");
        pose_label.set_margin_top(8);
        content.append(&pose_label);

        let pose_box = Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(5)
            .build();
        content.append(&pose_box);

        let mut pose_buttons = Vec::with_capacity(POSES.len());
        for (pose_id, description) in POSES {
            let button = Button::with_label(&format!("{pose_id}: {description}"));
            button.set_halign(gtk4::Align::Fill);
            button.set_sensitive(false);
            pose_box.append(&button);
            pose_buttons.push(button);
        }

        let capture_btn = Button::with_label("Capture current pose");
        capture_btn.add_css_class("suggested-action");
        capture_btn.set_sensitive(false);
        capture_btn.set_margin_top(8);
        content.append(&capture_btn);

        let enroll_btn = Button::with_label("Train and save face model");
        enroll_btn.set_sensitive(false);
        content.append(&enroll_btn);

        let status = Label::new(Some("Enter a username to begin."));
        status.set_wrap(true);
        status.set_halign(gtk4::Align::Start);
        content.append(&status);

        let footer = Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(8)
            .halign(gtk4::Align::End)
            .build();
        let cancel_btn = Button::with_label("Cancel");
        footer.append(&cancel_btn);
        content.append(&footer);

        let wizard = Rc::new(RefCell::new(Self {
            window: window.clone(),
            entry: entry.clone(),
            status: status.clone(),
            pose_label: pose_label.clone(),
            capture_btn: capture_btn.clone(),
            enroll_btn: enroll_btn.clone(),
            cancel_btn: cancel_btn.clone(),
            pose_buttons,
            current_pose: 0,
            temp_dir: None,
            busy: false,
            on_complete: Some(std::boxed::Box::new(on_complete)),
            on_close: Some(std::boxed::Box::new(on_close)),
        }));

        let weak: Weak<RefCell<Self>> = Rc::downgrade(&wizard);
        entry.connect_changed(move |entry| {
            if let Some(wizard) = weak.upgrade() {
                let state = wizard.borrow();
                state
                    .capture_btn
                    .set_sensitive(!state.busy && Self::valid_username(entry.text().trim()));
            }
        });

        let weak = Rc::downgrade(&wizard);
        capture_btn.connect_clicked(move |_| {
            Self::capture_next(&weak);
        });

        let weak = Rc::downgrade(&wizard);
        enroll_btn.connect_clicked(move |_| {
            Self::finish_enrollment(&weak);
        });

        let window_for_cancel = window.clone();
        cancel_btn.connect_clicked(move |_| window_for_cancel.close());

        let weak = Rc::downgrade(&wizard);
        window.connect_close_request(move |_| {
            if let Some(wizard) = weak.upgrade() {
                let mut state = wizard.borrow_mut();
                if state.busy {
                    state.status.set_text(
                        "A Keyro operation is still running. Please wait for it to finish.",
                    );
                    return gtk4::glib::Propagation::Stop;
                }

                state.remove_temp_dir();
                if let Some(on_close) = state.on_close.take() {
                    on_close();
                }
            }
            gtk4::glib::Propagation::Proceed
        });

        wizard
    }

    pub fn present(&self) {
        self.window.present();
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }

    pub fn close(&self) {
        let window = self.window.clone();
        gtk4::glib::idle_add_local_once(move || window.close());
    }

    fn valid_username(user: &str) -> bool {
        !user.is_empty()
            && user.len() <= 32
            && user != "."
            && user != ".."
            && user
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "._-".contains(character))
            && !user.starts_with('-')
    }

    fn create_temp_dir(user: &str) -> anyhow::Result<PathBuf> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "keyro-enroll-{}-{}-{}",
            user,
            std::process::id(),
            timestamp
        ));
        std::fs::create_dir(&directory)?;
        Ok(directory)
    }

    fn capture_next(weak: &Weak<RefCell<Self>>) {
        let Some(wizard) = weak.upgrade() else {
            return;
        };

        let (output, pose_id, index) = {
            let mut state = wizard.borrow_mut();
            if state.busy || state.current_pose >= POSES.len() {
                return;
            }

            let user = state.entry.text().trim().to_string();
            if !Self::valid_username(&user) {
                state.status.set_text(
                    "Use 1–32 letters, numbers, dots, underscores or hyphens for the username.",
                );
                return;
            }

            if state.temp_dir.is_none() {
                match Self::create_temp_dir(&user) {
                    Ok(directory) => state.temp_dir = Some(directory),
                    Err(error) => {
                        state
                            .status
                            .set_text(&format!("Could not create a temporary folder: {error}"));
                        return;
                    }
                }
            }

            let index = state.current_pose;
            let pose_id = POSES[index].0.to_string();
            let output = state
                .temp_dir
                .as_ref()
                .expect("temporary directory was created")
                .join(format!("{pose_id}.png"));

            state.busy = true;
            state.capture_btn.set_sensitive(false);
            state.enroll_btn.set_sensitive(false);
            state.cancel_btn.set_sensitive(false);
            state.pose_label.set_text(&format!(
                "Capturing {} ({}/{})…",
                POSES[index].1,
                index + 1,
                POSES.len()
            ));
            state
                .status
                .set_text("Keep still while Keyro captures and detects your face.");

            (output, pose_id, index)
        };

        let output_arg = output.to_string_lossy().into_owned();
        let weak_done = weak.clone();
        run_background(
            move || commands::capture_frame(&output_arg),
            move |result| {
                let Some(wizard) = weak_done.upgrade() else {
                    return;
                };
                let mut state = wizard.borrow_mut();
                state.busy = false;
                state
                    .capture_btn
                    .set_sensitive(Self::valid_username(state.entry.text().trim()));
                state.cancel_btn.set_sensitive(true);

                match result {
                    Ok(()) => {
                        if let Some(button) = state.pose_buttons.get(index) {
                            button.add_css_class("success");
                            button.set_sensitive(true);
                        }

                        state.current_pose += 1;
                        state.status.set_text(&format!(
                            "Captured the {pose_id} pose ({}/{}).",
                            state.current_pose,
                            POSES.len()
                        ));

                        if state.current_pose < POSES.len() {
                            let (next_id, next_description) = POSES[state.current_pose];
                            state.pose_label.set_text(&format!(
                                "Pose {} of {}: {}",
                                state.current_pose + 1,
                                POSES.len(),
                                next_description
                            ));
                            if let Some(button) = state.pose_buttons.get(state.current_pose) {
                                button.add_css_class("suggested-action");
                            }
                            state
                                .capture_btn
                                .set_label(&format!("Capture {next_id} pose"));
                        } else {
                            state
                                .pose_label
                                .set_text("All poses captured. Train the face model to finish.");
                            state.capture_btn.set_sensitive(false);
                            state.enroll_btn.set_sensitive(true);
                            state
                                .status
                                .set_text("All eight captures are ready for enrollment.");
                        }
                    }
                    Err(error) => {
                        state.pose_label.set_text(&format!(
                            "Pose {} of {}: {}",
                            index + 1,
                            POSES.len(),
                            POSES[index].1
                        ));
                        state.status.set_text(&format!("Capture failed: {error}"));
                    }
                }
            },
        );
    }

    fn finish_enrollment(weak: &Weak<RefCell<Self>>) {
        let Some(wizard) = weak.upgrade() else {
            return;
        };

        let (user, directory) = {
            let mut state = wizard.borrow_mut();
            if state.busy {
                return;
            }

            let user = state.entry.text().trim().to_string();
            if !Self::valid_username(&user) {
                state.status.set_text("Enter a valid Linux username first.");
                return;
            }

            if state.current_pose != POSES.len() {
                state
                    .status
                    .set_text("Capture all poses before training the model.");
                return;
            }

            let Some(directory) = state.temp_dir.clone() else {
                state.status.set_text("No face captures are available.");
                return;
            };

            state.busy = true;
            state.capture_btn.set_sensitive(false);
            state.enroll_btn.set_sensitive(false);
            state.cancel_btn.set_sensitive(false);
            state.status.set_text("Training the face model…");
            (user, directory)
        };

        let directory_arg = directory.to_string_lossy().into_owned();
        let weak_done = weak.clone();
        run_background(
            move || commands::enroll_dir(&user, &directory_arg),
            move |result| {
                let Some(wizard) = weak_done.upgrade() else {
                    return;
                };
                let mut state = wizard.borrow_mut();
                state.busy = false;
                state.cancel_btn.set_sensitive(true);

                match result {
                    Ok(()) => {
                        state.status.set_text("Face model enrolled successfully.");
                        state.remove_temp_dir();
                        if let Some(on_complete) = state.on_complete.take() {
                            on_complete(state.entry.text().trim().to_string());
                        }
                        state.close();
                    }
                    Err(error) => {
                        state
                            .status
                            .set_text(&format!("Enrollment failed: {error}"));
                        state.enroll_btn.set_sensitive(true);
                    }
                }
            },
        );
    }

    fn remove_temp_dir(&mut self) {
        if let Some(directory) = self.temp_dir.take() {
            let _ = std::fs::remove_dir_all(directory);
        }
    }
}

impl Drop for EnrollWizard {
    fn drop(&mut self) {
        self.remove_temp_dir();
    }
}

#[cfg(test)]
mod tests {
    use super::EnrollWizard;

    #[test]
    fn accepts_normal_linux_usernames() {
        assert!(EnrollWizard::valid_username("abdou"));
        assert!(EnrollWizard::valid_username("abdou_da0wew"));
        assert!(EnrollWizard::valid_username("user-01"));
    }

    #[test]
    fn rejects_empty_or_unsafe_usernames() {
        assert!(!EnrollWizard::valid_username(""));
        assert!(!EnrollWizard::valid_username("../root"));
        assert!(!EnrollWizard::valid_username("user/name"));
        assert!(!EnrollWizard::valid_username("-option"));
        assert!(!EnrollWizard::valid_username("two words"));
        assert!(!EnrollWizard::valid_username(".."));
    }

    #[test]
    fn enforces_linux_username_length_limit() {
        assert!(EnrollWizard::valid_username(&"a".repeat(32)));
        assert!(!EnrollWizard::valid_username(&"a".repeat(33)));
    }
}
