//! 2468 HospitalCapacity: hospital capacity: beds and intensive care in use at each hospital in bars, and each hospital's emergency wait. (compose 5fb7f096)

use ely_nsh_base::{BarChartVariant, IndicatorVariant, Size, StackVariant, bar_chart, indicator, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HospitalCapacity`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HospitalCapacityProps {
    /// The hospitals.
    #[prop(default)]
    pub hospitals: Prop<Vec<SharedString>>,
    /// Beds in use, in percent.
    #[prop(default)]
    pub beds: Prop<Vec<f64>>,
    /// Intensive care in use, in percent.
    #[prop(default)]
    pub icu: Prop<Vec<f64>>,
    /// Each emergency room's wait.
    #[prop(default)]
    pub waits: Prop<Vec<SharedString>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<HospitalCapacityVariant>,
}

/// The looks of [`HospitalCapacity`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HospitalCapacityVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// What a [`HospitalCapacity`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HospitalCapacityEvent {
    /// A hospital was chosen.
    #[args(hospital)]
    Select(u32),
}

/// hospital capacity: beds and intensive care in use at each hospital in bars, and each hospital's emergency wait.
#[component]
pub fn HospitalCapacity(props: HospitalCapacityProps, cx: Scope<HospitalCapacityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let full = move || props.icu.with(|v| v.iter().filter(|x| **x >= 95.0).count() as u32);
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::HC_USE()).series(split(copy::HC_SERIES())).values(Prop::bind(move || vec![props.beds.get(), props.icu.get()])).categories(props.hospitals).unit(copy::HC_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { HospitalCapacityVariant::Grouped => BarChartVariant::Grouped, HospitalCapacityVariant::Stacked => BarChartVariant::Stacked }))
                )
                .child(
                    indicator().label(copy::HC_FULL()).count(Prop::bind(full)).max(99).announce(copy::HC_FULL_SAY()).variant(IndicatorVariant::Count)
                )
                .child(
                    list().label(copy::HC_WAITS()).items(props.hospitals).descriptions(props.waits).empty(copy::HC_NONE()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(HospitalCapacityEvent::Select(*i)))
                )
        })
    })
}
