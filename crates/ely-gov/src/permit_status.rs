//! 2424 PermitStatus: a permit's standing: its state in a badge, the days left of its term, its conditions, its barcode, and a renew key once it is no longer simply valid. (compose 13cd6e1b)

use ely_nsh_base::{BadgeVariant, BarcodeVariant, ButtonVariant, CardVariant, ProgressBarVariant, Size, badge, barcode, button, card, list, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PermitStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PermitStatusProps {
    /// The permit.
    #[prop(default)]
    pub permit: Prop<SharedString>,
    /// Its number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// 0 valid, 1 expiring, 2 expired, 3 suspended.
    #[prop(default)]
    pub state: Prop<u32>,
    /// Days left.
    #[prop(default)]
    pub left: Prop<u32>,
    /// Days in the term.
    #[prop(default)]
    pub term: Prop<u32>,
    /// The conditions attached.
    #[prop(default)]
    pub conditions: Prop<Vec<SharedString>>,
    /// An ink or plate barcode.
    #[prop(default)]
    pub variant: Prop<PermitStatusVariant>,
}

/// The looks of [`PermitStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PermitStatusVariant {
    /// An ink barcode.
    #[default]
    Ink,
    /// A plate barcode.
    Plate,
}

/// What a [`PermitStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PermitStatusEvent {
    /// Renew was pressed.
    Renew,
}

/// a permit's standing: its state in a badge, the days left of its term, its conditions, its barcode, and a renew key once it is no longer simply valid.
#[component]
pub fn PermitStatus(props: PermitStatusProps, cx: Scope<PermitStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            card().title(props.permit).meta(props.number).variant(CardVariant::Outline)
                .child(
                    badge().label(Prop::bind(move || nth(copy::PS_STATES(), props.state.get())))
                        .variant(Prop::bind(move || match props.state.get() { 0 => BadgeVariant::Ink, 1 => BadgeVariant::Accent, _ => BadgeVariant::Outline }))
                )
                .child(
                    progress_bar().label(copy::PS_LEFT()).value(Prop::bind(move || props.left.get() as f64 / props.term.get().max(1) as f64 * 100.0)).format(copy::PS_FORMAT()).variant(ProgressBarVariant::Scan)
                )
                .child(
                    list().label(copy::PS_CONDITIONS()).items(props.conditions).empty(copy::PS_NONE()).size(Size::Small)
                )
                .child(
                    barcode().value(props.number).label(copy::PS_CODE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PermitStatusVariant::Ink => BarcodeVariant::Ink, PermitStatusVariant::Plate => BarcodeVariant::Plate }))
                )
                .child(
                    button().label(copy::PS_RENEW()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.state.get() == 0)).on_press(move || cx.emit(PermitStatusEvent::Renew))
                )
        })
    })
}
