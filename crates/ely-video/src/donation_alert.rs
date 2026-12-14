//! 1495 DonationAlert: a tip coming in as a notice on stream, the least tip that raises one, and a chip to read the message aloud. (compose dd463052)

use ely_nsh_base::{NumberFieldVariant, NumberRange, Size, StackVariant, ToastVariant, ToggleChipVariant, number_field, stack, toast, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DonationAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DonationAlertProps {
    /// The notice shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Who tipped and how much, as shown.
    #[prop(default)]
    pub donor: Prop<SharedString>,
    /// Their message.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The least tip that raises a notice.
    #[prop(default)]
    pub minimum: Prop<f64>,
    /// Ink or snack notice.
    #[prop(default)]
    pub variant: Prop<DonationAlertVariant>,
}

/// The looks of [`DonationAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DonationAlertVariant {
    /// An ink notice.
    #[default]
    Ink,
    /// A snack bar.
    Snack,
}

/// What a [`DonationAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DonationAlertEvent {
    /// The notice closed.
    Close,
    /// The least tip changed.
    #[args(amount)]
    Minimum(f64),
    /// Reading aloud was switched.
    #[args(on)]
    Speak(bool),
}

/// a tip coming in as a notice on stream, the least tip that raises one, and a chip to read the message aloud.
#[component]
pub fn DonationAlert(props: DonationAlertProps, cx: Scope<DonationAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    toast().open(props.open).title(props.donor).body(props.message).dismiss(copy::DA_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { DonationAlertVariant::Ink => ToastVariant::Ink, DonationAlertVariant::Snack => ToastVariant::Snack }))
                        .on_close(move || cx.emit(DonationAlertEvent::Close))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::DA_MINIMUM()).value(props.minimum).range(NumberRange::new(1.0, 500.0, 1.0)).units(split(copy::DA_CURRENCY())).variant(NumberFieldVariant::Currency).size(Size::Small).on_change(move |v: &f64| cx.emit(DonationAlertEvent::Minimum(*v)))
                        )
                        .child(
                            toggle_chip().label(copy::DA_SPEAK()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(DonationAlertEvent::Speak(*v)))
                        )
                )
        })
    })
}
