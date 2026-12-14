//! 2050 PricingToggle: switching between monthly and yearly prices: the two choices, the yearly saving tagged, and the price that follows the choice. (compose 91068e5b)

use ely_nsh_base::{NumberDisplayVariant, SegmentedControlVariant, Size, StackVariant, TagVariant, number_display, segmented_control, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PricingToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PricingToggleProps {
    /// The monthly price.
    #[prop(default)]
    pub monthly: Prop<f64>,
    /// The yearly price.
    #[prop(default)]
    pub yearly: Prop<f64>,
    /// The currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Solid or outline segments.
    #[prop(default)]
    pub variant: Prop<PricingToggleVariant>,
}

/// The looks of [`PricingToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PricingToggleVariant {
    /// Solid segments.
    #[default]
    Solid,
    /// Outline segments.
    Outline,
}

/// What a [`PricingToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PricingToggleEvent {
    /// The billing changed: 0 monthly, 1 yearly.
    #[args(billing)]
    Change(u32),
}

/// switching between monthly and yearly prices: the two choices, the yearly saving tagged, and the price that follows the choice.
#[component]
pub fn PricingToggle(props: PricingToggleProps, cx: Scope<PricingToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let yearly = signal(0u32);
            let saving = move || { let full = props.monthly.get() * 12.0; if full > 0.0 { ((full - props.yearly.get()) / full * 100.0).round().max(0.0) } else { 0.0 } };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::PT_LABEL()).items(split(copy::PT_OPTIONS())).value(Prop::bind(move || yearly.get()))
                                .variant(Prop::bind(move || match props.variant.get() { PricingToggleVariant::Solid => SegmentedControlVariant::Solid, PricingToggleVariant::Outline => SegmentedControlVariant::Outline }))
                                .on_change(move |i: &u32| { yearly.set(*i); cx.emit(PricingToggleEvent::Change(*i)) })
                        )
                        .child(
                            tag().variant(TagVariant::Ink).size(Size::Small).label(Prop::bind(move || SharedString::from(copy::PT_SAVE().replace("{n}", &format!("{:.0}", saving())))))
                        )
                )
                .child(
                    number_display().decimals(2u32).unit(props.currency).variant(NumberDisplayVariant::Plain).size(Size::Large)
                        .value(Prop::bind(move || if yearly.get() == 1 { props.yearly.get() } else { props.monthly.get() }))
                        .label(Prop::bind(move || split(copy::PT_PER()).get(yearly.get() as usize).cloned().unwrap_or_default()))
                )
        })
    })
}
