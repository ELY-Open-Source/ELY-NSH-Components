//! 0710 ProofOfDelivery: the proof a parcel arrived: the doorstep photo, who signed and when and where, a code to check it by and a key to download it. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, ImageVariant, PanelVariant, QrCodeVariant, StackVariant, button, description_list, image, panel, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProofOfDelivery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProofOfDeliveryProps {
    /// The doorstep photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// Delivered at, received by and the place.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The proof's reference.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// An ink or accent code.
    #[prop(default)]
    pub variant: Prop<ProofOfDeliveryVariant>,
}

/// The looks of [`ProofOfDelivery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProofOfDeliveryVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`ProofOfDelivery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProofOfDeliveryEvent {
    /// A copy was asked for.
    Download,
}

/// the proof a parcel arrived: the doorstep photo, who signed and when and where, a code to check it by and a key to download it.
#[component]
pub fn ProofOfDelivery(props: ProofOfDeliveryProps, cx: Scope<ProofOfDeliveryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PD_TITLE()).meta(props.code).variant(PanelVariant::Ruled)
                .child(
                    image().src(props.photo).alt(copy::PD_PHOTO()).fallback(copy::PD_NO_PHOTO()).ratio(1.5).variant(ImageVariant::Frame)
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            description_list().title(copy::PD_RECORD()).terms(split(copy::PD_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                        )
                        .child(
                            qr_code().value(props.code).label(copy::PD_CODE()).caption(props.code)
                                .variant(Prop::bind(move || match props.variant.get() { ProofOfDeliveryVariant::Ink => QrCodeVariant::Ink, ProofOfDeliveryVariant::Accent => QrCodeVariant::Accent }))
                        )
                )
                .child(
                    button().label(copy::PD_DOWNLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ProofOfDeliveryEvent::Download))
                )
        })
    })
}
