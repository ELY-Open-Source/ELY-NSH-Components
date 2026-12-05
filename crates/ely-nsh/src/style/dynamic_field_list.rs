//! DynamicFieldList: a list of one-line fields the user adds to and removes from; KeyValueEditor pairs a key with a value on each row.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    glyph::Glyph,
    icon_button::icon_button,
    text_field::text_field,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};
use crate::headless::{
    form::{add_row, remove_row, set_cell},
    intent::{region, secondary},
};
use crate::{alias, copy};

/// The look of a [`DynamicFieldList`], which also sets the fields on a row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DynamicFieldListVariant {
    /// One field per row.
    #[default]
    Default,
    /// A key and a value per row (KeyValueEditor).
    Pairs,
}

/// The props of [`DynamicFieldList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DynamicFieldListProps {
    /// The uppercase label above the rows.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The cells, row after row: one per row, or key then value for pairs.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The hint in an empty single field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DynamicFieldListVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Nothing takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`DynamicFieldList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DynamicFieldListEvent {
    /// A cell changed, or a row was added or removed: every cell, row after row.
    Change(Vec<SharedString>),
}

/// `kv.remove` or `list.remove` with the row's first cell, or its number while that is empty.
fn remove_label(pairs: bool, first: &str, at: usize) -> SharedString {
    let item = if first.is_empty() {
        (at + 1).to_string()
    } else {
        first.to_owned()
    };
    let text = if pairs {
        copy::KV_REMOVE
    } else {
        copy::LIST_REMOVE
    };
    text.replace("{item}", &item).into()
}

/// Each row's remove button shows by intent; Add sits under the last row.
#[component]
pub fn DynamicFieldList(
    props: DynamicFieldListProps,
    cx: Scope<DynamicFieldListEvent>,
) -> impl IntoElement {
    let pairs = props.variant.get_untracked() == DynamicFieldListVariant::Pairs;
    let width = if pairs { 2 } else { 1 };
    let rows = move || props.value.with(Vec::len) / width;
    let cell_of = move |at: usize, cell: usize| {
        props
            .value
            .with(|v| v.get(at * width + cell).cloned().unwrap_or_default())
    };
    let field = move |at: usize, cell: usize| {
        let (name, hint) = match (pairs, cell) {
            (true, 0) => (
                SharedString::from(copy::KV_KEY),
                SharedString::from(copy::KV_KEY),
            ),
            (true, _) => (
                SharedString::from(copy::KV_VALUE),
                SharedString::from(copy::KV_VALUE),
            ),
            (false, _) => (
                props.label.get_untracked(),
                props.placeholder.get_untracked(),
            ),
        };
        view().flex_1().min_w_0().child(
            text_field()
                .label(name)
                .placeholder(hint)
                .value(move || cell_of(at, cell))
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |next: &SharedString| {
                    let now = props.value.get_untracked();
                    cx.emit(DynamicFieldListEvent::Change(set_cell(
                        &now,
                        width,
                        at,
                        cell,
                        next.clone(),
                    )));
                }),
        )
    };
    let row = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let at = at.get_untracked();
        let mut line = region(view().flex_row().items_center().gap(SPACE_SMALL));
        for cell in 0..width {
            line = line.child(field(at, cell));
        }
        line.child(secondary(
            icon_button()
                .glyph(Glyph::Minus)
                .label(move || remove_label(pairs, &cell_of(at, 0), at))
                .size(Size::Small)
                .disabled(props.disabled)
                .on_press(move || {
                    let now = props.value.get_untracked();
                    cx.emit(DynamicFieldListEvent::Change(remove_row(&now, width, at)));
                }),
            false,
        ))
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(each(move || (0..rows()).collect::<Vec<_>>(), |at| *at, row))
        .child(
            view().flex_row().child(
                button()
                    .label(SharedString::from(if pairs {
                        copy::KV_ADD
                    } else {
                        copy::LIST_ADD
                    }))
                    .variant(ButtonVariant::Ghost)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_press(move || {
                        let now = props.value.get_untracked();
                        cx.emit(DynamicFieldListEvent::Change(add_row(&now, width)));
                    }),
            ),
        )
}

alias!(
    DynamicFieldList,
    DynamicFieldListVariant::Pairs,
    #[doc = "Rows of a key and a value the user adds to and removes from."]
    KeyValueEditor
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_names_the_row() {
        assert_eq!(remove_label(true, "tempo", 0), "Remove tempo");
        assert_eq!(remove_label(false, "", 2), "Remove 3");
    }
}
