//! 0447 AuditTrailTable: every change to the account: who did what and when, filtered by kind, earlier entries loaded on demand. (compose b5d59089)

use ely_nsh_base::{ActivityLogVariant, activity_log};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AuditTrailTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AuditTrailTableProps {
    /// Who acted, per entry.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What they did.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The kind per entry, one of the filter words after the first.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// When, per entry.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Ledger or lines.
    #[prop(default)]
    pub variant: Prop<AuditTrailTableVariant>,
}

/// The looks of [`AuditTrailTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AuditTrailTableVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Plain lines.
    Lines,
}

/// What a [`AuditTrailTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AuditTrailTableEvent {
    /// Earlier entries were asked for.
    Earlier,
}

/// every change to the account: who did what and when, filtered by kind, earlier entries loaded on demand.
#[component]
pub fn AuditTrailTable(props: AuditTrailTableProps, cx: Scope<AuditTrailTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            activity_log().label(copy::AU_TITLE()).actors(props.actors).actions(props.actions).kinds(props.kinds).times(props.times).labels(ely_nsh_base::copy::parts(copy::AU_LABELS()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                .variant(Prop::bind(move || match props.variant.get() { AuditTrailTableVariant::Ledger => ActivityLogVariant::Ledger, AuditTrailTableVariant::Lines => ActivityLogVariant::Lines }))
                .on_earlier(move || cx.emit(AuditTrailTableEvent::Earlier))
        })
    })
}
