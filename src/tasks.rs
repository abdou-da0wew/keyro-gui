//! Small helper for running blocking CLI work without freezing GTK.

use anyhow::{anyhow, Result};
use glib::ControlFlow;
use std::sync::mpsc;
use std::time::Duration;

pub fn run_background<T, F, C>(work: F, complete: C)
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
    C: FnOnce(Result<T>) + 'static,
{
    let (sender, receiver) = mpsc::channel();

    std::thread::Builder::new()
        .name("keyro-gui-worker".to_string())
        .spawn(move || {
            let _ = sender.send(work());
        })
        .expect("failed to create Keyro worker thread");

    let mut complete = Some(complete);
    glib::timeout_add_local(Duration::from_millis(60), move || {
        match receiver.try_recv() {
            Ok(result) => {
                if let Some(callback) = complete.take() {
                    callback(result);
                }
                ControlFlow::Break
            }
            Err(mpsc::TryRecvError::Empty) => ControlFlow::Continue,
            Err(mpsc::TryRecvError::Disconnected) => {
                if let Some(callback) = complete.take() {
                    callback(Err(anyhow!(
                        "Keyro worker exited without returning a result"
                    )));
                }
                ControlFlow::Break
            }
        }
    });
}
