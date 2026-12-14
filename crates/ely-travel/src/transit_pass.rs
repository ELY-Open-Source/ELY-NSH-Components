//! 1756 TransitPass: the pass to scan at the gate: a QR code with the holder under it, the time it stays valid, and a line to turn the screen up. (compose f117ead0)

use ely_nsh_base::{CountdownVariant, FrameVariant, QrCodeVariant, Size, StackVariant, TextVariant, countdown, frame, qr_code, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransitPass`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransitPassProps {
    /// What the QR code holds.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Who the pass is for.
    #[prop(default)]
    pub holder: Prop<SharedString>,
    /// When it stops working, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub until: Prop<f64>,
    /// Ink or accent code.
    #[prop(default)]
    pub variant: Prop<TransitPassVariant>,
}

/// The looks of [`TransitPass`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransitPassVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// the pass to scan at the gate: a QR code with the holder under it, the time it stays valid, and a line to turn the screen up.
#[component]
pub fn TransitPass(props: TransitPassProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::TP_TAG()).variant(FrameVariant::Bracket)
                .child(
                    stack().variant(StackVariant::Center)
                        .child(
                            qr_code().value(props.code).label(copy::TP_LABEL()).caption(props.holder).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { TransitPassVariant::Ink => QrCodeVariant::Ink, TransitPassVariant::Accent => QrCodeVariant::Accent }))
                        )
                        .child(
                            countdown().label(copy::TP_VALID()).target(props.until).units(split(copy::TP_UNITS())).done(copy::TP_EXPIRED()).variant(CountdownVariant::Segments)
                        )
                        .child(
                            text().text(copy::TP_BRIGHT()).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
