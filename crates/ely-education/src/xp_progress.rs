//! 1029 XpProgress: points toward the next level: the level reached, the points into it against what the next level needs on a lamp bar, and the latest points earned and what for. (compose 0ca0a536)

use ely_nsh_base::{DescriptionListVariant, LedBarVariant, SegmentDisplayVariant, StackVariant, description_list, led_bar, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`XpProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct XpProgressProps {
    /// The level reached.
    #[prop(default)]
    pub level: Prop<u32>,
    /// Points into this level.
    #[prop(default)]
    pub xp: Prop<f64>,
    /// Points the next level needs.
    #[prop(default)]
    pub next: Prop<f64>,
    /// Recent points earned.
    #[prop(default)]
    pub gains: Prop<Vec<SharedString>>,
    /// What each was for.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<XpProgressVariant>,
}

/// The looks of [`XpProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum XpProgressVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// points toward the next level: the level reached, the points into it against what the next level needs on a lamp bar, and the latest points earned and what for.
#[component]
pub fn XpProgress(props: XpProgressProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::XP_LEVEL()).value(Prop::bind(move || SharedString::from(props.level.get().to_string()))).unit(copy::XP_LV()).places(3).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            led_bar().label(copy::XP_TO_NEXT()).value(Prop::bind(move || (props.xp.get() / props.next.get().max(1.0)).clamp(0.0, 1.0) as f32)).segments(20)
                                .readout(Prop::bind(move || SharedString::from(copy::XP_READOUT().replace("{xp}", &format!("{:.0}", props.xp.get())).replace("{next}", &format!("{:.0}", props.next.get())))))
                                .variant(Prop::bind(move || match props.variant.get() { XpProgressVariant::Block => LedBarVariant::Block, XpProgressVariant::Dot => LedBarVariant::Dot }))
                        )
                )
                .child(
                    description_list().title(copy::XP_RECENT()).terms(props.gains).details(props.reasons).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
