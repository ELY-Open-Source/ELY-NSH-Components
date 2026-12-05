//! ValidationSummary: the count of fields with errors, then each error as a line the user can press to reach its field.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    form_field::led,
    tokens::{RADIUS, SPACE_SMALL, Size},
    typography::{body, title},
};
use crate::headless::motion::QUICK_MS;
use crate::{copy, style::tokens::focus_ring};

/// The props of [`ValidationSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ValidationSummaryProps {
    /// One message per field with an error; none shows nothing.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// The gap between the lines.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`ValidationSummary`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValidationSummaryEvent {
    /// An error was pressed: its index, so the app can move focus to its field.
    #[args(index)]
    Select(u32),
}

/// `form.summary` with the count in it.
fn heading(count: usize) -> SharedString {
    copy::FORM_SUMMARY.replace("{n}", &count.to_string()).into()
}

fn gap(size: Size) -> Points {
    match size {
        Size::Small => px(4.0),
        Size::Default => px(8.0),
        Size::Large => SPACE_SMALL,
    }
}

/// An alert screen readers hear as it shows; each error is a button.
#[component]
pub fn ValidationSummary(
    props: ValidationSummaryProps,
    cx: Scope<ValidationSummaryEvent>,
) -> impl IntoElement {
    let count = move || props.errors.with(Vec::len);
    let line = move |item: ReadSignal<(usize, SharedString)>, _: ReadSignal<usize>| {
        let message = move || item.with(|i| i.1.clone());
        nsh_base::button()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .min_h(px(super::adapt::touch_height(20.0)))
            .accessibility_label(move || Some(message()))
            .px(px(8.0))
            .rounded(RADIUS)
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .on_press(move || {
                cx.emit(ValidationSummaryEvent::Select(
                    item.with_untracked(|i| i.0) as u32
                ))
            })
            .child(led())
            .child(
                body(message)
                    .text_color(move || theme().foreground)
                    .underline(),
            )
    };
    when(
        move || count() > 0,
        move || {
            view()
                .flex_col()
                .gap(move || gap(props.size.get()))
                .child(title(move || heading(count())).role(AccessibilityRole::Alert))
                .child(each(
                    move || {
                        props
                            .errors
                            .get()
                            .into_iter()
                            .enumerate()
                            .collect::<Vec<_>>()
                    },
                    |item| item.0,
                    line,
                ))
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heading_counts_the_errors() {
        assert_eq!(heading(2), "Fields with errors: 2");
    }
}
