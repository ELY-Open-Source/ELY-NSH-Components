//! 0842 QueueNumber: a patient's place in the queue: their number large on segments, the number being served now, how many are ahead, and the room to go to. (compose 3d84b62d)

use ely_nsh_base::{BadgeVariant, MonoReadoutVariant, PanelVariant, SegmentDisplayVariant, Size, badge, mono_readout, panel, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QueueNumber`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueueNumberProps {
    /// The patient's number.
    #[prop(default)]
    pub mine: Prop<SharedString>,
    /// The number served now.
    #[prop(default)]
    pub serving: Prop<SharedString>,
    /// How many are ahead.
    #[prop(default)]
    pub ahead: Prop<u32>,
    /// The room to go to.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// LED or LCD segments.
    #[prop(default)]
    pub variant: Prop<QueueNumberVariant>,
    /// The number's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`QueueNumber`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueueNumberVariant {
    /// LED segments.
    #[default]
    Led,
    /// LCD segments.
    Lcd,
}

/// a patient's place in the queue: their number large on segments, the number being served now, how many are ahead, and the room to go to.
#[component]
pub fn QueueNumber(props: QueueNumberProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ahead = move || SharedString::from(copy::QN_AHEAD().replace("{n}", &props.ahead.get().to_string()));
            panel().title(copy::QN_TITLE()).meta(props.room).variant(PanelVariant::Ink)
                .child(
                    segment_display().label(copy::QN_MINE()).value(props.mine).places(4).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { QueueNumberVariant::Led => SegmentDisplayVariant::Led, QueueNumberVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    mono_readout().label(copy::QN_SERVING()).value(props.serving).variant(MonoReadoutVariant::Lcd)
                )
                .child(
                    badge().label(Prop::bind(ahead)).announce(Prop::bind(ahead)).variant(Prop::bind(move || if props.ahead.get() == 0 { BadgeVariant::Live } else { BadgeVariant::Ink }))
                )
        })
    })
}
