//! FormField: a label over any control, an accent LED for a required one, and its hint or error below.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    tokens::{LINE, RADIUS, SPACE_SMALL, Size},
    typography::{body, label},
};
use crate::copy;

/// The props of [`FormField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormFieldProps {
    /// The uppercase label above the control.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// A line under the control while there is no error.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The error under the control; it replaces the hint.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The field must be filled: an accent LED beside the label.
    #[prop(default)]
    pub required: Prop<bool>,
    /// The gap between the parts: 8, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The control.
    pub children: Prop<Children>,
}

/// A square LED, lit in the accent: a required field or an error.
pub(crate) fn led() -> View {
    view()
        .flex_none()
        .w(px(6.0))
        .h(px(6.0))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().foreground)
        .bg(move || theme().primary)
}

/// An error line: the LED, then the message in the foreground; screen readers hear it as it shows.
pub(crate) fn error_line(message: impl IntoReactive<SharedString>) -> View {
    let message = message.into_reactive();
    view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .role(AccessibilityRole::Alert)
        .label(message.clone())
        .child(led())
        .child(body(message).text_color(move || theme().foreground))
}

fn gap(size: Size) -> Points {
    match size {
        Size::Small => px(8.0),
        Size::Default => SPACE_SMALL,
        Size::Large => px(16.0),
    }
}

/// What screen readers hear for the group.
fn spoken(label: &str, required: bool) -> SharedString {
    if required {
        format!("{label}, {}", copy::FORM_REQUIRED).into()
    } else {
        label.to_owned().into()
    }
}

/// The label of the enclosing [`FormField`]: a field inside with no label of its own takes it as its spoken name.
#[derive(Clone, Copy)]
pub(crate) struct FieldName(pub(crate) Prop<SharedString>);

/// A control's spoken name: its own label, or the enclosing field's when it has none.
pub(crate) fn named(own: Prop<SharedString>) -> impl Fn() -> SharedString + Copy + 'static {
    let enclosing = use_context::<FieldName>();
    move || {
        let mine = own.get();
        match enclosing {
            Some(FieldName(name)) if mine.is_empty() => name.get(),
            _ => mine,
        }
    }
}

/// A named group: label, control, then the error or the hint.
#[component]
pub fn FormField(props: FormFieldProps) -> impl IntoElement {
    provide_context(FieldName(props.label));
    let failed = move || !props.error.get().is_empty();
    view()
        .flex_col()
        .gap(move || gap(props.size.get()))
        .role(AccessibilityRole::Group)
        .label(move || spoken(&props.label.get(), props.required.get()))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(label(props.label))
                .child(when(move || props.required.get(), led)),
        )
        .child(props.children)
        .child(when(failed, move || error_line(props.error)))
        .child(when(
            move || !failed() && !props.hint.get().is_empty(),
            move || body(props.hint),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_required_field_says_so() {
        assert_eq!(spoken("Track name", true), "Track name, Required");
        assert_eq!(spoken("Track name", false), "Track name");
    }
}
