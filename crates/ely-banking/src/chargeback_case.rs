//! 0543 ChargebackCase: a chargeback against a merchant: its status and a countdown to the reply deadline, what happened on a ledger, the evidence filed, a reply sent. (compose 4b766c6f)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CountdownVariant, FileListVariant, PanelVariant, Size, StackVariant, TimelineVariant, badge, button, countdown, file_list, panel, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargebackCase`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargebackCaseProps {
    /// The case status.
    #[prop(default)]
    pub status: Prop<SharedString>,
    /// The reply deadline, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub deadline: Prop<f64>,
    /// What happened, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each thing happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The evidence filed.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<ChargebackCaseVariant>,
}

/// The looks of [`ChargebackCase`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargebackCaseVariant {
    /// Ruled rows.
    #[default]
    Ledger,
    /// Stops on a rail.
    Rail,
}

/// What a [`ChargebackCase`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargebackCaseEvent {
    /// A reply was asked for.
    Respond,
    /// A file was opened.
    #[args(index)]
    Open(u32),
}

/// a chargeback against a merchant: its status and a countdown to the reply deadline, what happened on a ledger, the evidence filed, a reply sent.
#[component]
pub fn ChargebackCase(props: ChargebackCaseProps, cx: Scope<ChargebackCaseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CH_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(props.status).variant(BadgeVariant::Accent)
                        )
                        .child(
                            countdown().label(copy::CH_DEADLINE()).target(props.deadline).units(split(copy::CH_UNITS())).done(copy::CH_LATE()).variant(CountdownVariant::Inline).size(Size::Small)
                        )
                )
                .child(
                    timeline().label(copy::CH_HISTORY()).events(props.events).times(props.times).now(copy::CH_NOW()).current(Prop::bind(move || props.events.with(Vec::len).saturating_sub(1) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { ChargebackCaseVariant::Ledger => TimelineVariant::Ledger, ChargebackCaseVariant::Rail => TimelineVariant::Rail }))
                )
                .child(
                    file_list().label(copy::CH_EVIDENCE()).files(props.files).labels(ely_nsh_base::copy::parts_n(copy::CH_FILES(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileListVariant::Compact)
                        .on_open(move |i: &u32| cx.emit(ChargebackCaseEvent::Open(*i)))
                )
                .child(
                    button().label(copy::CH_RESPOND()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ChargebackCaseEvent::Respond))
                )
        })
    })
}
