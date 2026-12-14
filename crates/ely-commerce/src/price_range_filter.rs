//! 0612 PriceRangeFilter: a price range on a two-thumbed slider over the spread of prices, its ends typed in as amounts too, both kept in step. (compose bb3b4726)

use ely_nsh_base::{BarChartVariant, NumberFieldVariant, NumberRange, PanelVariant, SliderVariant, StackVariant, bar_chart, number_field, panel, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceRangeFilter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceRangeFilterProps {
    /// The lowest price on sale.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The highest price on sale.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The range picked, low then high.
    #[prop(default)]
    pub value: Prop<Vec<f64>>,
    /// How many products sit in each price band, low to high.
    #[prop(default)]
    pub spread: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Bars or a histogram over the slider.
    #[prop(default)]
    pub variant: Prop<PriceRangeFilterVariant>,
}

/// The looks of [`PriceRangeFilter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PriceRangeFilterVariant {
    /// Grouped bars.
    #[default]
    Bars,
    /// A histogram.
    Histogram,
}

/// What a [`PriceRangeFilter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PriceRangeFilterEvent {
    /// The range changed.
    #[args(range)]
    Change(Vec<f64>),
}

/// a price range on a two-thumbed slider over the spread of prices, its ends typed in as amounts too, both kept in step.
#[component]
pub fn PriceRangeFilter(props: PriceRangeFilterProps, cx: Scope<PriceRangeFilterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let range = signal(Vec::<f64>::new());
            effect(move || range.set(props.value.get()));
            let end = move |i: usize| range.with(|r| r.get(i).copied().unwrap_or_default());
            let set = move |i: usize, x: f64| { range.update(|r| { r.resize(2, 0.0); r[i] = x; }); cx.emit(PriceRangeFilterEvent::Change(range.get())) };
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bands = move || (0..props.spread.with(|s| s.len())).map(|i| SharedString::from((i + 1).to_string())).collect::<Vec<_>>();
            panel().title(copy::PR_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    bar_chart().label(copy::PR_SPREAD()).series(split(copy::PR_SERIES())).values(Prop::bind(move || vec![props.spread.get()])).categories(Prop::bind(bands)).unit(copy::PR_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { PriceRangeFilterVariant::Bars => BarChartVariant::Grouped, PriceRangeFilterVariant::Histogram => BarChartVariant::Histogram }))
                )
                .child(
                    slider().label(copy::PR_RANGE()).value(Prop::bind(move || range.get())).thumbs(split(copy::PR_THUMBS())).format(copy::PR_FORMAT()).variant(SliderVariant::Range)
                        .range(Prop::bind(move || NumberRange::new(props.min.get(), props.max.get(), 1.0)))
                        .on_change(move |v: &Vec<f64>| { range.set(v.clone()); cx.emit(PriceRangeFilterEvent::Change(v.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::PR_LOW()).value(Prop::bind(move || end(0))).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency)
                                .range(Prop::bind(move || NumberRange::new(props.min.get(), props.max.get(), 1.0))).on_change(move |x: &f64| set(0, *x))
                        )
                        .child(
                            number_field().label(copy::PR_HIGH()).value(Prop::bind(move || end(1))).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency)
                                .range(Prop::bind(move || NumberRange::new(props.min.get(), props.max.get(), 1.0))).on_change(move |x: &f64| set(1, *x))
                        )
                )
        })
    })
}
