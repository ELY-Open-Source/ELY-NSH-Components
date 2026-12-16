//! 2233 WipTracker: work in progress along the route: units at each operation as a narrowing funnel, and a count of lots waiting too long. (compose 247baaca)

use ely_nsh_base::{BadgeVariant, FunnelChartVariant, HeadingVariant, Size, StackVariant, badge, funnel_chart, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WipTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WipTrackerProps {
    /// Each operation, in route order.
    #[prop(default)]
    pub operations: Prop<Vec<SharedString>>,
    /// Units at each operation.
    #[prop(default)]
    pub units: Prop<Vec<f64>>,
    /// Lots waiting past their limit.
    #[prop(default)]
    pub aging: Prop<u32>,
    /// Centered or steps.
    #[prop(default)]
    pub variant: Prop<WipTrackerVariant>,
}

/// The looks of [`WipTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WipTrackerVariant {
    /// Centered.
    #[default]
    Centered,
    /// Steps.
    Steps,
}

/// What a [`WipTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WipTrackerEvent {
    /// An operation was opened.
    #[args(operation)]
    Open(u32),
}

/// work in progress along the route: units at each operation as a narrowing funnel, and a count of lots waiting too long.
#[component]
pub fn WipTracker(props: WipTrackerProps, cx: Scope<WipTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::WT_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(props.aging.get().to_string()))).announce(copy::WT_AGING()).size(Size::Small)
                                .variant(Prop::bind(move || if props.aging.get() > 0 { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                        )
                )
                .child(
                    funnel_chart().label(copy::WT_TITLE()).stages(props.operations).values(props.units).unit(copy::WT_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { WipTrackerVariant::Centered => FunnelChartVariant::Centered, WipTrackerVariant::Steps => FunnelChartVariant::Steps }))
                        .on_hover(move |i: &Option<u32>| if let Some(i) = i { cx.emit(WipTrackerEvent::Open(*i)) })
                )
        })
    })
}
