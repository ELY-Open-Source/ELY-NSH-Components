//! RadioGroup: exactly one of a few options, all in view; RadioCard is its framed alias.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    tokens::{
        FONT_MONO, FONT_SANS, LABEL_TRACKING, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_BODY,
        WEIGHT_LABEL, focus_ring,
    },
    typography::label,
};
use crate::{alias, headless::motion::QUICK_MS};

/// The look of a [`RadioGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RadioGroupVariant {
    /// A ring with an accent dot before each option, in a column.
    #[default]
    Default,
    /// Each option a framed cell in a row: its name uppercased, its detail in monospace (RadioCard).
    Card,
}

/// The props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// The name above it, uppercased; also what screen readers call the set.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The options, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// One detail per option, in the same order, shown by the card look.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The chosen option; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<RadioGroupVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Another option was chosen (a press, or an arrow key moving to it).
    Change(SharedString),
}

/// The ring's side and the text size of each step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (12.0, 12.0),
        Size::Default => (16.0, 14.0),
        Size::Large => (20.0, 16.0),
    }
}

/// NSH's radio group takes no name, so the column around it carries it. The set is one keyboard stop: arrows move and choose, as NSH's radio group does.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let card = props.variant.get_untracked() == RadioGroupVariant::Card;
    let metric = move || metrics(props.size.get());
    let option = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let checked = move || props.value.get() == item.get();
        let ring = view()
            .size(move || px(metric().0))
            .rounded(move || px(metric().0 / 2.0))
            .border(LINE)
            .border_color(move || {
                if checked() {
                    theme().primary
                } else {
                    theme().muted_foreground
                }
            })
            .items_center()
            .justify_center()
            .transition_colors()
            .duration(QUICK_MS)
            .child(
                view()
                    .size(move || px(metric().0 / 2.0))
                    .rounded(move || px(metric().0 / 4.0))
                    .bg(move || theme().primary)
                    .opacity(move || if checked() { 1.0_f32 } else { 0.0 })
                    .transition_opacity()
                    .duration(QUICK_MS),
            );
        let name = text(move || item.get())
            .font_family(FONT_SANS.family)
            .text_size(move || px(metric().1))
            .text_color(move || theme().foreground);
        let face = nsh_base::radio()
            .checked(checked)
            .disabled(props.disabled)
            .accessibility_label(move || Some(item.get()))
            .on_change(move |_: &bool| cx.emit(RadioGroupEvent::Change(item.get_untracked())))
            .transition_colors()
            .duration(QUICK_MS)
            .focus(focus_ring);
        let face = touch_target(face);
        if !card {
            return face
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(ring)
                .child(name.font_weight(WEIGHT_BODY));
        }
        let detail = text(move || {
            props
                .details
                .get()
                .get(index.get())
                .cloned()
                .unwrap_or_default()
        })
        .font_family(FONT_MONO.family)
        .text_size(px(12.0))
        .text_color(move || theme().muted_foreground);
        face.flex_col()
            .gap(px(8.0))
            .min_w(px(120.0))
            .p(SPACE_SMALL)
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || {
                if checked() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(ring)
                    .child(
                        name.uppercase()
                            .font_weight(WEIGHT_LABEL)
                            .letter_spacing(move || px(metric().1 * LABEL_TRACKING)),
                    ),
            )
            .child(detail)
    };
    let set = nsh_base::radio_group()
        .gap(if card { px(12.0) } else { SPACE_SMALL })
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(each(move || props.options.get(), |o| o.clone(), option));
    let set = if card {
        set.flex_row().flex_wrap()
    } else {
        set.flex_col()
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(label(props.label))
        .child(set)
}

alias!(
    RadioGroup,
    RadioGroupVariant::Card,
    #[doc = "One of a few options as framed cells, each with a monospace detail."]
    RadioCard
);
