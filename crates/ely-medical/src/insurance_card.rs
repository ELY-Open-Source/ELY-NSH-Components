//! 0825 InsuranceCard: a health insurance card on screen: the insurer, the member, their member and group numbers, the member number as a barcode for the desk, and a key to copy it. (compose 7c58d73b)

use ely_nsh_base::{BarcodeVariant, DescriptionListVariant, PanelVariant, barcode, copy_button, description_list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InsuranceCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InsuranceCardProps {
    /// The insurer.
    #[prop(default)]
    pub insurer: Prop<SharedString>,
    /// The member's name.
    #[prop(default)]
    pub member: Prop<SharedString>,
    /// The member number.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// The group number.
    #[prop(default)]
    pub group: Prop<SharedString>,
    /// Ink or plate barcode.
    #[prop(default)]
    pub variant: Prop<InsuranceCardVariant>,
}

/// The looks of [`InsuranceCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InsuranceCardVariant {
    /// An ink barcode.
    #[default]
    Ink,
    /// A plate barcode.
    Plate,
}

/// What a [`InsuranceCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InsuranceCardEvent {
    /// The member number was copied.
    Copy,
}

/// a health insurance card on screen: the insurer, the member, their member and group numbers, the member number as a barcode for the desk, and a key to copy it.
#[component]
pub fn InsuranceCard(props: InsuranceCardProps, cx: Scope<InsuranceCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.insurer).variant(PanelVariant::Ink)
                .child(
                    description_list().title(copy::IC_TITLE()).terms(split(copy::IC_TERMS())).details(Prop::bind(move || vec![props.member.get(), props.id.get(), props.group.get()])).variant(DescriptionListVariant::Cells)
                )
                .child(
                    barcode().value(props.id).label(copy::IC_BARCODE())
                        .variant(Prop::bind(move || match props.variant.get() { InsuranceCardVariant::Ink => BarcodeVariant::Ink, InsuranceCardVariant::Plate => BarcodeVariant::Plate }))
                )
                .child(
                    copy_button().value(props.id).label(copy::IC_COPY()).on_copy(move || cx.emit(InsuranceCardEvent::Copy))
                )
        })
    })
}
