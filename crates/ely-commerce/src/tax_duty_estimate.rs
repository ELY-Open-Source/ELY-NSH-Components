//! 0645 TaxDutyEstimate: what crossing a border adds: the destination picked, the duty, tax and fee on the goods worked out as rows, and the landed total. (compose bb3b4726)

use ely_nsh_base::{DescriptionListVariant, DropdownMenuVariant, PanelVariant, Size, TextVariant, description_list, dropdown_menu, number_display, panel, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaxDutyEstimate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaxDutyEstimateProps {
    /// The destinations.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// Each destination's duty and tax rates as fractions, then its flat fee.
    #[prop(default)]
    pub rates: Prop<Vec<Vec<f64>>>,
    /// The goods' value.
    #[prop(default)]
    pub goods: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A field or quiet picker.
    #[prop(default)]
    pub variant: Prop<TaxDutyEstimateVariant>,
}

/// The looks of [`TaxDutyEstimate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaxDutyEstimateVariant {
    /// A field picker.
    #[default]
    Field,
    /// A quiet picker.
    Quiet,
}

/// What a [`TaxDutyEstimate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaxDutyEstimateEvent {
    /// Another destination was picked.
    #[args(country)]
    Change(u32),
}

/// what crossing a border adds: the destination picked, the duty, tax and fee on the goods worked out as rows, and the landed total.
#[component]
pub fn TaxDutyEstimate(props: TaxDutyEstimateProps, cx: Scope<TaxDutyEstimateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let parts = move || { let r = props.rates.with(|r| r.get(at.get() as usize).cloned().unwrap_or_default()); let g = props.goods.get();
                let rate = |i: usize| r.get(i).copied().unwrap_or_default();
                let duty = g * rate(0);
                [duty, (g + duty) * rate(1), rate(2)] };
            panel().title(copy::TD_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    dropdown_menu().label(copy::TD_COUNTRY()).trigger(copy::TD_TRIGGER()).items(props.countries).value(Prop::bind(move || at.get())).checked(copy::TD_CHECKED())
                        .variant(Prop::bind(move || match props.variant.get() { TaxDutyEstimateVariant::Field => DropdownMenuVariant::Field, TaxDutyEstimateVariant::Quiet => DropdownMenuVariant::Quiet }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(TaxDutyEstimateEvent::Change(*i)) })
                )
                .child(
                    description_list().title(copy::TD_BREAKDOWN()).terms(split(copy::TD_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || std::iter::once(props.goods.get()).chain(parts()).map(|x| SharedString::from(format!("{x:.2}"))).collect::<Vec<_>>()))
                )
                .child(
                    number_display().label(copy::TD_TOTAL()).value(Prop::bind(move || props.goods.get() + parts().iter().sum::<f64>())).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    text().text(copy::TD_NOTE()).variant(TextVariant::Muted)
                )
        })
    })
}
