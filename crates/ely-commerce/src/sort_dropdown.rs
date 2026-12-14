//! 0613 SortDropdown: the order results come in, picked from a dropdown with the current order ticked, its direction flipped by an arrow beside it. (compose bb3b4726)

use ely_nsh_base::{DropdownMenuVariant, IconButtonVariant, IconGlyph, Size, StackVariant, dropdown_menu, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SortDropdown`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SortDropdownProps {
    /// The orders to pick from.
    #[prop(default)]
    pub orders: Prop<Vec<SharedString>>,
    /// The order picked.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A field or a quiet trigger.
    #[prop(default)]
    pub variant: Prop<SortDropdownVariant>,
    /// The trigger's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SortDropdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SortDropdownVariant {
    /// A field trigger.
    #[default]
    Field,
    /// A quiet trigger.
    Quiet,
}

/// What a [`SortDropdown`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SortDropdownEvent {
    /// The order or its direction changed.
    #[args(order, ascending)]
    Change(u32, bool),
}

/// the order results come in, picked from a dropdown with the current order ticked, its direction flipped by an arrow beside it.
#[component]
pub fn SortDropdown(props: SortDropdownProps, cx: Scope<SortDropdownEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let order = signal(0u32);
            effect(move || order.set(props.value.get()));
            let up = signal(false);
            stack().variant(StackVariant::Row)
                .child(
                    dropdown_menu().label(copy::SD_LABEL()).trigger(copy::SD_TRIGGER()).items(props.orders).value(Prop::bind(move || order.get())).checked(copy::SD_CHECKED()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { SortDropdownVariant::Field => DropdownMenuVariant::Field, SortDropdownVariant::Quiet => DropdownMenuVariant::Quiet }))
                        .on_change(move |i: &u32| { order.set(*i); cx.emit(SortDropdownEvent::Change(*i, up.get())) })
                )
                .child(
                    icon_button().variant(IconButtonVariant::Outline).size(props.size)
                        .glyph(Prop::bind(move || if up.get() { IconGlyph::ChevronUp } else { IconGlyph::ChevronDown }))
                        .label(Prop::bind(move || SharedString::from(if up.get() { copy::SD_UP() } else { copy::SD_DOWN() })))
                        .on_press(move || { up.set(!up.get()); cx.emit(SortDropdownEvent::Change(order.get(), up.get())) })
                )
        })
    })
}
