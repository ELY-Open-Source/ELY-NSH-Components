//! 0662 PickupCodeCard: collecting in store: the pickup code as a QR and large digits, the store and its hours, and how long the order is held. (compose bb3b4726)

use ely_nsh_base::{CountdownVariant, PanelVariant, QrCodeVariant, SegmentDisplayVariant, Size, TextVariant, countdown, panel, qr_code, segment_display, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PickupCodeCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PickupCodeCardProps {
    /// The pickup code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The store.
    #[prop(default)]
    pub store: Prop<SharedString>,
    /// The store's hours.
    #[prop(default)]
    pub hours: Prop<SharedString>,
    /// When the hold ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub held: Prop<f64>,
    /// An ink or accent code.
    #[prop(default)]
    pub variant: Prop<PickupCodeCardVariant>,
    /// The code's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PickupCodeCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PickupCodeCardVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// collecting in store: the pickup code as a QR and large digits, the store and its hours, and how long the order is held.
#[component]
pub fn PickupCodeCard(props: PickupCodeCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PK_TITLE()).meta(props.store).variant(PanelVariant::Ruled)
                .child(
                    qr_code().value(props.code).label(copy::PK_QR()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { PickupCodeCardVariant::Ink => QrCodeVariant::Ink, PickupCodeCardVariant::Accent => QrCodeVariant::Accent }))
                )
                .child(
                    segment_display().label(copy::PK_CODE()).value(props.code).places(6).variant(SegmentDisplayVariant::Lcd).size(props.size)
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(move || SharedString::from(copy::PK_HOURS().replace("{hours}", &props.hours.get()))))
                )
                .child(
                    countdown().label(copy::PK_HELD()).target(props.held).units(split(copy::PK_UNITS())).done(copy::PK_EXPIRED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
