//! 1233 BackupRestore: backups of a database: the schedule and a key to back up now, the backups on a rail with when and how big, and a confirm before restoring the chosen one. (compose 849b3d11)

use ely_nsh_base::{AlertDialogVariant, ButtonVariant, Size, StackVariant, TextVariant, TimelineVariant, alert_dialog, button, stack, text, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BackupRestore`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BackupRestoreProps {
    /// The backups, oldest first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each was taken.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// How big each is.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// When backups run.
    #[prop(default)]
    pub schedule: Prop<SharedString>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<BackupRestoreVariant>,
}

/// The looks of [`BackupRestore`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BackupRestoreVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`BackupRestore`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BackupRestoreEvent {
    /// A backup now was asked for.
    Backup,
    /// A restore was confirmed.
    #[args(backup)]
    Restore(u32),
}

/// backups of a database: the schedule and a key to back up now, the backups on a rail with when and how big, and a confirm before restoring the chosen one.
#[component]
pub fn BackupRestore(props: BackupRestoreProps, cx: Scope<BackupRestoreEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ask = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::BK_SCHEDULE().replace("{when}", &props.schedule.get()))))
                        )
                        .child(
                            button().label(copy::BK_NOW()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(BackupRestoreEvent::Backup))
                        )
                )
                .child(
                    timeline().label(copy::BK_LABEL()).events(props.names).times(props.times).details(props.sizes).now(copy::BK_LATEST())
                        .current(Prop::bind(move || props.names.with(|n| n.len().saturating_sub(1)) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { BackupRestoreVariant::Rail => TimelineVariant::Rail, BackupRestoreVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| ask.set(Some(*i)))
                )
                .child(
                    alert_dialog().open(Prop::bind(move || ask.get().is_some())).title(copy::BK_ASK()).body(copy::BK_ASK_BODY()).confirm(copy::BK_YES()).cancel(copy::BK_NO()).variant(AlertDialogVariant::Danger)
                        .on_confirm(move || { if let Some(i) = ask.get() { cx.emit(BackupRestoreEvent::Restore(i)) } ask.set(None) })
                        .on_cancel(move || ask.set(None))
                )
        })
    })
}
