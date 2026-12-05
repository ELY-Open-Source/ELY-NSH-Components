//! FilterBar: one row of filter chips; Clear shows once a chip is on, by intent like other secondary actions.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    chip_select::chip_select,
    tokens::{SPACE_SMALL, Size},
};
use crate::copy;
use crate::headless::intent::{region, secondary};

/// The props of [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterBarProps {
    /// What screen readers say for the chips.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The filters.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The filters on.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The chips' size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No chip takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterBarEvent {
    /// The filters on changed; Clear sends none.
    Change(Vec<SharedString>),
}

/// Chips wrap on narrow screens; Clear sits after the last.
#[component]
pub fn FilterBar(props: FilterBarProps, cx: Scope<FilterBarEvent>) -> impl IntoElement {
    region(
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(SPACE_SMALL)
            .child(
                chip_select()
                    .label(props.label)
                    .options(props.options)
                    .value(props.value)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_change(move |v: &Vec<SharedString>| {
                        cx.emit(FilterBarEvent::Change(v.clone()))
                    }),
            )
            .child(when(
                move || !props.value.with(Vec::is_empty),
                move || {
                    secondary(
                        button()
                            .label(SharedString::from(copy::FILTER_CLEAR))
                            .variant(ButtonVariant::Ghost)
                            .size(props.size)
                            .disabled(props.disabled)
                            .on_press(move || cx.emit(FilterBarEvent::Change(Vec::new()))),
                        false,
                    )
                },
            )),
    )
}
