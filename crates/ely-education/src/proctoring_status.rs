//! 0980 ProctoringStatus: what a remotely watched test can see: the webcam view, lamps for camera, microphone, screen share and identity check, the connection strength, and a key to call for help. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, SignalBarsVariant, Size, StackVariant, VideoFrameVariant, button, led_indicator, signal_bars, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProctoringStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProctoringStatusProps {
    /// The webcam view.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The four checks that pass: camera, microphone, screen, identity.
    #[prop(default)]
    pub checks: Prop<Vec<u32>>,
    /// Connection bars, 0 to 4.
    #[prop(default)]
    pub signal: Prop<u32>,
    /// Accent or signal lamps.
    #[prop(default)]
    pub variant: Prop<ProctoringStatusVariant>,
}

/// The looks of [`ProctoringStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProctoringStatusVariant {
    /// Accent lamps.
    #[default]
    Accent,
    /// Signal lamps.
    Signal,
}

/// What a [`ProctoringStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProctoringStatusEvent {
    /// Help was asked for.
    Help,
}

/// what a remotely watched test can see: the webcam view, lamps for camera, microphone, screen share and identity check, the connection strength, and a key to call for help.
#[component]
pub fn ProctoringStatus(props: ProctoringStatusProps, cx: Scope<ProctoringStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::PS_CHECKS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            let lamps = dynamic(move || {
                let look = match props.variant.get() { ProctoringStatusVariant::Accent => LedIndicatorVariant::Accent, ProctoringStatusVariant::Signal => LedIndicatorVariant::Signal };
                let ok = props.checks.get();
                stack().variant(StackVariant::Row)
                    .children(names.clone().into_iter().enumerate().map(move |(i, n)| led_indicator().label(n).lit(ok.contains(&(i as u32))).on(copy::PS_OK()).off(copy::PS_LOST()).variant(look).size(Size::Small)))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(copy::PS_CAMERA()).timecode(copy::PS_TIMECODE()).live(copy::PS_LIVE()).paused(copy::PS_PAUSED()).play(copy::PS_PLAY()).pause(copy::PS_PAUSE()).variant(VideoFrameVariant::Bare)
                )
                .child(
                    lamps
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::PS_SIGNAL()).value(props.signal).total(4).labels(vec![SharedString::from(copy::PS_BARS())]).variant(SignalBarsVariant::Ink).size(Size::Small)
                        )
                        .child(
                            button().label(copy::PS_HELP()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ProctoringStatusEvent::Help))
                        )
                )
        })
    })
}
