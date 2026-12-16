//! 0877 ReferenceRangeBar: where a result sits against its reference range: the range drawn as a band on a rail, the result as a marker on a rail of the same span, and the value with its unit. (compose 7c58d73b)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, number_display, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReferenceRangeBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReferenceRangeBarProps {
    /// The result.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The bottom of the range.
    #[prop(default)]
    pub low: Prop<f64>,
    /// The top of the range.
    #[prop(default)]
    pub high: Prop<f64>,
    /// The rail's start.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The rail's end.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The rails' weight.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// where a result sits against its reference range: the range drawn as a band on a rail, the result as a marker on a rail of the same span, and the value with its unit.
#[component]
pub fn ReferenceRangeBar(props: ReferenceRangeBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let span = move || NumberRange::new(props.min.get(), props.max.get().max(props.min.get() + 0.1), 0.1);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::RB_RESULT()).value(props.value).decimals(1).unit(props.unit)
                )
                .child(
                    slider().label(copy::RB_RANGE()).value(Prop::bind(move || vec![props.low.get(), props.high.get()])).range(Prop::bind(span)).format(copy::RB_FORMAT()).thumbs(Prop::bind(move || ely_nsh_base::copy::parts(copy::RB_ENDS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(SliderVariant::Range).size(props.size).disabled(true)
                )
                .child(
                    slider().label(copy::RB_HERE()).value(Prop::bind(move || vec![props.value.get().clamp(props.min.get(), props.max.get())])).range(Prop::bind(span)).format(copy::RB_FORMAT()).variant(SliderVariant::Bar).size(props.size).disabled(true)
                )
        })
    })
}
