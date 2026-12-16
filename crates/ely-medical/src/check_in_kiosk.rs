//! 0843 CheckInKiosk: checking in at a kiosk: by booking code typed in cells or by scanning the code from the confirmation, then the last name to match, and a check-in key once both are in. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, CameraCaptureVariant, OtpInputVariant, PanelVariant, Size, button, camera_capture, otp_input, panel, segmented_control, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CheckInKiosk`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CheckInKioskProps {
    /// The scanner's camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Code or pin cells.
    #[prop(default)]
    pub variant: Prop<CheckInKioskVariant>,
    /// The cells' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CheckInKiosk`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckInKioskVariant {
    /// Code cells.
    #[default]
    Code,
    /// Pin cells.
    Pin,
}

/// What a [`CheckInKiosk`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckInKioskEvent {
    /// Check-in was asked for.
    #[args(code, name)]
    CheckIn(String, String),
    /// A scan was taken.
    Scan,
}

/// checking in at a kiosk: by booking code typed in cells or by scanning the code from the confirmation, then the last name to match, and a check-in key once both are in.
#[component]
pub fn CheckInKiosk(props: CheckInKioskProps, cx: Scope<CheckInKioskEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let way = signal(0u32);
            let code = signal(String::new());
            let name = signal(String::new());
            let entry = dynamic(move || if way.get() == 1 {
                camera_capture().label(copy::CK_CAMERA()).src(props.src.get()).labels(split(copy::CK_CONTROLS())).variant(CameraCaptureVariant::Scan).on_capture(move || cx.emit(CheckInKioskEvent::Scan)).into_element()
            } else {
                otp_input().label(copy::CK_CODE()).value(SharedString::from(code.get())).length(6).size(props.size.get())
                    .variant(match props.variant.get() { CheckInKioskVariant::Code => OtpInputVariant::Code, CheckInKioskVariant::Pin => OtpInputVariant::Pin })
                    .on_change(move |v: &String| code.set(v.clone())).into_element()
            });
            panel().title(copy::CK_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::CK_WAY()).items(split(copy::CK_WAYS())).value(Prop::bind(move || way.get())).on_change(move |i: &u32| way.set(*i)).size(Size::Large)
                )
                .child(
                    entry
                )
                .child(
                    text_field().label(copy::CK_NAME()).placeholder(copy::CK_NAME_HINT()).size(Size::Large).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    button().label(copy::CK_CHECK_IN()).variant(ButtonVariant::Primary).size(Size::Large)
                        .disabled(Prop::bind(move || name.with(|n| n.trim().is_empty()) || (way.get() == 0 && code.with(|c| c.len() < 6))))
                        .on_press(move || cx.emit(CheckInKioskEvent::CheckIn(code.get(), name.get())))
                )
        })
    })
}
