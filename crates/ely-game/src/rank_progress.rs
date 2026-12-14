//! 2143 RankProgress: climbing the ranks: points toward the next division on a bar, the points from the last match, and the recent wins and losses as tags. (compose d6285785)

use ely_nsh_base::{CaptionVariant, NumberDisplayVariant, ProgressBarVariant, Size, StackVariant, TagVariant, caption, number_display, progress_bar, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RankProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RankProgressProps {
    /// Points in the division, 0 to 100.
    #[prop(default)]
    pub points: Prop<f64>,
    /// Points from the last match.
    #[prop(default)]
    pub change: Prop<f64>,
    /// The next division.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// Recent results, newest first: 1 win, 0 loss.
    #[prop(default)]
    pub results: Prop<Vec<u32>>,
    /// Fill or cells.
    #[prop(default)]
    pub variant: Prop<RankProgressVariant>,
}

/// The looks of [`RankProgress`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RankProgressVariant {
    /// A fill.
    #[default]
    Fill,
    /// Cells.
    Cells,
}

/// climbing the ranks: points toward the next division on a bar, the points from the last match, and the recent wins and losses as tags.
#[component]
pub fn RankProgress(props: RankProgressProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let history = dynamic(move || stack().variant(StackVariant::Row).children(props.results.get().into_iter().map(|r| {
              tag().label(if r == 1 { copy::RP_WIN() } else { copy::RP_LOSS() }).size(Size::Small).variant(if r == 1 { TagVariant::Ink } else { TagVariant::Outline }).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(Prop::bind(move || SharedString::from(copy::RP_TO().replace("{rank}", &props.next.get())))).value(props.points).format(copy::RP_POINTS())
                        .variant(Prop::bind(move || match props.variant.get() { RankProgressVariant::Fill => ProgressBarVariant::Fill, RankProgressVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    number_display().label(copy::RP_CHANGE()).value(props.change).decimals(0u32).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    caption().text(copy::RP_RECENT()).variant(CaptionVariant::Figure)
                )
                .child(
                    history
                )
        })
    })
}
