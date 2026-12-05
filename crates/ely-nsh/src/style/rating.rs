//! Rating: a score as a row of LED cells lit up to it.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    tokens::{LINE, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The look of a [`Rating`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RatingVariant {
    /// Square LED cells.
    #[default]
    Default,
    /// Wide, flat segments that join into a bar.
    Bar,
}

/// The props of [`Rating`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingProps {
    /// The name above it, uppercased; also what screen readers call the set.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The score, 0 for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many cells.
    #[prop(default = 5)]
    pub count: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RatingVariant>,
    /// Small, default or large cells.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Rating`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingEvent {
    /// Another score was chosen (a press, or an arrow key moving to it).
    Change(u32),
}

/// The side of a cell; a segment is twice as wide and half as tall.
fn side(size: Size) -> f32 {
    match size {
        Size::Small => 8.0,
        Size::Default => 12.0,
        Size::Large => 16.0,
    }
}

/// What screen readers call cell `n`.
fn cell_name(n: u32, count: u32) -> SharedString {
    copy::RATING_CELL
        .replace("{n}", &n.to_string())
        .replace("{count}", &count.to_string())
        .into()
}

/// NSH's radio group makes the cells one keyboard stop: arrows move and choose. Cells up to the score are lit.
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let bar = move || props.variant.get() == RatingVariant::Bar;
    let cell = move |n: ReadSignal<u32>, _: ReadSignal<usize>| {
        let lit = move || n.get() <= props.value.get();
        let led = view()
            .w(move || px(side(props.size.get()) * if bar() { 2.0 } else { 1.0 }))
            .h(move || px(side(props.size.get()) / if bar() { 2.0 } else { 1.0 }))
            .rounded(px(2.0))
            .border(LINE)
            .border_color(move || {
                if lit() {
                    theme().primary
                } else {
                    theme().muted_foreground
                }
            })
            .bg(move || {
                if lit() {
                    theme().primary
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_colors()
            .duration(QUICK_MS);
        let face = nsh_base::radio()
            .checked(move || n.get() == props.value.get())
            .disabled(props.disabled)
            .accessibility_label(move || Some(cell_name(n.get(), props.count.get())))
            .on_change(move |_: &bool| cx.emit(RatingEvent::Change(n.get_untracked())))
            .p(px(4.0))
            .rounded(px(4.0))
            .focus(focus_ring)
            .child(led);
        touch_target(face)
    };
    let set = nsh_base::radio_group()
        .flex_row()
        .items_center()
        .gap(move || px(if bar() { 0.0 } else { 4.0 }))
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(each(
            move || (1..=props.count.get()).collect::<Vec<_>>(),
            |n| *n,
            cell,
        ));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(label(props.label))
        .child(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_named_by_position() {
        let name = cell_name(2, 5);
        assert!(name.contains('2') && name.contains('5'));
    }

    #[test]
    fn cells_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(side(s) % 4.0, 0.0);
        }
    }
}
