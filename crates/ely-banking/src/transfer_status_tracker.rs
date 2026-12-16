//! 0509 TransferStatusTracker: a transfer on its way: its stop on a rail, a countdown to when it lands, a lamp while it moves and the reference to copy. (compose e926d1c2)

use ely_nsh_base::{CopyButtonVariant, CountdownVariant, LedIndicatorVariant, PanelVariant, Size, StackVariant, StepIndicatorVariant, TextVariant, copy_button, countdown, led_indicator, panel, stack, step_indicator, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferStatusTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferStatusTrackerProps {
    /// The stop reached: sent, processing, cleared, arrived.
    #[prop(default)]
    pub value: Prop<u32>,
    /// When it is due, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub eta: Prop<f64>,
    /// The transfer's reference.
    #[prop(default)]
    pub reference: Prop<SharedString>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<TransferStatusTrackerVariant>,
}

/// The looks of [`TransferStatusTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferStatusTrackerVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// a transfer on its way: its stop on a rail, a countdown to when it lands, a lamp while it moves and the reference to copy.
#[component]
pub fn TransferStatusTracker(props: TransferStatusTrackerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::TS_STOPS())).value(props.value).step_label(copy::TS_STEP()).complete(copy::TS_DONE()).current(copy::TS_NOW()).upcoming(copy::TS_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { TransferStatusTrackerVariant::Stops => StepIndicatorVariant::Stops, TransferStatusTrackerVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    countdown().label(copy::TS_ETA()).target(props.eta).units(split(copy::TS_UNITS())).done(copy::TS_ARRIVED()).variant(CountdownVariant::Inline)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::TS_MOVING()).lit(Prop::bind(move || props.value.get() < 3)).on(copy::TS_ON()).off(copy::TS_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            text().text(props.reference).variant(TextVariant::Muted)
                        )
                        .child(
                            copy_button().value(props.reference).label(copy::TS_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
        })
    })
}
