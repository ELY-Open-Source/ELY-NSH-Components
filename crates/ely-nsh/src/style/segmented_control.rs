//! SegmentedControl: one of a few short options, joined in a single hairline row.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_target,
    button::metrics,
    form_field::named,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_VALUE, focus_inset},
    typography::label,
};
use crate::headless::motion::QUICK_MS;

/// The look of a [`SegmentedControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SegmentedControlVariant {
    /// The chosen segment filled with the accent.
    #[default]
    Default,
    /// No fill: the chosen segment's text in the accent over a 2px accent rule.
    Underline,
}

/// The props of [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// The name above it, uppercased; also what screen readers call the set.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The segments, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The chosen segment; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SegmentedControlVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlEvent {
    /// Another segment was chosen.
    Change(SharedString),
}

/// One Tab stop; the arrows move between segments and Space or Return chooses (NSH's toggle group).
#[component]
pub fn SegmentedControl(
    props: SegmentedControlProps,
    cx: Scope<SegmentedControlEvent>,
) -> impl IntoElement {
    let spoken = named(props.label);
    let filled = move || props.variant.get() == SegmentedControlVariant::Default;
    let metric = move || metrics(props.size.get());
    let segment = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let chosen = move || props.value.get() == item.get();
        let face = nsh_base::toggle()
            .pressed(chosen)
            .accessibility_label(move || Some(item.get()))
            .on_change(move |pressed: &bool| {
                if *pressed {
                    cx.emit(SegmentedControlEvent::Change(item.get_untracked()));
                }
            })
            .flex_1()
            .items_center()
            .justify_center()
            .h(move || px(metric().0))
            // Off desktop the rates and short options keep their text on one line in a 320pt row.
            .px(move || px(if is_desktop() { metric().1 } else { 4.0 }))
            .min_w(px(0.0))
            .border_l(move || if index.get() == 0 { px(0.0) } else { LINE })
            .border_b(move || px(if !filled() && chosen() { 2.0 } else { 0.0 }))
            .border_color(move || {
                if !filled() && chosen() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .bg(move || {
                if filled() && chosen() {
                    theme().primary
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(move |s| {
                if chosen() {
                    s
                } else {
                    s.bg(move || theme().muted)
                }
            })
            .focus(move |s| {
                let ink = if filled() && chosen() {
                    theme().primary_foreground
                } else {
                    theme().foreground
                };
                focus_inset(s, ink)
            })
            .child(
                text(move || item.get())
                    .truncate()
                    .min_w(px(0.0))
                    .font_family(FONT_MONO.family)
                    .font_weight(WEIGHT_VALUE)
                    .text_size(move || px(metric().2))
                    .text_color(move || match (filled(), chosen()) {
                        (true, true) => theme().primary_foreground,
                        (false, true) => theme().primary,
                        _ => theme().muted_foreground,
                    }),
            );
        touch_target(face)
    };
    let row = nsh_base::toggle_group()
        .disabled(props.disabled)
        .flex_row()
        .flex_wrap()
        .border(LINE)
        .border_color(move || theme().border)
        .rounded(RADIUS)
        .overflow_hidden()
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(each(move || props.options.get(), |o| o.clone(), segment));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(label(props.label))
        .child(row)
}
