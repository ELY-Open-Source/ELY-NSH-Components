//! 0599 ReviewSummary: the average rating as a large figure over a bar for each star count, five down to one; a bar's key filters the reviews to that count. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, LedBarVariant, PanelVariant, Size, StackVariant, TextVariant, button, led_bar, number_display, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewSummaryProps {
    /// The average rating.
    #[prop(default)]
    pub average: Prop<f64>,
    /// How many reviews gave five, four, three, two and one star.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// Block or dot bars.
    #[prop(default)]
    pub variant: Prop<ReviewSummaryVariant>,
    /// The bars' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ReviewSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewSummaryVariant {
    /// Block bars.
    #[default]
    Block,
    /// Dot bars.
    Dot,
}

/// What a [`ReviewSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewSummaryEvent {
    /// Reviews with this many stars were asked for.
    #[args(stars)]
    Filter(u32),
}

/// the average rating as a large figure over a bar for each star count, five down to one; a bar's key filters the reviews to that count.
#[component]
pub fn ReviewSummary(props: ReviewSummaryProps, cx: Scope<ReviewSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let bars = dynamic(move || {
                let counts = props.counts.get();
                let total = counts.iter().sum::<u32>().max(1) as f32;
                stack().variant(StackVariant::Column).children(counts.into_iter().enumerate().map(|(i, n)| {
                    let stars = 5 - i as u32;
                    stack().variant(StackVariant::Row)
                        .child(button().label(SharedString::from(copy::RS_STAR().replace("{n}", &stars.to_string()))).variant(ButtonVariant::Quiet).size(Size::Small)
                            .on_press(move || cx.emit(ReviewSummaryEvent::Filter(stars))))
                        .child(led_bar().label(SharedString::from(copy::RS_STAR().replace("{n}", &stars.to_string()))).value(n as f32 / total).readout(SharedString::from(n.to_string())).segments(12).size(props.size)
                            .variant(match props.variant.get() { ReviewSummaryVariant::Block => LedBarVariant::Block, ReviewSummaryVariant::Dot => LedBarVariant::Dot }))
                })).into_element()
            });
            panel().title(copy::RS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::RS_AVERAGE()).value(props.average).decimals(1).unit(copy::RS_OUT_OF()).size(Size::Large)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::RS_TOTAL().replace("{n}", &props.counts.with(|c| c.iter().sum::<u32>()).to_string()))))
                        )
                )
                .child(
                    bars
                )
        })
    })
}
