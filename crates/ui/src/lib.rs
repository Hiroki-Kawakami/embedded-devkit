/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * User interfaces from components, on displays with framebuffers.
 */

#![cfg_attr(not(test), no_std)]
#![feature(associated_type_defaults)]

extern crate alloc;

mod animate;
mod app;
mod bump;
mod canvas;
mod component;
mod copies;
mod element;
mod erased;
mod error;
mod external;
mod gesture;
mod id;
pub mod keyboard;
mod layout;
mod motion;
mod nav;
mod node;
mod orientation;
mod paint;
mod plugin;
mod popover;
mod presence;
mod presenter;
mod progress;
mod rotation;
#[cfg(devkit_console_format = "packet")]
mod settle;
mod style;
mod task;
mod text_buffer;
mod theme;
mod tree;
pub mod widgets;
mod zoom;

#[cfg(test)]
mod tests;

pub use app::{App, AppConfig, Handle, Input, Probe};
pub use canvas::Canvas;
pub use component::{Animation, Child, Component, Cx, Nav, Property, RenderMode, Screen, ScrollEdge, ScrollPosition, ScrollTarget};
pub use devkit_gfx::{Corners, Elide, ImageFormat, Raster, RasterTarget, Rect, Rotation, Sides};
pub use element::{ChildElement, Children, CollectionLayout, Drag, Element, ImageRef, Ui};
pub use error::{Error, Result};
pub use external::{ExternalFrame, ExternalSurface, Policy, TouchPoint};
pub use gesture::{Direction as SwipeDirection, Gesture, Gestures, Phase};
pub use id::Id;
pub use keyboard::KeyRole;
pub use nav::{Overlay, Root, SplitRole};
pub use orientation::AutoRotation;
pub use plugin::{Plugin, PluginContext, PluginInit, SavedColorMode, Store, UiEvent};
pub use popover::{Placement, Popover, PopoverAlign};
pub use presence::{Edge, Presence};
pub use presenter::{Config, FrameBuffers, PresentMode, StripSource, Strips};
pub use rotation::Rotations;
pub use style::{Align, Animated, Bars, Dimension, Direction, Insets, Justify, Part, Prop, Role, ScreenStyle, Shadow, State, StateStyle, Style};
pub use task::{Task, This};
pub use text_buffer::{TextBuffer, TextInput};
pub use theme::{ButtonTheme, CheckboxTheme, ColorMode, ColorRole, DividerTheme, DropdownMenuTheme, DropdownTheme, Fonts, Icon, IconButtonTheme, Icons, KeyboardTheme, Keyboards, ListItemTheme, MenuTheme, ModalTheme, Motion, NavigatorTheme, OverlayTheme, Palette, ProgressBarTheme, ProgressIndicatorTheme, ScrollbarTheme, SegmentedTheme, SliderTheme, SwitchTheme, TableHeaderTheme, TableRowTheme, TableSectionTheme, TableTheme, TextFieldTheme, Theme, ToastTheme, TopBarTheme, Transition, UnitTheme, Widgets};
