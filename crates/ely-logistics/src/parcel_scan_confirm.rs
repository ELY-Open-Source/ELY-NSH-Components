//! 0782 ParcelScanConfirm: confirming the parcel at the door: scanned by camera or typed after its prefix, the parcel named on a badge once it matches the stop, then confirmed. (compose ad5a89da)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CameraCaptureVariant, StackVariant, badge, button, camera_capture, input_affix, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParcelScanConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParcelScanConfirmProps {
    /// The camera feed.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The waybill prefix.
    #[prop(default)]
    pub prefix: Prop<SharedString>,
    /// The parcel numbers for this stop.
    #[prop(default)]
    pub expected: Prop<Vec<SharedString>>,
    /// Photo or scan camera.
    #[prop(default)]
    pub variant: Prop<ParcelScanConfirmVariant>,
}

/// The looks of [`ParcelScanConfirm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParcelScanConfirmVariant {
    /// A scan camera.
    #[default]
    Scan,
    /// A photo camera.
    Photo,
}

/// What a [`ParcelScanConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParcelScanConfirmEvent {
    /// A scan was taken.
    Capture,
    /// The parcel was confirmed.
    #[args(parcel)]
    Confirm(String),
}

/// confirming the parcel at the door: scanned by camera or typed after its prefix, the parcel named on a badge once it matches the stop, then confirmed.
#[component]
pub fn ParcelScanConfirm(props: ParcelScanConfirmProps, cx: Scope<ParcelScanConfirmEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(String::new());
            let full = move || format!("{}{}", props.prefix.get(), typed.get().trim());
            let hit = move || props.expected.with(|e| e.iter().any(|x| x.as_ref() == full()));
            stack().variant(StackVariant::Column)
                .child(
                    camera_capture().label(copy::PC_CAMERA()).src(props.src).labels(ely_nsh_base::copy::parts(copy::PC_CONTROLS()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { ParcelScanConfirmVariant::Scan => CameraCaptureVariant::Scan, ParcelScanConfirmVariant::Photo => CameraCaptureVariant::Photo }))
                        .on_capture(move || cx.emit(ParcelScanConfirmEvent::Capture))
                )
                .child(
                    input_affix().label(copy::PC_MANUAL()).prefix(props.prefix).placeholder(copy::PC_MANUAL_HINT()).on_change(move |v: &String| typed.set(v.clone()))
                )
                .child(
                    badge().label(Prop::bind(move || SharedString::from(if hit() { copy::PC_MATCH() } else { copy::PC_NO_MATCH() }))).variant(Prop::bind(move || if hit() { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                )
                .child(
                    button().label(copy::PC_CONFIRM()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !hit())).on_press(move || cx.emit(ParcelScanConfirmEvent::Confirm(full())))
                )
        })
    })
}
