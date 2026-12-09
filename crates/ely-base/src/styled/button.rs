//! 0001 Button: `nsh_base::Button`'s behavior in the look of reference image 2.

use nsh_core::prelude::*;

use crate::{
    Size, adaptive::touch_slop, motion::state_transition,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`Button`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonVariant {
    /// Bone fill, ink border (image 2 LEARN MORE).
    #[default]
    Outline,
    /// Ink fill (image 2 CONFIRM ACTION).
    Primary,
    /// Accent fill (image 2 CREATE NEW).
    Accent,
    /// Muted border and text (image 2 CANCEL).
    Quiet,
}

/// The props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// The label, shown upper case.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// The height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray with a dashed border (R7).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Button`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// It was pressed.
    Press,
}

/// The fill, border and text colors of `variant` at rest.
fn colors(variant: ButtonVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    match variant {
        ButtonVariant::Outline => (color::card(), color::border(), color::card_foreground()),
        ButtonVariant::Primary => (color::primary(), color::primary(), color::primary_foreground()),
        ButtonVariant::Accent => (color::accent(), color::accent(), color::accent_foreground()),
        ButtonVariant::Quiet => (color::card(), color::muted_foreground(), color::muted_foreground()),
    }
}

/// The fill and text colors of `variant` while pressed (R6).
fn pressed(variant: ButtonVariant) -> (AdaptiveColor, AdaptiveColor) {
    match variant {
        ButtonVariant::Primary => (color::accent(), color::accent_foreground()),
        _ => (color::primary(), color::primary_foreground()),
    }
}

fn height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => space::S8,
    }
}

/// A press target labeled in upper case mono, in four looks and three sizes.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let label = text::LABEL;
    let width = signal(px(0.0));
    let button = nsh_base::button()
        .disabled(props.disabled)
        .hit_slop(move || touch_slop(nsh_core::Size::new(width.get(), height(props.size.get()))))
        .on_press(move || cx.emit(ButtonEvent::Press))
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || height(props.size.get()))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .bg(move || colors(variant.get()).0)
        .border_color(move || colors(variant.get()).1)
        .text_color(move || colors(variant.get()).2)
        .font_family(label.font)
        .font_weight(FontWeight(label.weight))
        .text_size(label.size)
        .line_height(label.line_height)
        .uppercase()
        .hover(|s| s.bg(move || if variant.get() == ButtonVariant::Outline || variant.get() == ButtonVariant::Quiet { color::muted() } else { colors(variant.get()).0 }))
        .active(|s| s.bg(move || pressed(variant.get()).0).border_color(move || pressed(variant.get()).0).text_color(move || pressed(variant.get()).1))
        .focus(|s| s.border_color(color::ring))
        .disabled_style(|s| s.bg(color::background).border(stroke::HAIRLINE).border_dashed().border_color(color::disabled).text_color(color::disabled))
        .child(
            view()
                .h_full()
                .justify_center()
                .px(move || if props.size.get() == Size::Small { space::S3 } else { space::S4 })
                .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width + stroke::BORDER + stroke::BORDER))
                .child(text(props.label).number_of_lines(1)),
        );
    state_transition(button)
}
