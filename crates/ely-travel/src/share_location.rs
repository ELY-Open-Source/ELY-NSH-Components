//! 1823 ShareLocation: sharing where the user is: a code to scan, how long to share for, a key to copy the link, and when sharing stops. (compose f117ead0)

use ely_nsh_base::{CopyButtonVariant, CountdownVariant, QrCodeVariant, SegmentedControlVariant, StackVariant, copy_button, countdown, qr_code, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShareLocation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShareLocationProps {
    /// The location link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// When sharing stops, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub until: Prop<f64>,
    /// How long: 0 15 minutes, 1 an hour, 2 until turned off.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ink or accent code.
    #[prop(default)]
    pub variant: Prop<ShareLocationVariant>,
}

/// The looks of [`ShareLocation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShareLocationVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`ShareLocation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShareLocationEvent {
    /// How long changed.
    #[args(choice)]
    Duration(u32),
    /// The link was copied.
    Copy,
}

/// sharing where the user is: a code to scan, how long to share for, a key to copy the link, and when sharing stops.
#[component]
pub fn ShareLocation(props: ShareLocationProps, cx: Scope<ShareLocationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    qr_code().value(props.link).label(copy::SL_QR()).caption(copy::SL_SCAN())
                        .variant(Prop::bind(move || match props.variant.get() { ShareLocationVariant::Ink => QrCodeVariant::Ink, ShareLocationVariant::Accent => QrCodeVariant::Accent }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_control().label(copy::SL_FOR()).items(split(copy::SL_DURATIONS())).value(props.value).variant(SegmentedControlVariant::Outline)
                                .on_change(move |i: &u32| cx.emit(ShareLocationEvent::Duration(*i)))
                        )
                        .child(
                            copy_button().value(props.link).label(copy::SL_COPY()).variant(CopyButtonVariant::Outline).on_copy(move || cx.emit(ShareLocationEvent::Copy))
                        )
                        .child(
                            countdown().label(copy::SL_ENDS()).target(props.until).units(split(copy::SL_UNITS())).done(copy::SL_STOPPED()).variant(CountdownVariant::Inline)
                        )
                )
        })
    })
}
