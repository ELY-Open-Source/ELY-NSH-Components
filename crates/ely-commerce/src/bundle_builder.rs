//! 0675 BundleBuilder: build-your-own set: pick a fixed number of products as chips, a counter of how many are in, the set price, and an add key that wakes when the set is full. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, CounterVariant, PanelVariant, Size, StackVariant, button, chip_select, counter, number_display, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BundleBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BundleBuilderProps {
    /// The products to pick from.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// How many make a set.
    #[prop(default)]
    pub count: Prop<u32>,
    /// The set price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or accent chips.
    #[prop(default)]
    pub variant: Prop<BundleBuilderVariant>,
}

/// The looks of [`BundleBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BundleBuilderVariant {
    /// Outlined chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`BundleBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BundleBuilderEvent {
    /// The set was added to the cart.
    #[args(items)]
    Add(Vec<String>),
}

/// build-your-own set: pick a fixed number of products as chips, a counter of how many are in, the set price, and an add key that wakes when the set is full.
#[component]
pub fn BundleBuilder(props: BundleBuilderProps, cx: Scope<BundleBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<SharedString>::new());
            let full = move || picked.with(|p| p.len() as u32) == props.count.get();
            panel().variant(PanelVariant::Ruled).title(Prop::bind(move || SharedString::from(copy::BB_TITLE().replace("{n}", &props.count.get().to_string()))))
                .child(
                    chip_select().label(copy::BB_PICK()).items(props.items).value(Prop::bind(move || picked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { BundleBuilderVariant::Outline => ChipSelectVariant::Outline, BundleBuilderVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().take(props.count.get() as usize).map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(copy::BB_IN()).value(Prop::bind(move || picked.with(|p| p.len() as u32))).places(2).variant(CounterVariant::Cells).size(Size::Small)
                        )
                        .child(
                            number_display().label(copy::BB_PRICE()).value(props.price).decimals(2).unit(props.currency)
                        )
                )
                .child(
                    button().label(copy::BB_ADD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !full()))
                        .on_press(move || cx.emit(BundleBuilderEvent::Add(picked.get().iter().map(|s| s.to_string()).collect())))
                )
        })
    })
}
