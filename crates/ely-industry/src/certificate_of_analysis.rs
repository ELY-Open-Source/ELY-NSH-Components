//! 2255 CertificateOfAnalysis: a certificate of analysis: the product and lot, each test with its specification and result, a code to verify it, and a key to download it. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, DataTableVariant, HeadingVariant, QrCodeVariant, Size, StackVariant, button, data_table, heading, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CertificateOfAnalysis`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CertificateOfAnalysisProps {
    /// The product.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The lot.
    #[prop(default)]
    pub lot: Prop<SharedString>,
    /// Each test: test, method, specification, result.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The verification link.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Ink or accent code.
    #[prop(default)]
    pub variant: Prop<CertificateOfAnalysisVariant>,
}

/// The looks of [`CertificateOfAnalysis`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CertificateOfAnalysisVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`CertificateOfAnalysis`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CertificateOfAnalysisEvent {
    /// The certificate was downloaded.
    Download,
}

/// a certificate of analysis: the product and lot, each test with its specification and result, a code to verify it, and a key to download it.
#[component]
pub fn CertificateOfAnalysis(props: CertificateOfAnalysisProps, cx: Scope<CertificateOfAnalysisEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.product).index(Prop::bind(move || SharedString::from(copy::CF_LOT().replace("{lot}", &props.lot.get())))).variant(HeadingVariant::Title)
                )
                .child(
                    data_table().label(copy::CF_RESULTS()).columns(split(copy::CF_COLUMNS())).rows(props.rows).empty(copy::CF_EMPTY()).sort(copy::CF_SORT()).size(Size::Small).variant(DataTableVariant::Striped)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            qr_code().value(props.code).label(copy::CF_VERIFY()).caption(copy::CF_SCAN()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { CertificateOfAnalysisVariant::Ink => QrCodeVariant::Ink, CertificateOfAnalysisVariant::Accent => QrCodeVariant::Accent }))
                        )
                        .child(
                            button().label(copy::CF_DOWNLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(CertificateOfAnalysisEvent::Download))
                        )
                )
        })
    })
}
