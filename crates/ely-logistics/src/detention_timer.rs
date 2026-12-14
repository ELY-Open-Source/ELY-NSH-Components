//! 0774 DetentionTimer: a truck kept waiting: time on site on a lit readout, free time used up on a bar, the lamp lit once charges run, the charge so far, and a key to bill it. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, PanelVariant, ProgressBarVariant, SegmentDisplayVariant, button, led_indicator, number_display, panel, progress_bar, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DetentionTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DetentionTimerProps {
    /// Minutes on site.
    #[prop(default)]
    pub minutes: Prop<f64>,
    /// Free minutes before charges.
    #[prop(default)]
    pub free: Prop<f64>,
    /// The charge per hour after that.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// LED or LCD readout.
    #[prop(default)]
    pub variant: Prop<DetentionTimerVariant>,
}

/// The looks of [`DetentionTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DetentionTimerVariant {
    /// An LED readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// What a [`DetentionTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DetentionTimerEvent {
    /// The charge was billed.
    #[args(charge)]
    Bill(f64),
}

/// a truck kept waiting: time on site on a lit readout, free time used up on a bar, the lamp lit once charges run, the charge so far, and a key to bill it.
#[component]
pub fn DetentionTimer(props: DetentionTimerProps, cx: Scope<DetentionTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let over = move || (props.minutes.get() - props.free.get()).max(0.0);
            let charge = move || over() / 60.0 * props.rate.get();
            panel().title(copy::DT_TITLE()).variant(PanelVariant::Inset)
                .child(
                    segment_display().label(copy::DT_ON_SITE()).value(Prop::bind(move || { let m = props.minutes.get() as u32; SharedString::from(format!("{:02}:{:02}", m / 60, m % 60)) })).places(5)
                        .variant(Prop::bind(move || match props.variant.get() { DetentionTimerVariant::Led => SegmentDisplayVariant::Led, DetentionTimerVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    progress_bar().label(copy::DT_FREE()).value(Prop::bind(move || (props.minutes.get() / props.free.get().max(1.0) * 100.0).min(100.0))).format(copy::DT_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    led_indicator().label(copy::DT_BILLING()).lit(Prop::bind(move || over() > 0.0)).on(copy::DT_ON()).off(copy::DT_OFF()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    number_display().label(copy::DT_CHARGE()).value(Prop::bind(charge)).decimals(2).unit(props.currency)
                )
                .child(
                    button().label(copy::DT_BILL()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || over() == 0.0)).on_press(move || cx.emit(DetentionTimerEvent::Bill(charge())))
                )
        })
    })
}
