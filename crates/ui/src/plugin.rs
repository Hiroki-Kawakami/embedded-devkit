/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;

use devkit::device::display::Display;
use devkit::executor::{block_on, timeout};
use devkit::sync::Signal;
use devkit::time::Duration;
use devkit_gfx::Rotation;
use devkit_nvs::{Key, Namespace, Nvs, Value};

use crate::app::Input;
use crate::theme::ColorMode;

const SAVE_DELAY: Duration = Duration::from_secs(5);
const KEY_COLOR_MODE: Key<u8> = Key::new("color_mode");

/// What plugins hear about, on the UI thread.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UiEvent {
    Rotated(Rotation),
    ColorMode(ColorMode),
}

/// Adds to what an app does, without it knowing the type. Listed in
/// `AppConfig::plugins`; a type that has more to offer stays with the app as a
/// clone of a shared handle.
pub trait Plugin {
    /// Before anything is drawn, to set how the UI starts.
    fn init(&mut self, _init: &mut PluginInit<'_>) {}

    /// Once the app exists, to register callbacks.
    fn start(&mut self, _context: &PluginContext) {}

    /// Blocks the UI, so what takes long belongs elsewhere.
    fn on_event(&mut self, _event: UiEvent, _context: &PluginContext) {}
}

pub struct PluginInit<'a> {
    pub(crate) store: &'a Store,
    pub(crate) rotation: Rotation,
    pub(crate) color_mode: ColorMode,
}

impl PluginInit<'_> {
    pub fn store(&self) -> &Store {
        self.store
    }

    pub fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
    }

    pub fn set_color_mode(&mut self, mode: ColorMode) {
        self.color_mode = mode;
    }
}

pub struct PluginContext {
    pub(crate) store: Store,
    pub(crate) input: Input,
    pub(crate) display: Display,
}

impl PluginContext {
    /// The one that shows the UI.
    pub fn display(&self) -> &Display {
        &self.display
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn input(&self) -> &Input {
        &self.input
    }
}

struct Inner {
    namespace: Option<Namespace>,
    changed: Signal<()>,
}

/// Small settings in one NVS namespace, kept only in memory where there is no
/// partition for them. Writes wait for a quiet moment, as flash stops the
/// cores, and are lost if power goes first.
#[derive(Clone)]
pub struct Store(Arc<Inner>);

impl Store {
    pub(crate) async fn open(partition: Option<&str>, namespace: &str) -> Self {
        let nvs = match partition {
            Some(name) => Nvs::open(name).await,
            None => Nvs::open_first().await,
        };
        let namespace = match nvs.and_then(|nvs| nvs.namespace(namespace)) {
            Ok(namespace) => Some(namespace),
            Err(devkit_nvs::Error::NoPartition) if partition.is_none() => None,
            Err(err) => {
                devkit::error!("ui: settings are not kept: {err:?}");
                None
            }
        };
        Self(Arc::new(Inner { namespace, changed: Signal::new() }))
    }

    /// `None` when the key was never written.
    pub fn get<T: Value>(&self, key: Key<T>) -> Option<T> {
        let value = block_on(self.0.namespace.as_ref()?.get(key));
        value.inspect_err(|err| devkit::error!("ui: setting {}: {err:?}", key.name())).ok().flatten()
    }

    pub fn set<T: Value>(&self, key: Key<T>, value: &T) {
        if let Some(namespace) = &self.0.namespace {
            namespace.set(key, value);
            self.0.changed.signal(());
        }
    }

    /// Writes what is set, for good.
    pub(crate) async fn save(&self) {
        let Some(namespace) = &self.0.namespace else { return };
        loop {
            self.0.changed.wait_async().await;
            while timeout(SAVE_DELAY, self.0.changed.wait_async()).await.is_ok() {}
            if let Err(err) = namespace.commit().await {
                devkit::error!("ui: settings: {err:?}");
            }
        }
    }
}

/// Keeps the color mode across restarts, whatever sets it.
#[derive(Clone, Copy, Default)]
pub struct SavedColorMode;

impl SavedColorMode {
    pub const fn new() -> Self {
        Self
    }
}

impl Plugin for SavedColorMode {
    fn init(&mut self, init: &mut PluginInit<'_>) {
        if init.store().get(KEY_COLOR_MODE) == Some(1) {
            init.set_color_mode(ColorMode::Dark);
        }
    }

    fn on_event(&mut self, event: UiEvent, context: &PluginContext) {
        if let UiEvent::ColorMode(mode) = event {
            context.store().set(KEY_COLOR_MODE, &u8::from(mode == ColorMode::Dark));
        }
    }
}
