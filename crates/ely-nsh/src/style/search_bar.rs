//! SearchBar: a search field and its Search button on one line; Return searches too.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    text_field::{TextFieldVariant, text_field},
    tokens::{SPACE_SMALL, Size},
};
use crate::copy;

/// The props of [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBarProps {
    /// What screen readers say for the field; none shows no label.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The query.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The hint shown while the query is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The field's and button's size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Neither takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A search is in flight: the button shows it is working.
    #[prop(default)]
    pub busy: Prop<bool>,
}

/// The events of a [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchBarEvent {
    /// The query changed (typed, pasted or cleared).
    Change(SharedString),
    /// Search was pressed, or Return in the field: the query.
    Submit(SharedString),
}

/// A search field and its button, each its own accessibility element (the field is a search field): the field grows, the button keeps its width; an empty query does not search.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchBarEvent>) -> impl IntoElement {
    let submit = move |query: SharedString| {
        if !query.trim().is_empty() && !props.busy.get_untracked() {
            cx.emit(SearchBarEvent::Submit(query));
        }
    };
    view()
        .flex_row()
        .items_end()
        .gap(SPACE_SMALL)
        .child(
            view().flex_1().min_w_0().child(
                text_field()
                    .label(props.label)
                    .value(props.value)
                    .placeholder(props.placeholder)
                    .variant(TextFieldVariant::Search)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_change(move |q: &SharedString| cx.emit(SearchBarEvent::Change(q.clone())))
                    .on_submit(move |q: &SharedString| submit(q.clone())),
            ),
        )
        .child(
            button()
                .label(SharedString::from(copy::SEARCH_SUBMIT))
                .variant(ButtonVariant::Primary)
                .size(props.size)
                .disabled(props.disabled)
                .busy(props.busy)
                .on_press(move || submit(props.value.get_untracked())),
        )
}
