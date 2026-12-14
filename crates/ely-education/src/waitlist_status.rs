//! 1013 WaitlistStatus: a place on a course waitlist: the course, the place in line in large digits, how the place moved over recent days, the seats freed so far, and a key to leave the list after a confirm. (compose 0ca0a536)

use ely_nsh_base::{HeadingVariant, InlineConfirmVariant, ListVariant, SegmentDisplayVariant, Size, SparklineVariant, StackVariant, heading, inline_confirm, list, segment_display, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaitlistStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaitlistStatusProps {
    /// The course section.
    #[prop(default)]
    pub course: Prop<SharedString>,
    /// The place in line.
    #[prop(default)]
    pub place: Prop<u32>,
    /// The place each recent day.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// Seats freed: one line each.
    #[prop(default)]
    pub freed: Prop<Vec<SharedString>>,
    /// Lit or liquid-crystal digits.
    #[prop(default)]
    pub variant: Prop<WaitlistStatusVariant>,
}

/// The looks of [`WaitlistStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaitlistStatusVariant {
    /// Lit digits.
    #[default]
    Led,
    /// Liquid-crystal digits.
    Lcd,
}

/// What a [`WaitlistStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaitlistStatusEvent {
    /// Leaving the list was confirmed.
    Leave,
}

/// a place on a course waitlist: the course, the place in line in large digits, how the place moved over recent days, the seats freed so far, and a key to leave the list after a confirm.
#[component]
pub fn WaitlistStatus(props: WaitlistStatusProps, cx: Scope<WaitlistStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.course).index(copy::WL_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::WL_PLACE()).value(Prop::bind(move || SharedString::from(props.place.get().to_string()))).places(3).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { WaitlistStatusVariant::Led => SegmentDisplayVariant::Led, WaitlistStatusVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            sparkline().label(copy::WL_TREND()).values(props.history).unit(copy::WL_UNIT()).variant(SparklineVariant::Line)
                        )
                )
                .child(
                    list().label(copy::WL_FREED()).items(props.freed).empty(copy::WL_NONE()).variant(ListVariant::Rows).size(Size::Small)
                )
                .child(
                    inline_confirm().action(copy::WL_LEAVE()).prompt(copy::WL_PROMPT()).confirm(copy::WL_CONFIRM()).cancel(copy::WL_CANCEL()).done(copy::WL_LEFT()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || cx.emit(WaitlistStatusEvent::Leave))
                )
        })
    })
}
