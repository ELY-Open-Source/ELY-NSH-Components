//! 1582 SunriseSunset: run at sunrise or sunset, a number of minutes before or after, with today's times below. (compose 7fde77d6)

use ely_nsh_base::{DescriptionListVariant, NumberRange, SegmentedControlVariant, StackVariant, description_list, scrubbable_number, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SunriseSunset`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SunriseSunsetProps {
    /// The moment: 0 sunrise, 1 sunset.
    #[prop(default)]
    pub sun: Prop<u32>,
    /// Minutes before (negative) or after.
    #[prop(default)]
    pub offset: Prop<f64>,
    /// Today's sunrise and sunset, as shown.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<SunriseSunsetVariant>,
}

/// The looks of [`SunriseSunset`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SunriseSunsetVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`SunriseSunset`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SunriseSunsetEvent {
    /// The moment changed.
    #[args(moment)]
    Sun(u32),
    /// The offset changed.
    #[args(minutes)]
    Offset(f64),
}

/// run at sunrise or sunset, a number of minutes before or after, with today's times below.
#[component]
pub fn SunriseSunset(props: SunriseSunsetProps, cx: Scope<SunriseSunsetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::SS_LABEL()).items(split(copy::SS_MOMENTS())).value(props.sun).variant(SegmentedControlVariant::Solid).on_change(move |i: &u32| cx.emit(SunriseSunsetEvent::Sun(*i)))
                )
                .child(
                    scrubbable_number().label(copy::SS_OFFSET()).hint(copy::SS_HINT()).value(props.offset).range(NumberRange::new(-120.0, 120.0, 5.0)).format(copy::SS_MINUTES()).on_change(move |v: &f64| cx.emit(SunriseSunsetEvent::Offset(*v)))
                )
                .child(
                    description_list().title(copy::SS_TODAY()).terms(split(copy::SS_MOMENTS())).details(props.times)
                        .variant(Prop::bind(move || match props.variant.get() { SunriseSunsetVariant::Rows => DescriptionListVariant::Rows, SunriseSunsetVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
