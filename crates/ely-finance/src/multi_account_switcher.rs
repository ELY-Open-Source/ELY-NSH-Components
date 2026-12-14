//! 0413 MultiAccountSwitcher: accounts in a menu with their type and value, the current one on the trigger; switching slides the figures over. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, DropdownMenuVariant, Size, StackVariant, badge, dropdown_menu, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MultiAccountSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MultiAccountSwitcherProps {
    /// Account names.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// Type per account.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Value per account.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The current account.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Field or quiet trigger.
    #[prop(default)]
    pub variant: Prop<MultiAccountSwitcherVariant>,
    /// The trigger's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MultiAccountSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MultiAccountSwitcherVariant {
    /// A field-styled trigger.
    #[default]
    Field,
    /// A quiet trigger.
    Quiet,
}

/// What a [`MultiAccountSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultiAccountSwitcherEvent {
    /// Another account was chosen.
    #[args(index)]
    Switch(u32),
}

/// accounts in a menu with their type and value, the current one on the trigger; switching slides the figures over.
#[component]
pub fn MultiAccountSwitcher(props: MultiAccountSwitcherProps, cx: Scope<MultiAccountSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(0u32);
            effect(move || current.set(props.value.get()));
            let field = move |list: Prop<Vec<SharedString>>| list.with(|l| l.get(current.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Row).size(props.size)
                .child(
                    dropdown_menu().label(copy::MA_TITLE()).trigger(Prop::bind(move || field(props.accounts))).items(props.accounts).value(Prop::bind(move || current.get())).checked(copy::MA_CURRENT()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { MultiAccountSwitcherVariant::Field => DropdownMenuVariant::Field, MultiAccountSwitcherVariant::Quiet => DropdownMenuVariant::Quiet }))
                        .on_change(move |i: &u32| { current.set(*i); cx.emit(MultiAccountSwitcherEvent::Switch(*i)); })
                )
                .child(
                    badge().label(Prop::bind(move || field(props.kinds))).variant(BadgeVariant::Outline).size(props.size)
                )
                .child(
                    mono_readout().label(copy::MA_VALUE()).value(Prop::bind(move || field(props.values))).size(props.size)
                )
        })
    })
}
