//! 0787 LockerPickupCode: the code to open a parcel locker: big digits, the same as a QR code for the locker's reader, the locker named, the time left to collect, and a key to copy it. (compose ad5a89da)

use ely_nsh_base::{CardVariant, CopyButtonVariant, CountdownVariant, QrCodeVariant, SegmentDisplayVariant, Size, card, copy_button, countdown, qr_code, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LockerPickupCode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LockerPickupCodeProps {
    /// The pickup code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The locker and compartment.
    #[prop(default)]
    pub locker: Prop<SharedString>,
    /// When the code lapses, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub expires: Prop<f64>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<LockerPickupCodeVariant>,
}

/// The looks of [`LockerPickupCode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LockerPickupCodeVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`LockerPickupCode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LockerPickupCodeEvent {
    /// The code was copied.
    Copy,
}

/// the code to open a parcel locker: big digits, the same as a QR code for the locker's reader, the locker named, the time left to collect, and a key to copy it.
#[component]
pub fn LockerPickupCode(props: LockerPickupCodeProps, cx: Scope<LockerPickupCodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.locker).meta(copy::LK_TITLE()).variant(CardVariant::Ink)
                .child(
                    segment_display().label(copy::LK_CODE()).value(props.code).places(6)
                        .variant(Prop::bind(move || match props.variant.get() { LockerPickupCodeVariant::Led => SegmentDisplayVariant::Led, LockerPickupCodeVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    qr_code().value(props.code).label(copy::LK_QR()).variant(QrCodeVariant::Ink)
                )
                .child(
                    countdown().label(copy::LK_LEFT()).target(props.expires).units(split(copy::LK_UNITS())).done(copy::LK_LAPSED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    copy_button().value(props.code).label(copy::LK_COPY()).variant(CopyButtonVariant::Outline).on_copy(move || cx.emit(LockerPickupCodeEvent::Copy))
                )
        })
    })
}
