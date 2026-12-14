//! 1791 BoardingPass: the boarding pass: the passenger, the flight, gate, seat and boarding time in cells, and the code to scan at the gate. (compose f117ead0)

use ely_nsh_base::{DescriptionListVariant, DividerVariant, FrameVariant, HeadingVariant, QrCodeVariant, StackVariant, description_list, divider, frame, heading, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BoardingPass`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BoardingPassProps {
    /// The passenger's name.
    #[prop(default)]
    pub passenger: Prop<SharedString>,
    /// Flight, gate, seat and boarding time, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// What the code holds.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Ink or accent code.
    #[prop(default)]
    pub variant: Prop<BoardingPassVariant>,
}

/// The looks of [`BoardingPass`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BoardingPassVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// the boarding pass: the passenger, the flight, gate, seat and boarding time in cells, and the code to scan at the gate.
#[component]
pub fn BoardingPass(props: BoardingPassProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::BP_TAG()).variant(FrameVariant::Ruler)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            heading().text(props.passenger).variant(HeadingVariant::Title)
                        )
                        .child(
                            description_list().terms(split(copy::BP_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                        )
                        .child(
                            divider().label(copy::BP_TEAR()).variant(DividerVariant::Dotted)
                        )
                        .child(
                            qr_code().value(props.code).label(copy::BP_LABEL()).caption(copy::BP_CAPTION())
                                .variant(Prop::bind(move || match props.variant.get() { BoardingPassVariant::Ink => QrCodeVariant::Ink, BoardingPassVariant::Accent => QrCodeVariant::Accent }))
                        )
                )
        })
    })
}
