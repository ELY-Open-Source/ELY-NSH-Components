//! 1102 PricingTable: the plans for sale side by side: monthly or yearly prices, a card per plan with what it is for, its features and a choose key, the best one tagged. (compose ffc44666)

use ely_nsh_base::{BadgeVariant, CardVariant, Size, StackVariant, badge, card, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PricingTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PricingTableProps {
    /// The plans.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// Each plan's monthly price.
    #[prop(default)]
    pub monthly: Prop<Vec<f64>>,
    /// Each plan's price per month when paid yearly.
    #[prop(default)]
    pub yearly: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Who each plan is for.
    #[prop(default)]
    pub summaries: Prop<Vec<SharedString>>,
    /// Each plan's features.
    #[prop(default)]
    pub features: Prop<Vec<Vec<SharedString>>>,
    /// The plan tagged best.
    #[prop(default)]
    pub best: Prop<u32>,
    /// Outlined, ink or railed cards.
    #[prop(default)]
    pub variant: Prop<PricingTableVariant>,
}

/// The looks of [`PricingTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PricingTableVariant {
    /// Outlined cards.
    #[default]
    Outline,
    /// Ink cards.
    Ink,
    /// Cards with a rail.
    Rail,
}

/// What a [`PricingTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PricingTableEvent {
    /// A plan was chosen with monthly (0) or yearly (1) billing.
    #[args(plan, cycle)]
    Choose(u32, u32),
}

/// the plans for sale side by side: monthly or yearly prices, a card per plan with what it is for, its features and a choose key, the best one tagged.
#[component]
pub fn PricingTable(props: PricingTableProps, cx: Scope<PricingTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cycle = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cards = dynamic(move || stack().variant(StackVariant::Row).children(props.plans.get().into_iter().enumerate().map(|(i, plan)| {
                let price = if cycle.get() == 0 { props.monthly.with(|m| m.get(i).copied().unwrap_or(0.0)) } else { props.yearly.with(|y| y.get(i).copied().unwrap_or(0.0)) };
                card().title(plan).body(props.summaries.with(|s| s.get(i).cloned().unwrap_or_default())).action(copy::PR_CHOOSE())
                    .meta(SharedString::from(copy::PR_PRICE().replace("{price}", &format!("{price:.0}")).replace("{currency}", &props.currency.get())))
                    .variant(match props.variant.get() { PricingTableVariant::Outline => CardVariant::Outline, PricingTableVariant::Ink => CardVariant::Ink, PricingTableVariant::Rail => CardVariant::Rail })
                    .on_action(move || cx.emit(PricingTableEvent::Choose(i as u32, cycle.get())))
                    .children((i as u32 == props.best.get()).then(|| badge().label(copy::PR_BEST()).variant(BadgeVariant::Accent).size(Size::Small)))
                    .child(list().label(copy::PR_FEATURES()).items(props.features.with(|f| f.get(i).cloned().unwrap_or_default())).size(Size::Small)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PR_CYCLE()).items(split(copy::PR_CYCLES())).value(Prop::bind(move || cycle.get())).size(Size::Small).on_change(move |i: &u32| cycle.set(*i))
                )
                .child(
                    cards
                )
        })
    })
}
