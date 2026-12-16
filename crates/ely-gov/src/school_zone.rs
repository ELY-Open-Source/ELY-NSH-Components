//! 2488 SchoolZone: a school zone: the zone limit in digits, a lamp while the limit is in force, the hours it applies, and average speeds through the day. (compose 5fb7f096)

use ely_nsh_base::{CardVariant, LedIndicatorVariant, SegmentDisplayVariant, Size, SparklineVariant, StackVariant, card, led_indicator, list, segment_display, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SchoolZone`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SchoolZoneProps {
    /// The school.
    #[prop(default)]
    pub school: Prop<SharedString>,
    /// The zone limit.
    #[prop(default)]
    pub limit: Prop<SharedString>,
    /// The limit is in force now.
    #[prop(default)]
    pub live: Prop<bool>,
    /// When the limit applies.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Average speed each hour, oldest first.
    #[prop(default)]
    pub speeds: Prop<Vec<f64>>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<SchoolZoneVariant>,
}

/// The looks of [`SchoolZone`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SchoolZoneVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// a school zone: the zone limit in digits, a lamp while the limit is in force, the hours it applies, and average speeds through the day.
#[component]
pub fn SchoolZone(props: SchoolZoneProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.school).meta(copy::SZ_META()).variant(CardVariant::Rail)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::SZ_LIMIT()).value(props.limit).unit(copy::SZ_UNIT()).places(2).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { SchoolZoneVariant::Led => SegmentDisplayVariant::Led, SchoolZoneVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            led_indicator().label(copy::SZ_ACTIVE()).lit(props.live).on(copy::SZ_ON()).off(copy::SZ_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    list().label(copy::SZ_HOURS()).items(props.hours).empty(copy::SZ_NONE()).size(Size::Small)
                )
                .child(
                    sparkline().label(copy::SZ_SPEEDS()).values(props.speeds).unit(copy::SZ_UNIT()).variant(SparklineVariant::Line).size(Size::Large)
                )
        })
    })
}
