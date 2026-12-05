//! ChipSelect: any number of tags from a set, as wrapping chips that latch.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    tokens::{FONT_SANS, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_BODY, focus_ring},
    typography::label,
};
use crate::headless::motion::QUICK_MS;

/// The look of a [`ChipSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChipSelectVariant {
    /// Hairline chips; a chosen chip's edge and square mark turn the accent.
    #[default]
    Default,
    /// Bare text chips; a chosen chip fills with the muted ground.
    Quiet,
}

/// The props of [`ChipSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipSelectProps {
    /// The name above it, uppercased; also what screen readers call the set.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The chips, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The chosen chips, in the options' order; the app owns them and hears `onChange`.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChipSelectVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`ChipSelect`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChipSelectEvent {
    /// The chosen chips as they would be, in the options' order.
    Change(Vec<SharedString>),
}

/// The chosen set after `item` is pressed, kept in the options' order.
pub(crate) fn flip(
    options: &[SharedString],
    chosen: &[SharedString],
    item: &SharedString,
) -> Vec<SharedString> {
    let on = !chosen.contains(item);
    options
        .iter()
        .filter(|o| if *o == item { on } else { chosen.contains(o) })
        .cloned()
        .collect()
}

/// Chip height, horizontal padding and text size per step.
fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (24.0, 8.0, 11.0),
        Size::Default => (32.0, 12.0, 13.0),
        Size::Large => (40.0, 16.0, 15.0),
    }
}

/// One Tab stop; the arrows move between chips and Space or Return latches one (NSH's toggle group).
#[component]
pub fn ChipSelect(props: ChipSelectProps, cx: Scope<ChipSelectEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let framed = move || props.variant.get() == ChipSelectVariant::Default;
    let metric = move || metrics(props.size.get());
    let chip = move |item: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        let on = move || props.value.get().contains(&item.get());
        let mark = view()
            .size(px(6.0))
            .bg(move || {
                if on() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .transition_colors()
            .duration(QUICK_MS);
        let name = text(move || item.get())
            .font_family(FONT_SANS.family)
            .font_weight(WEIGHT_BODY)
            .text_size(move || px(metric().2))
            .text_color(move || {
                if on() {
                    theme().foreground
                } else {
                    theme().muted_foreground
                }
            });
        let face = nsh_base::toggle()
            .pressed(on)
            .accessibility_label(move || Some(item.get()))
            .on_change(move |_: &bool| {
                let next = flip(
                    &props.options.get_untracked(),
                    &props.value.get_untracked(),
                    &item.get_untracked(),
                );
                cx.emit(ChipSelectEvent::Change(next));
            })
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .h(move || px(metric().0))
            .px(move || px(metric().1))
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || match (framed(), on()) {
                (true, true) => theme().primary,
                (true, false) => theme().border,
                _ => AdaptiveColor::TRANSPARENT,
            })
            .bg(move || {
                if !framed() && on() {
                    theme().muted
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.border_color(move || theme().muted_foreground))
            .focus(focus_ring)
            .child(if framed() { Some(mark) } else { None })
            .child(name);
        touch_target(face)
    };
    let chips = nsh_base::toggle_group()
        .disabled(props.disabled)
        .flex_row()
        .flex_wrap()
        .gap(SPACE_SMALL)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(each(move || props.options.get(), |o| o.clone(), chip));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(label(props.label))
        .child(chips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_flips_one_chip_and_keeps_the_options_order() {
        let options: Vec<SharedString> = ["Dub", "Techno", "House"].map(Into::into).to_vec();
        let chosen: Vec<SharedString> = vec!["House".into()];
        assert_eq!(flip(&options, &chosen, &"Dub".into()), ["Dub", "House"]);
        assert!(flip(&options, &chosen, &"House".into()).is_empty());
    }
}
