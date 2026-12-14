//! 0393 MarginEstimator: the margin an order would take: quantity, price and leverage in, the account's margin use on a gauge and the requirements listed. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, GaugeChartVariant, NumberFieldVariant, NumberRange, PanelVariant, Size, StackVariant, description_list, gauge_chart, number_field, panel, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarginEstimator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarginEstimatorProps {
    /// The price the estimate starts at.
    #[prop(default)]
    pub price: Prop<f64>,
    /// Account equity.
    #[prop(default)]
    pub equity: Prop<f64>,
    /// Margin already in use.
    #[prop(default)]
    pub used: Prop<f64>,
    /// Arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<MarginEstimatorVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MarginEstimator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarginEstimatorVariant {
    /// An arc gauge.
    #[default]
    Arc,
    /// A meter gauge.
    Meter,
}

/// the margin an order would take: quantity, price and leverage in, the account's margin use on a gauge and the requirements listed.
#[component]
pub fn MarginEstimator(props: MarginEstimatorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let qty = signal(100.0f64);
            let leverage = signal(4.0f32);
            let price = signal(0.0f64);
            effect(move || price.set(props.price.get()));
            let initial = move || qty.get() * price.get() / leverage.get() as f64;
            let marks = ely_nsh_base::copy::parts(copy::ME_MARKS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            let terms = ely_nsh_base::copy::parts(copy::ME_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            panel().title(copy::ME_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            number_field().label(copy::ME_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 1e6, 1.0)).size(props.size).on_change(move |v: &f64| qty.set(*v))
                        )
                        .child(
                            number_field().label(copy::ME_PRICE()).value(Prop::bind(move || price.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency).size(props.size).on_change(move |v: &f64| price.set(*v))
                        )
                        .child(
                            stepped_knob().label(copy::ME_LEVERAGE()).positions(ely_nsh_base::copy::parts(copy::ME_LEVERAGES()).into_iter().map(SharedString::from).collect::<Vec<_>>()).value(2u32).size(props.size)
                                .on_change(move |i: &u32| leverage.set([1.0, 2.0, 4.0, 10.0, 20.0][*i as usize % 5]))
                        )
                )
                .child(
                    gauge_chart().label(copy::ME_USE()).unit(copy::ME_UNIT()).marks(marks).max(100.0).size(props.size)
                        .value(Prop::bind(move || if props.equity.get() > 0.0 { 100.0 * (props.used.get() + initial()) / props.equity.get() } else { 0.0 }))
                        .variant(Prop::bind(move || match props.variant.get() { MarginEstimatorVariant::Arc => GaugeChartVariant::Arc, MarginEstimatorVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    description_list().title(copy::ME_REQUIREMENTS()).terms(terms).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![format!("{:.2}", initial()).into(), format!("{:.2}", initial() * 0.75).into(), format!("{:.2}", (props.equity.get() - props.used.get() - initial()).max(0.0)).into()]))
                )
        })
    })
}
