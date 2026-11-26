//! GStreamer camera preview with GTK texture updates on the main thread.

use anyhow::{anyhow, Context, Result};
use glib::{ControlFlow, SourceId};
use gstreamer::prelude::*;
use gtk4::gdk::{MemoryFormat, MemoryTexture};
use gtk4::prelude::*;
use gtk4::Picture;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError, TrySendError};
use std::time::Duration;

struct Frame {
    pixels: Vec<u8>,
    width: i32,
    height: i32,
    stride: usize,
}

pub struct CameraPreview {
    pipeline: gstreamer::Pipeline,
    picture: Picture,
    frame_source: Option<SourceId>,
}

impl CameraPreview {
    pub fn new(device: &str) -> Result<Self> {
        gstreamer::init().context("Failed to initialize GStreamer")?;

        let picture = Picture::new();
        picture.set_halign(gtk4::Align::Center);
        picture.set_valign(gtk4::Align::Center);
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk4::ContentFit::Contain);
        picture.set_width_request(640);
        picture.set_height_request(480);

        let escaped_device = device.replace('\\', "\\\\").replace('"', "\\\"");
        let description = format!(
            "v4l2src device=\"{escaped_device}\" ! \
             videoconvert ! video/x-raw,format=RGB,width=640,height=480,framerate=30/1 ! \
             appsink name=keyro_sink max-buffers=1 drop=true sync=false"
        );

        let element = gstreamer::parse::launch(&description)
            .with_context(|| format!("Could not create camera pipeline for {device}"))?;
        let pipeline = element
            .downcast::<gstreamer::Pipeline>()
            .map_err(|_| anyhow!("GStreamer did not create a camera pipeline"))?;

        let sink = pipeline
            .by_name("keyro_sink")
            .ok_or_else(|| anyhow!("Camera pipeline has no appsink"))?;
        let appsink = sink
            .downcast::<gstreamer_app::AppSink>()
            .map_err(|_| anyhow!("Camera appsink has an unexpected type"))?;

        let (sender, receiver) = sync_channel::<Frame>(1);
        appsink.set_callbacks(
            gstreamer_app::AppSinkCallbacks::builder()
                .new_sample(move |sink| Self::receive_frame(sink, &sender))
                .build(),
        );

        pipeline
            .set_state(gstreamer::State::Playing)
            .context("Could not start the camera pipeline")?;

        let frame_source = Self::install_frame_pump(picture.clone(), receiver);

        Ok(Self {
            pipeline,
            picture,
            frame_source: Some(frame_source),
        })
    }

    fn receive_frame(
        sink: &gstreamer_app::AppSink,
        sender: &SyncSender<Frame>,
    ) -> std::result::Result<gstreamer::FlowSuccess, gstreamer::FlowError> {
        let sample = sink.pull_sample().map_err(|_| gstreamer::FlowError::Eos)?;
        let caps = sample.caps().ok_or(gstreamer::FlowError::NotNegotiated)?;
        let structure = caps
            .structure(0)
            .ok_or(gstreamer::FlowError::NotNegotiated)?;
        let width = structure
            .get::<i32>("width")
            .map_err(|_| gstreamer::FlowError::NotNegotiated)?;
        let height = structure
            .get::<i32>("height")
            .map_err(|_| gstreamer::FlowError::NotNegotiated)?;
        let buffer = sample.buffer().ok_or(gstreamer::FlowError::Error)?;
        let mapped = buffer
            .map_readable()
            .map_err(|_| gstreamer::FlowError::Error)?;

        let stride = width as usize * 3;
        let required = stride.saturating_mul(height as usize);
        if width <= 0 || height <= 0 || mapped.as_slice().len() < required {
            return Err(gstreamer::FlowError::Error);
        }

        let frame = Frame {
            pixels: mapped.as_slice()[..required].to_vec(),
            width,
            height,
            stride,
        };

        match sender.try_send(frame) {
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => return Err(gstreamer::FlowError::Flushing),
        }

        Ok(gstreamer::FlowSuccess::Ok)
    }

    fn install_frame_pump(picture: Picture, receiver: Receiver<Frame>) -> SourceId {
        glib::timeout_add_local(Duration::from_millis(33), move || {
            let mut latest = None;
            loop {
                match receiver.try_recv() {
                    Ok(frame) => latest = Some(frame),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return ControlFlow::Break,
                }
            }

            if let Some(frame) = latest {
                let bytes = glib::Bytes::from_owned(frame.pixels);
                let texture = MemoryTexture::new(
                    frame.width,
                    frame.height,
                    MemoryFormat::R8g8b8,
                    &bytes,
                    frame.stride,
                );
                picture.set_paintable(Some(&texture));
            }

            ControlFlow::Continue
        })
    }

    pub fn widget(&self) -> &Picture {
        &self.picture
    }
}

impl Drop for CameraPreview {
    fn drop(&mut self) {
        if let Some(source) = self.frame_source.take() {
            source.remove();
        }
        let _ = self.pipeline.set_state(gstreamer::State::Null);
    }
}
