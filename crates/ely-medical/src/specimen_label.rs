//! 0875 SpecimenLabel: the label on a specimen tube: the accession number on a screen and as a barcode, the patient, test and collection time on a strip, and a key to print it. (compose 7c58d73b)

use ely_nsh_base::{BarcodeVariant, IconButtonVariant, IconGlyph, MonoReadoutVariant, StackVariant, barcode, icon_button, kpi_strip, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpecimenLabel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpecimenLabelProps {
    /// The accession number.
    #[prop(default)]
    pub accession: Prop<SharedString>,
    /// Patient, birth date, test, collected.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Ink or plate barcode.
    #[prop(default)]
    pub variant: Prop<SpecimenLabelVariant>,
}

/// The looks of [`SpecimenLabel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpecimenLabelVariant {
    /// An ink barcode.
    #[default]
    Ink,
    /// A plate barcode.
    Plate,
}

/// What a [`SpecimenLabel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpecimenLabelEvent {
    /// Printing was asked for.
    Print,
}

/// the label on a specimen tube: the accession number on a screen and as a barcode, the patient, test and collection time on a strip, and a key to print it.
#[component]
pub fn SpecimenLabel(props: SpecimenLabelProps, cx: Scope<SpecimenLabelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::SX_ACCESSION()).value(props.accession).variant(MonoReadoutVariant::Lcd)
                )
                .child(
                    barcode().value(props.accession).label(copy::SX_BARCODE())
                        .variant(Prop::bind(move || match props.variant.get() { SpecimenLabelVariant::Ink => BarcodeVariant::Ink, SpecimenLabelVariant::Plate => BarcodeVariant::Plate }))
                )
                .child(
                    kpi_strip().label(copy::SX_LABEL()).items(split(copy::SX_FIELDS())).values(props.details)
                )
                .child(
                    icon_button().glyph(IconGlyph::ArrowRight).label(copy::SX_PRINT()).variant(IconButtonVariant::Primary).on_press(move || cx.emit(SpecimenLabelEvent::Print))
                )
        })
    })
}
