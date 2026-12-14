//! 1551 PackageDetection: a parcel seen at the door: a notice with the time and keys to view the clip or dismiss, beside the snapshot. (compose 7fde77d6)

use ely_nsh_base::{NotificationVariant, Size, StackVariant, notification, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PackageDetection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PackageDetectionProps {
    /// The snapshot.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Where the parcel was left.
    #[prop(default)]
    pub spot: Prop<SharedString>,
    /// When it was seen.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A card or row.
    #[prop(default)]
    pub variant: Prop<PackageDetectionVariant>,
}

/// The looks of [`PackageDetection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PackageDetectionVariant {
    /// A card.
    #[default]
    Card,
    /// A row.
    Row,
}

/// What a [`PackageDetection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PackageDetectionEvent {
    /// A key was pressed: 0 view clip, 1 mark collected.
    #[args(index)]
    Action(u32),
    /// The notice was dismissed.
    Dismiss,
}

/// a parcel seen at the door: a notice with the time and keys to view the clip or dismiss, beside the snapshot.
#[component]
pub fn PackageDetection(props: PackageDetectionProps, cx: Scope<PackageDetectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    thumbnail().src(props.src).label(copy::PD_SNAPSHOT()).announce(copy::PD_SNAPSHOT()).size(Size::Small)
                )
                .child(
                    notification().title(copy::PD_TITLE()).body(props.spot).time(props.time).actions(split(copy::PD_ACTIONS())).dismiss(copy::PD_DISMISS()).unread(copy::PD_UNREAD()).lit(true)
                        .variant(Prop::bind(move || match props.variant.get() { PackageDetectionVariant::Card => NotificationVariant::Card, PackageDetectionVariant::Row => NotificationVariant::Row }))
                        .on_action(move |i: &u32| cx.emit(PackageDetectionEvent::Action(*i)))
                        .on_dismiss(move || cx.emit(PackageDetectionEvent::Dismiss))
                )
        })
    })
}
