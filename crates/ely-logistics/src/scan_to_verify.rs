//! 0731 ScanToVerify: checking items by scanning them: the camera in scan mode, a lamp lit when the last code was expected, the count against what is due and the codes read so far. (compose ad5a89da)

use ely_nsh_base::{CalloutVariant, CameraCaptureVariant, CounterVariant, LedIndicatorVariant, ListVariant, Size, StackVariant, callout, camera_capture, counter, led_indicator, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScanToVerify`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScanToVerifyProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The codes due.
    #[prop(default)]
    pub expected: Prop<Vec<SharedString>>,
    /// The codes read so far, last last.
    #[prop(default)]
    pub scanned: Prop<Vec<SharedString>>,
    /// Cells or ink count.
    #[prop(default)]
    pub variant: Prop<ScanToVerifyVariant>,
}

/// The looks of [`ScanToVerify`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScanToVerifyVariant {
    /// A cell counter.
    #[default]
    Cells,
    /// An ink counter.
    Ink,
}

/// What a [`ScanToVerify`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScanToVerifyEvent {
    /// A scan was taken.
    Capture,
}

/// checking items by scanning them: the camera in scan mode, a lamp lit when the last code was expected, the count against what is due and the codes read so far.
#[component]
pub fn ScanToVerify(props: ScanToVerifyProps, cx: Scope<ScanToVerifyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let good = move || props.scanned.with(|s| s.last().map(|c| props.expected.with(|e| e.contains(c))).unwrap_or(false));
            let wrong = dynamic(move || if props.scanned.with(|s| s.is_empty()) || good() { stack().into_element() } else {
                callout().title(copy::SV_WRONG()).body(props.scanned.with(|s| s.last().cloned().unwrap_or_default())).variant(CalloutVariant::Warning).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::SV_CAMERA()).src(props.src).labels(split(copy::SV_CONTROLS())).variant(CameraCaptureVariant::Scan)
                        .on_capture(move || cx.emit(ScanToVerifyEvent::Capture))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::SV_MATCH()).lit(Prop::bind(good)).on(copy::SV_YES()).off(copy::SV_NO()).variant(LedIndicatorVariant::Signal)
                        )
                        .child(
                            counter().label(copy::SV_COUNT()).value(Prop::bind(move || props.scanned.with(|s| s.len()) as u32)).places(3)
                                .variant(Prop::bind(move || match props.variant.get() { ScanToVerifyVariant::Cells => CounterVariant::Cells, ScanToVerifyVariant::Ink => CounterVariant::Ink }))
                        )
                )
                .child(
                    wrong
                )
                .child(
                    list().label(copy::SV_READ()).items(props.scanned).empty(copy::SV_NONE()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
