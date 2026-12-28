/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the parts of the window look like in common.
 */

use lorius::kit::{Button, TooltipExt, button};
use lorius::*;

pub const HEADER: f32 = 36.0;

pub fn bold(style: TextStyle) -> TextStyle {
    TextStyle { weight: 600, ..style }
}

/// The line at the top of a region.
pub fn header(children: Vec<Element>) -> std::rc::Rc<Flex> {
    let insets = Insets { left: 14.0, right: 8.0, ..Insets::ZERO };
    row([]).children(children).align(Align::Center).gap(6.0).height(HEADER).padding_insets(insets)
}

pub fn title(name: &str, text_style: TextStyle) -> Element {
    text(name).text_style(bold(text_style))
}

/// Without a word, which the tooltip says.
pub fn icon_button(shown: Icon, name: &str) -> std::rc::Rc<Button> {
    button("").quiet().icon(shown).label(name).tooltip(name)
}
