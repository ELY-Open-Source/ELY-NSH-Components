//! 1639 LaneGuidance: the lanes at the next junction, the ones to take in ink and the rest in outline, with a line that says which. (compose eaaaed5c)

use ely_nsh_base::{BadgeVariant, SilkscreenLabelVariant, Size, StackVariant, TextVariant, badge, silkscreen_label, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LaneGuidance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LaneGuidanceProps {
    /// Each lane's arrow word, left first.
    #[prop(default)]
    pub lanes: Prop<Vec<SharedString>>,
    /// The lanes to take, by index.
    #[prop(default)]
    pub take: Prop<Vec<u32>>,
    /// Large or small marks.
    #[prop(default)]
    pub variant: Prop<LaneGuidanceVariant>,
}

/// The looks of [`LaneGuidance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LaneGuidanceVariant {
    /// Large marks.
    #[default]
    Large,
    /// Small marks.
    Small,
}

/// the lanes at the next junction, the ones to take in ink and the rest in outline, with a line that says which.
#[component]
pub fn LaneGuidance(props: LaneGuidanceProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = dynamic(move || {
              let size = match props.variant.get() { LaneGuidanceVariant::Large => Size::Large, LaneGuidanceVariant::Small => Size::Small };
              let take = props.take.get();
              stack().variant(StackVariant::Row).children(props.lanes.get().into_iter().enumerate().map(move |(i, l)| badge().label(l).variant(if take.contains(&(i as u32)) { BadgeVariant::Ink } else { BadgeVariant::Outline }).size(size).into_element()).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    silkscreen_label().text(copy::LG_LABEL()).variant(SilkscreenLabelVariant::Arrow)
                )
                .child(
                    marks
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::LG_TAKE().replace("{n}", &props.take.with(|t| t.len()).to_string())))).variant(TextVariant::Muted)
                )
        })
    })
}
