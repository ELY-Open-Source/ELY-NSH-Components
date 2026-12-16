//! 2235 LabelPrinting: a label to print: the product and lot, the code as a barcode, how many copies, and a key to print them. (compose 247baaca)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, HeadingVariant, NumberFieldVariant, NumberRange, Size, StackVariant, TagVariant, barcode, button, heading, number_field, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabelPrinting`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabelPrintingProps {
    /// The product.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The lot.
    #[prop(default)]
    pub lot: Prop<SharedString>,
    /// The code to print.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Ink or a plate.
    #[prop(default)]
    pub variant: Prop<LabelPrintingVariant>,
}

/// The looks of [`LabelPrinting`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabelPrintingVariant {
    /// Ink.
    #[default]
    Ink,
    /// A plate.
    Plate,
}

/// What a [`LabelPrinting`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabelPrintingEvent {
    /// The labels were printed.
    #[args(copies)]
    Print(f64),
}

/// a label to print: the product and lot, the code as a barcode, how many copies, and a key to print them.
#[component]
pub fn LabelPrinting(props: LabelPrintingProps, cx: Scope<LabelPrintingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let copies = signal(1.0f64);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.product).variant(HeadingVariant::Section)
                        )
                        .child(
                            tag().label(props.lot).variant(TagVariant::Outline).size(Size::Small)
                        )
                )
                .child(
                    barcode().value(props.code).label(Prop::bind(move || SharedString::from(copy::LP_CODE().replace("{code}", &props.code.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { LabelPrintingVariant::Ink => BarcodeVariant::Ink, LabelPrintingVariant::Plate => BarcodeVariant::Plate }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::LP_COPIES()).value(Prop::bind(move || copies.get())).range(NumberRange::new(1.0, 999.0, 1.0)).variant(NumberFieldVariant::Stepper).size(Size::Small).on_change(move |v: &f64| copies.set(*v))
                        )
                        .child(
                            button().label(copy::LP_PRINT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LabelPrintingEvent::Print(copies.get_untracked())))
                        )
                )
        })
    })
}
