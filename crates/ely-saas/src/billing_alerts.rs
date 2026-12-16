//! 1118 BillingAlerts: warnings about spend: the shares of the budget that trigger one as chips, where they are sent, and who receives them. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, ChipSelectVariant, Size, StackVariant, TextVariant, button, checkbox_group, chip_select, stack, tag_input, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BillingAlerts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BillingAlertsProps {
    /// The monthly budget.
    #[prop(default)]
    pub budget: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Where alerts can go.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<BillingAlertsVariant>,
}

/// The looks of [`BillingAlerts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BillingAlertsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`BillingAlerts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BillingAlertsEvent {
    /// The alerts were saved.
    #[args(thresholds, channels, recipients)]
    Save(Vec<String>, Vec<String>, Vec<String>),
}

/// warnings about spend: the shares of the budget that trigger one as chips, where they are sent, and who receives them.
#[component]
pub fn BillingAlerts(props: BillingAlertsProps, cx: Scope<BillingAlertsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = signal(ely_nsh_base::copy::parts(copy::BL_MARKS()).into_iter().take(3).map(|p| p.to_string()).collect::<Vec<_>>());
            let via = signal(Vec::<String>::new());
            let people = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::BL_BUDGET().replace("{amount}", &format!("{:.0} {}", props.budget.get(), props.currency.get()))))).variant(TextVariant::Muted)
                )
                .child(
                    chip_select().label(copy::BL_AT()).items(split(copy::BL_MARKS())).value(Prop::bind(move || marks.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(ChipSelectVariant::Accent).size(Size::Small).on_change(move |v: &Vec<String>| marks.set(v.clone()))
                )
                .child(
                    checkbox_group().label(copy::BL_VIA()).items(props.channels).value(Prop::bind(move || via.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { BillingAlertsVariant::List => CheckboxGroupVariant::List, BillingAlertsVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| via.set(v.clone()))
                )
                .child(
                    tag_input().label(copy::BL_TO()).tags(Prop::bind(move || people.get())).add(copy::BL_ADD()).placeholder(copy::BL_EMAIL()).remove(copy::BL_REMOVE()).size(Size::Small)
                        .on_add(move |v: &String| people.update(|p| p.push(v.clone().into()))).on_remove(move |i: &u32| people.update(|p| { if (*i as usize) < p.len() { p.remove(*i as usize); } }))
                )
                .child(
                    button().label(copy::BL_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(BillingAlertsEvent::Save(marks.get(), via.get(), people.get().iter().map(|s| s.to_string()).collect())))
                )
        })
    })
}
