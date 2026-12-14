//! 1119 AddOnsList: extras that can be added to a plan: cards with what each does and its monthly price, ticked when on, the monthly total of the ticked ones, and a key to apply. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, StackVariant, button, checkbox_group, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AddOnsList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AddOnsListProps {
    /// The add-ons.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each does.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// Each one's monthly price.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The add-ons on to start with.
    #[prop(default)]
    pub active: Prop<Vec<u32>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<AddOnsListVariant>,
}

/// The looks of [`AddOnsList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AddOnsListVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`AddOnsList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AddOnsListEvent {
    /// The add-ons on were applied.
    #[args(active)]
    Apply(Vec<u32>),
}

/// extras that can be added to a plan: cards with what each does and its monthly price, ticked when on, the monthly total of the ticked ones, and a key to apply.
#[component]
pub fn AddOnsList(props: AddOnsListProps, cx: Scope<AddOnsListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(None::<Vec<u32>>);
            let on = move || ticked.get().unwrap_or_else(|| props.active.get());
            let total = move || props.prices.with(|p| on().into_iter().filter_map(|i| p.get(i as usize).copied()).sum::<f64>());
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::AO_LABEL()).items(props.names).hints(props.hints)
                        .meta(Prop::bind(move || props.prices.with(|p| p.iter().map(|x| SharedString::from(copy::AO_PRICE().replace("{price}", &format!("{x:.0}")).replace("{currency}", &props.currency.get()))).collect::<Vec<_>>())))
                        .value(Prop::bind(move || props.names.with(|n| on().into_iter().filter_map(|i| n.get(i as usize).cloned()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { AddOnsListVariant::Card => CheckboxGroupVariant::Card, AddOnsListVariant::List => CheckboxGroupVariant::List }))
                        .on_change(move |v: &Vec<String>| ticked.set(Some(props.names.with(|n| n.iter().enumerate().filter(|(_, x)| v.iter().any(|s| s.as_str() == x.as_ref())).map(|(i, _)| i as u32).collect()))))
                )
                .child(
                    stat_card().label(copy::AO_TOTAL()).value(Prop::bind(move || SharedString::from(format!("{:.0} {}", total(), props.currency.get())))).period(copy::AO_MONTHLY()).up(copy::AO_UP()).down(copy::AO_DOWN())
                )
                .child(
                    button().label(copy::AO_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(AddOnsListEvent::Apply(on())))
                )
        })
    })
}
