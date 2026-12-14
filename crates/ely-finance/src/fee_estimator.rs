//! 0394 FeeEstimator: what a trade costs on a market: commission, exchange fee and stamp tax itemised and totalled as the notional changes. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, NumberFieldVariant, NumberRange, PanelVariant, SelectItem, Size, StackVariant, description_list, number_field, panel, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeeEstimator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeeEstimatorProps {
    /// Per market: commission, exchange fee and tax, in basis points.
    #[prop(default)]
    pub rates: Prop<Vec<Vec<f64>>>,
    /// The market chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The notional it starts with.
    #[prop(default)]
    pub notional: Prop<f64>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<FeeEstimatorVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FeeEstimator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeeEstimatorVariant {
    /// A ruled list.
    #[default]
    Rows,
    /// A cell grid.
    Cells,
}

/// what a trade costs on a market: commission, exchange fee and stamp tax itemised and totalled as the notional changes.
#[component]
pub fn FeeEstimator(props: FeeEstimatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let market = signal(Some(SharedString::from("0")));
            effect(move || market.set(Some(props.value.get().to_string().into())));
            let notional = signal(0.0f64);
            effect(move || notional.set(props.notional.get()));
            let markets = ely_nsh_base::copy::parts(copy::FE_MARKETS()).into_iter().enumerate().map(|(i, m)| SelectItem::new(i.to_string(), m)).collect::<Vec<_>>();
            let terms = ely_nsh_base::copy::parts(copy::FE_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            let fees = move || { let at = market.with(|m| m.as_ref().and_then(|v| v.parse::<usize>().ok()).unwrap_or_default());
                let r = props.rates.with(|r| r.get(at).cloned().unwrap_or_default());
                let each = (0..3).map(|i| notional.get() * r.get(i).copied().unwrap_or_default() / 1e4).collect::<Vec<_>>();
                let total: f64 = each.iter().sum();
                each.into_iter().chain([total]).map(|v| SharedString::from(format!("{v:.2}"))).collect::<Vec<_>>() };
            panel().title(copy::FE_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            select().label(copy::FE_MARKET()).items(markets).value(Prop::bind(move || market.get())).size(props.size).on_change(move |m: &String| market.set(Some(m.clone().into())))
                        )
                        .child(
                            number_field().label(copy::FE_NOTIONAL()).value(Prop::bind(move || notional.get())).range(NumberRange::new(0.0, 1e9, 100.0)).variant(NumberFieldVariant::Currency).size(props.size)
                                .on_change(move |v: &f64| notional.set(*v))
                        )
                )
                .child(
                    description_list().title(copy::FE_BREAKDOWN()).terms(terms).details(Prop::bind(fees))
                        .variant(Prop::bind(move || match props.variant.get() { FeeEstimatorVariant::Rows => DescriptionListVariant::Rows, FeeEstimatorVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
