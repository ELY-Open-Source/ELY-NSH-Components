//! ColorPicker: NSH's color area, hue slider and hex field over one `#rrggbb` value.

use nsh_base::{
    ColorChannel, ColorPickerEvent as Picked, ColorSpace, color_area, color_field, color_slider,
    theme,
};
use nsh_core::{element::StyleRefinement, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, TEXT_BODY, focus_ring},
    typography::label,
};
use crate::copy;

/// The props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The color as `#rrggbb`; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// The color moved, as `#rrggbb`.
    Change(SharedString),
    /// A drag or an edit ended, as `#rrggbb`.
    ChangeEnd(SharedString),
}

/// The area's width per step.
fn width(size: Size) -> f32 {
    match size {
        Size::Small => 192.0,
        Size::Default => 240.0,
        Size::Large => 320.0,
    }
}

/// The value as a color; a value that is no color logs and draws black.
fn parsed(value: &str) -> Hsla {
    Hsla::parse_hex(value).unwrap_or_else(|e| {
        log::error!(target: "ely_nsh::color", "{value} is no #rrggbb color: {e:?}");
        Hsla::default()
    })
}

/// `#rrggbbaa` from NSH loses its alpha; the library keeps opaque `#rrggbb`.
fn opaque(formatted: &str) -> SharedString {
    formatted
        .get(..7)
        .unwrap_or(formatted)
        .to_lowercase()
        .into()
}

/// A square thumb, 16 pt, 1 pt ink ring.
fn thumb(s: StyleRefinement) -> StyleRefinement {
    s.size(px(16.0))
        .rounded(px(8.0))
        .border(LINE)
        .border_color(theme().foreground)
}

/// Area, hue and field share one keyboard order; arrows step 1, Shift steps 10 (NSH's keys).
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let w = move || px(width(props.size.get()));
    let picker = nsh_base::color_picker()
        .value(move || Some(parsed(&props.value.get())))
        .disabled(props.disabled)
        .on_change(move |e: &Picked| {
            if let Picked::Change(_, formatted) = e {
                cx.emit(ColorPickerEvent::Change(opaque(formatted)));
            }
        })
        .on_change_end(move |e: &Picked| {
            if let Picked::ChangeEnd(_, formatted) = e {
                cx.emit(ColorPickerEvent::ChangeEnd(opaque(formatted)));
            }
        })
        .flex_col()
        .gap(SPACE_SMALL)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(
            color_area()
                .accessibility_label(move || {
                    Some(format!("{}, {}", spoken(), copy::COLOR_AREA).into())
                })
                .w(w)
                .h(move || px(width(props.size.get()) * 0.625))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .focus(focus_ring)
                .thumb_style(thumb),
        )
        .child(
            color_slider()
                .color_space(ColorSpace::Hsb)
                .channel(ColorChannel::Hue)
                .accessibility_label(move || {
                    Some(format!("{}, {}", spoken(), copy::COLOR_HUE).into())
                })
                .w(w)
                .h(px(touch_height(16.0)))
                .justify_center()
                .focus(focus_ring)
                .track_style(|s| s.h(px(8.0)).rounded(RADIUS))
                .thumb_style(thumb),
        )
        .child(
            color_field()
                .accessibility_label(move || {
                    Some(format!("{}, {}", spoken(), copy::COLOR_HEX).into())
                })
                .w(w)
                .h(px(touch_height(32.0)))
                .px(px(8.0))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().input)
                .font_family(FONT_MONO.family)
                .text_size(TEXT_BODY)
                .text_color(move || theme().foreground)
                .focus(focus_ring),
        );
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(label(props.label))
        .child(picker)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nsh_hex_keeps_six_digits_lowercase() {
        assert_eq!(opaque("#3B82F6FF"), "#3b82f6");
        assert_eq!(opaque("#3b82f6"), "#3b82f6");
    }
}
