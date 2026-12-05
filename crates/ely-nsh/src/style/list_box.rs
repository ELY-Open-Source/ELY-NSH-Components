//! ListBox: one choice from a list that stays in view, scrolling past a set height.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    tokens::{FONT_MONO, FONT_SANS, LINE, SPACE_SMALL, Size, WEIGHT_BODY, focus_ring},
    typography::label,
};
use crate::headless::motion::QUICK_MS;

/// The look of a [`ListBox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ListBoxVariant {
    /// A 2px accent rule at the start of the chosen row.
    #[default]
    Default,
    /// A two-digit monospace index before each row; the chosen index in the accent.
    Numbered,
}

/// The props of [`ListBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListBoxProps {
    /// The name above it, uppercased; also what screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The rows, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The chosen row; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ListBoxVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`ListBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListBoxEvent {
    /// Another row was chosen (a press, or an arrow key moving to it).
    Change(SharedString),
}

/// Rows shown before the list scrolls.
const ROWS: f32 = 6.0;

/// Row height and text size per step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (28.0, 12.0),
        Size::Default => (36.0, 14.0),
        Size::Large => (44.0, 16.0),
    }
}

/// The index shown by the numbered look: two digits from 01.
pub(crate) fn ordinal(index: usize) -> String {
    format!("{:02}", index + 1)
}

/// One keyboard stop; the arrows move and choose, as NSH's radio group does.
#[component]
pub fn ListBox(props: ListBoxProps, cx: Scope<ListBoxEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let numbered = move || props.variant.get() == ListBoxVariant::Numbered;
    let metric = move || metrics(props.size.get());
    let row = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let chosen = move || props.value.get() == item.get();
        let face = nsh_base::radio()
            .checked(chosen)
            .disabled(props.disabled)
            .accessibility_label(move || Some(item.get()))
            .on_change(move |_: &bool| cx.emit(ListBoxEvent::Change(item.get_untracked())))
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .h(move || px(metric().0))
            .px(px(12.0))
            .border_l(px(2.0))
            .border_color(move || {
                if chosen() {
                    theme().primary
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .bg(move || {
                if chosen() {
                    theme().muted
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(if numbered() {
                Some(
                    text(move || ordinal(index.get()))
                        .font_family(FONT_MONO.family)
                        .text_size(move || px(metric().1 - 2.0))
                        .text_color(move || {
                            if chosen() {
                                theme().foreground
                            } else {
                                theme().muted_foreground
                            }
                        }),
                )
            } else {
                None
            })
            .child(
                text(move || item.get())
                    .font_family(FONT_SANS.family)
                    .font_weight(WEIGHT_BODY)
                    .text_size(move || px(metric().1))
                    .text_color(move || {
                        if chosen() {
                            theme().foreground
                        } else {
                            theme().muted_foreground
                        }
                    }),
            );
        touch_target(face)
    };
    let rows = nsh_base::radio_group().flex_col().child(each(
        move || props.options.get(),
        |o| o.clone(),
        row,
    ));
    let list = scroll()
        .max_h(move || px(metric().0 * ROWS))
        .border_t(LINE)
        .border_b(LINE)
        .border_color(move || theme().border)
        .child(rows);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(label(props.label))
        .child(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_count_from_one_in_two_digits() {
        assert_eq!(ordinal(0), "01");
        assert_eq!(ordinal(11), "12");
    }
}
