//! 1430 IngestCard: a camera card to offload: the card with its fill, what is on it, a box to verify checksums, and a key to offload. (compose dd463052)

use ely_nsh_base::{ButtonVariant, CardVariant, ProgressBarVariant, Size, button, card, checkbox, description_list, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IngestCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IngestCardProps {
    /// The card name.
    #[prop(default)]
    pub card: Prop<SharedString>,
    /// How full the card is, 0 to 100.
    #[prop(default)]
    pub used: Prop<f64>,
    /// The clips, size and camera, as shown.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Checksums are verified.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<IngestCardVariant>,
}

/// The looks of [`IngestCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IngestCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// A railed card.
    Rail,
}

/// What a [`IngestCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IngestCardEvent {
    /// Verifying was switched.
    #[args(on)]
    Verify(bool),
    /// Offload was pressed.
    Offload,
}

/// a camera card to offload: the card with its fill, what is on it, a box to verify checksums, and a key to offload.
#[component]
pub fn IngestCard(props: IngestCardProps, cx: Scope<IngestCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.card).meta(copy::IC_META()).variant(Prop::bind(move || match props.variant.get() { IngestCardVariant::Outline => CardVariant::Outline, IngestCardVariant::Rail => CardVariant::Rail }))
                .child(
                    progress_bar().label(copy::IC_USED()).value(props.used).format(copy::IC_PERCENT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                )
                .child(
                    description_list().title(copy::IC_FACTS()).terms(split(copy::IC_TERMS())).details(props.facts)
                )
                .child(
                    checkbox().label(copy::IC_VERIFY()).hint(copy::IC_VERIFY_HINT()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(IngestCardEvent::Verify(*v)))
                )
                .child(
                    button().label(copy::IC_OFFLOAD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(IngestCardEvent::Offload))
                )
        })
    })
}
