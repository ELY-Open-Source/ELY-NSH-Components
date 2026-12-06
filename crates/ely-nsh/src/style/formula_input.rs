//! FormulaInput: a monospace field for a value or an `=` formula; Return submits a formula that parses and otherwise names the character it fails at.

use nsh_core::prelude::*;

use super::{
    form_field::error_line,
    text_field::{TextFieldVariant, text_field},
    tokens::Size,
};
use crate::{copy, headless::formula};

/// The props of [`FormulaInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormulaInputProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No typing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`FormulaInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormulaInputEvent {
    /// The text changed.
    Change(SharedString),
    /// Return was pressed on a value or a formula that parses.
    Submit(SharedString),
}

/// The error for a failure at character `at`.
fn message(at: usize) -> SharedString {
    copy::FORMULA_INVALID
        .replace("{at}", &at.to_string())
        .into()
}

/// The error line shows after a Return on a formula that fails, until the text changes.
#[component]
pub fn FormulaInput(props: FormulaInputProps, cx: Scope<FormulaInputEvent>) -> impl IntoElement {
    let failed = signal(None::<usize>);
    view()
        .flex_col()
        .gap(px(8.0))
        .w_full()
        .child(
            text_field()
                .label(props.label)
                .value(props.value)
                .placeholder(props.placeholder)
                .variant(TextFieldVariant::Code)
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |t: &SharedString| {
                    failed.set(None);
                    cx.emit(FormulaInputEvent::Change(t.clone()));
                })
                .on_submit(move |t: &SharedString| match formula::error(t) {
                    None => cx.emit(FormulaInputEvent::Submit(t.clone())),
                    Some(at) => {
                        log::info!("formula fails at character {at}: {t}");
                        failed.set(Some(at));
                    }
                }),
        )
        .child(when(
            move || failed.get().is_some(),
            move || error_line(move || message(failed.get().unwrap_or_default())),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_error_names_the_character() {
        assert_eq!(message(11), "Formula error at character 11");
    }
}
