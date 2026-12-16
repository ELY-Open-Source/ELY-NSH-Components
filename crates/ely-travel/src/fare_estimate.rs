//! 1732 FareEstimate: what the ride should cost: the low and high fare on a segment readout, the parts of the fare, and a note that it may change. (compose cd2e5442)

use ely_nsh_base::{CaptionVariant, DescriptionListVariant, PanelVariant, SegmentDisplayVariant, caption, description_list, panel, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FareEstimate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FareEstimateProps {
    /// The lowest fare.
    #[prop(default)]
    pub low: Prop<f64>,
    /// The highest fare.
    #[prop(default)]
    pub high: Prop<f64>,
    /// The parts of the fare.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// Each part's amount, as shown.
    #[prop(default)]
    pub amounts: Prop<Vec<SharedString>>,
    /// A lit or LCD readout.
    #[prop(default)]
    pub variant: Prop<FareEstimateVariant>,
}

/// The looks of [`FareEstimate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FareEstimateVariant {
    /// A lit readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// what the ride should cost: the low and high fare on a segment readout, the parts of the fare, and a note that it may change.
#[component]
pub fn FareEstimate(props: FareEstimateProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::FE_TITLE()).meta(Prop::bind(move || SharedString::from(copy::FE_RANGE().replace("{low}", &format!("{:.2}", props.low.get())).replace("{high}", &format!("{:.2}", props.high.get()))))).variant(PanelVariant::Inset)
                .child(
                    segment_display().label(copy::FE_READ()).value(Prop::bind(move || SharedString::from(format!("{:.0}-{:.0}", props.low.get(), props.high.get())))).unit(copy::FE_CURRENCY()).places(7)
                        .variant(Prop::bind(move || match props.variant.get() { FareEstimateVariant::Led => SegmentDisplayVariant::Led, FareEstimateVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    description_list().title(copy::FE_PARTS()).terms(props.parts).details(props.amounts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    caption().text(copy::FE_NOTE()).variant(CaptionVariant::Note)
                )
        })
    })
}
