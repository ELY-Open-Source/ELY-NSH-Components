//! 0708 EtaCard: when a parcel arrives: a countdown to it, the delivery window, how sure the estimate is as a bar and the leg it is on as stops. (compose ad5a89da)

use ely_nsh_base::{CountdownVariant, PanelVariant, ProgressBarVariant, Size, countdown, panel, progress_bar, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EtaCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EtaCardProps {
    /// The expected arrival, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The delivery window.
    #[prop(default)]
    pub window: Prop<SharedString>,
    /// How sure the estimate is, 0 to 1.
    #[prop(default)]
    pub confidence: Prop<f64>,
    /// The leg it is on.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Segments or an inline countdown.
    #[prop(default)]
    pub variant: Prop<EtaCardVariant>,
    /// The countdown's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`EtaCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EtaCardVariant {
    /// Segment digits.
    #[default]
    Segments,
    /// Inline digits.
    Inline,
}

/// when a parcel arrives: a countdown to it, the delivery window, how sure the estimate is as a bar and the leg it is on as stops.
#[component]
pub fn EtaCard(props: EtaCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::EC_TITLE()).meta(props.window).variant(PanelVariant::Inset)
                .child(
                    countdown().label(copy::EC_COUNTDOWN()).target(props.target).units(split(copy::EC_UNITS())).done(copy::EC_ARRIVED()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { EtaCardVariant::Segments => CountdownVariant::Segments, EtaCardVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    progress_bar().label(copy::EC_CONFIDENCE()).value(Prop::bind(move || props.confidence.get() * 100.0)).format(copy::EC_FORMAT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                )
                .child(
                    step_indicator().items(split(copy::EC_LEGS())).value(props.stage).step_label(copy::EC_STEP()).complete(copy::EC_DONE()).current(copy::EC_NOW()).upcoming(copy::EC_NEXT()).size(Size::Small)
                )
        })
    })
}
