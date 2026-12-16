//! 0898 PrescriptionView: a prescription as issued: prescriber, date, medicine, directions, quantity and refills set out, its code for the pharmacy to scan, and a key to send it to a pharmacy. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, PanelVariant, QrCodeVariant, Size, StackVariant, button, description_list, panel, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PrescriptionView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PrescriptionViewProps {
    /// The prescription number.
    #[prop(default)]
    pub rx: Prop<SharedString>,
    /// Prescriber, date, medicine, directions, quantity, refills.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<PrescriptionViewVariant>,
}

/// The looks of [`PrescriptionView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PrescriptionViewVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`PrescriptionView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PrescriptionViewEvent {
    /// Sending it to a pharmacy was asked for.
    Send,
}

/// a prescription as issued: prescriber, date, medicine, directions, quantity and refills set out, its code for the pharmacy to scan, and a key to send it to a pharmacy.
#[component]
pub fn PrescriptionView(props: PrescriptionViewProps, cx: Scope<PrescriptionViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.rx).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            description_list().title(copy::PX_TITLE()).terms(split(copy::PX_TERMS())).details(props.details)
                                .variant(Prop::bind(move || match props.variant.get() { PrescriptionViewVariant::Rows => DescriptionListVariant::Rows, PrescriptionViewVariant::Cells => DescriptionListVariant::Cells }))
                        )
                        .child(
                            qr_code().value(props.rx).label(copy::PX_CODE()).caption(props.rx).variant(QrCodeVariant::Accent).size(Size::Small)
                        )
                )
                .child(
                    button().label(copy::PX_SEND()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PrescriptionViewEvent::Send))
                )
        })
    })
}
