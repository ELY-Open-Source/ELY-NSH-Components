//! 0547 TipSelector: a tip as a share of the bill or an amount typed in; the tip and the new total read out together. (compose e926d1c2)

use ely_nsh_base::{NumberFieldVariant, NumberRange, SegmentedControlVariant, Size, StackVariant, kpi_strip, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TipSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TipSelectorProps {
    /// The bill before the tip.
    #[prop(default)]
    pub bill: Prop<f64>,
    /// The offered shares, in percent.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or solid segments.
    #[prop(default)]
    pub variant: Prop<TipSelectorVariant>,
    /// The segments' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TipSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TipSelectorVariant {
    /// Outlined segments.
    #[default]
    Outline,
    /// Solid segments.
    Solid,
}

/// What a [`TipSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TipSelectorEvent {
    /// The tip was set.
    #[args(tip)]
    Change(f64),
}

/// a tip as a share of the bill or an amount typed in; the tip and the new total read out together.
#[component]
pub fn TipSelector(props: TipSelectorProps, cx: Scope<TipSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let choice = signal(0u32);
            let custom = signal(0.0f64);
            let count = move || props.shares.with(Vec::len) as u32;
            let tip = move || if choice.get() < count() { props.bill.get() * props.shares.with(|s| s.get(choice.get() as usize).copied().unwrap_or_default()) / 100.0 } else { custom.get() };
            let money = move |v: f64| SharedString::from(format!("{v:.2} {}", props.currency.get()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TP_LABEL()).value(Prop::bind(move || choice.get())).size(props.size)
                        .items(Prop::bind(move || props.shares.with(|s| s.iter().map(|p| SharedString::from(copy::TP_SHARE().replace("{n}", &format!("{p:.0}")))).chain([SharedString::from(copy::TP_CUSTOM())]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TipSelectorVariant::Outline => SegmentedControlVariant::Outline, TipSelectorVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| { choice.set(*i); cx.emit(TipSelectorEvent::Change(tip())) })
                )
                .child(
                    number_field().label(copy::TP_AMOUNT()).value(Prop::bind(move || custom.get())).range(NumberRange::new(0.0, 1e5, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .disabled(Prop::bind(move || choice.get() < count())).on_change(move |v: &f64| { custom.set(*v); cx.emit(TipSelectorEvent::Change(*v)) })
                )
                .child(
                    kpi_strip().label(copy::TP_SUMMARY()).items(ely_nsh_base::copy::parts(copy::TP_FIGURES()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .values(Prop::bind(move || vec![money(tip()), money(props.bill.get() + tip())]))
                )
        })
    })
}
