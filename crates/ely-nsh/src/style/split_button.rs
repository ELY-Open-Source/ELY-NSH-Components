//! SplitButton: a main action and, beside it, a chevron that opens a menu of related actions.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    button::metrics,
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_SANS, LABEL_TRACKING, LINE, RADIUS, Size, WEIGHT_LABEL, focus_inset},
};
use crate::copy;
use crate::headless::motion::QUICK_MS;

/// The look of a [`SplitButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SplitButtonVariant {
    /// A hairline frame; a hairline splits the two halves.
    #[default]
    Default,
    /// Filled with the accent.
    Primary,
}

/// The props of [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitButtonProps {
    /// The main action's text, uppercased; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SplitButtonVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses on either half; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The menu's items (`MenuItem`s).
    pub children: Prop<Children>,
}

/// The events of a [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitButtonEvent {
    /// The main half was pressed.
    Press,
}

fn colors(variant: SplitButtonVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    let t = theme();
    match variant {
        SplitButtonVariant::Default => (t.background, t.foreground, t.border),
        SplitButtonVariant::Primary => (t.primary, t.primary_foreground, t.primary_foreground),
    }
}

/// A main action with a menu: the chevron opens it as a popup on desktops and a sheet on phones.
#[component]
pub fn SplitButton(props: SplitButtonProps, cx: Scope<SplitButtonEvent>) -> impl IntoElement {
    let variant = move || props.variant.get();
    let metric = move || metrics(props.size.get());
    let half = move || {
        nsh_base::button()
            .disabled(props.disabled)
            .items_center()
            .justify_center()
            .h(move || px(metric().0))
            .bg(move || colors(variant()).0)
            .transition_all()
            .duration(QUICK_MS)
            .hover(move |s| focus_inset(s, colors(variant()).1))
            .focus(move |s| focus_inset(s, colors(variant()).1))
            .active(|s| s.translate_y(px(1.0)))
    };
    let main = half()
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(SplitButtonEvent::Press))
        .px(move || px(metric().1))
        .child(
            text(props.label)
                .font_family(FONT_SANS.family)
                .uppercase()
                .font_weight(WEIGHT_LABEL)
                .text_size(move || px(metric().2))
                .letter_spacing(move || px(metric().2 * LABEL_TRACKING))
                .text_color(move || colors(variant()).1),
        );
    let glyph = move || metric().2 + 4.0;
    let chevron = half()
        .accessibility_label(Some(SharedString::from(copy::MORE)))
        .w(move || px(metric().0))
        .border_l(LINE)
        .border_color(move || colors(variant()).2)
        .child(
            canvas(move || paint(Glyph::ChevronDown, glyph(), resolve(colors(variant()).1)))
                .size(move || px(glyph())),
        );
    let menu = nsh_base::menu()
        .placement(Placement::Bottom)
        .align(Align::End)
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(
            "p-1 border bg-popover border-border rounded-lg",
        )))
        .trigger(touch_target(chevron))
        .child(props.children);
    view()
        .flex_row()
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || colors(variant()).2)
        .overflow_hidden()
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(touch_target(main))
        .child(menu)
}
