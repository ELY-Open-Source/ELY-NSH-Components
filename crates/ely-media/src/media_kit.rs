//! 2032 MediaKit: a creator's press kit: the audience numbers in a strip, the rates by format, the logo files to download, and a code linking to it. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, KpiStripVariant, QrCodeVariant, Size, StackVariant, button, description_list, kpi_strip, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MediaKit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaKitProps {
    /// The audience numbers.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The formats on offer.
    #[prop(default)]
    pub formats: Prop<Vec<SharedString>>,
    /// Each format's rate.
    #[prop(default)]
    pub rates: Prop<Vec<SharedString>>,
    /// The kit's link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// A strip or ink.
    #[prop(default)]
    pub variant: Prop<MediaKitVariant>,
}

/// The looks of [`MediaKit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaKitVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`MediaKit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaKitEvent {
    /// The kit was downloaded.
    Download,
}

/// a creator's press kit: the audience numbers in a strip, the rates by format, the logo files to download, and a code linking to it.
#[component]
pub fn MediaKit(props: MediaKitProps, cx: Scope<MediaKitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::MK_AUDIENCE()).items(split(copy::MK_FIGURES())).values(props.figures)
                        .variant(Prop::bind(move || match props.variant.get() { MediaKitVariant::Strip => KpiStripVariant::Strip, MediaKitVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    description_list().title(copy::MK_RATES()).terms(props.formats).details(props.rates).variant(DescriptionListVariant::Cells)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            qr_code().value(props.link).label(copy::MK_QR()).caption(props.link).variant(QrCodeVariant::Ink).size(Size::Small)
                        )
                        .child(
                            button().label(copy::MK_DOWNLOAD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(MediaKitEvent::Download))
                        )
                )
        })
    })
}
