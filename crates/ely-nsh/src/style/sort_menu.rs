//! SortMenu: SORT and the order in force on one trigger; its menu checks the order chosen.

use nsh_core::prelude::*;

use super::{
    menu_item::menu_item,
    select::trigger,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};
use crate::copy;

/// The props of [`SortMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SortMenuProps {
    /// The orders.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The order in force.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The trigger's and items' size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The trigger does not open.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`SortMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SortMenuEvent {
    /// An order was chosen.
    Change(SharedString),
}

/// What screen readers say for the trigger.
fn spoken(value: &str) -> SharedString {
    if value.is_empty() {
        copy::SORT_LABEL.into()
    } else {
        format!("{}, {value}", copy::SORT_LABEL).into()
    }
}

/// The menu opens as a popup on desktops and a sheet on phones; arrows move between its items.
#[component]
pub fn SortMenu(props: SortMenuProps, cx: Scope<SortMenuEvent>) -> impl IntoElement {
    let item = move |option: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        menu_item()
            .text(move || option.get())
            .checked(move || Some(option.get() == props.value.get()))
            .size(props.size)
            .on_select(move || cx.emit(SortMenuEvent::Change(option.get_untracked())))
    };
    let opener = trigger(
        move || props.value.get(),
        move || props.value.with(|v| v.is_empty()),
        || false,
        || false,
        props.size,
        props.disabled,
    )
    .min_w(px(160.0))
    .accessibility_label(move || Some(spoken(&props.value.get())));
    view()
        .flex_row()
        .items_center()
        .gap(SPACE_SMALL)
        .child(label(SharedString::from(copy::SORT_LABEL)))
        .child(
            nsh_base::menu()
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(4.0))
                .popup_class(Some(SharedString::from(
                    "p-1 border bg-popover border-border rounded-lg",
                )))
                .trigger(opener)
                .child(each(move || props.options.get(), |o| o.clone(), item)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trigger_says_sort_and_the_order() {
        assert_eq!(spoken("Newest"), "Sort, Newest");
        assert_eq!(spoken(""), "Sort");
    }
}
