//! 1138 DangerZone: the actions that cannot be undone, fenced apart: archive the workspace after a confirm, and delete it by typing its name and holding a key. (compose ffc44666)

use ely_nsh_base::{CalloutVariant, DividerVariant, HoldButtonVariant, InlineConfirmVariant, PanelVariant, Size, TextVariant, callout, divider, hold_button, inline_confirm, panel, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DangerZone`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DangerZoneProps {
    /// The workspace's name, typed to delete it.
    #[prop(default)]
    pub workspace: Prop<SharedString>,
    /// An alarm or plain confirm.
    #[prop(default)]
    pub variant: Prop<DangerZoneVariant>,
}

/// The looks of [`DangerZone`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DangerZoneVariant {
    /// Alarm.
    #[default]
    Danger,
    /// Plain.
    Plain,
}

/// What a [`DangerZone`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DangerZoneEvent {
    /// Archiving was confirmed.
    Archive,
    /// Deleting was confirmed.
    Delete,
}

/// the actions that cannot be undone, fenced apart: archive the workspace after a confirm, and delete it by typing its name and holding a key.
#[component]
pub fn DangerZone(props: DangerZoneProps, cx: Scope<DangerZoneEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(String::new());
            panel().title(copy::DZ_TITLE()).meta(copy::DZ_META()).variant(PanelVariant::Ruled)
                .child(
                    callout().title(copy::DZ_WARN()).body(copy::DZ_WARN_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    text().text(copy::DZ_ARCHIVE_BODY()).variant(TextVariant::Muted)
                )
                .child(
                    inline_confirm().action(copy::DZ_ARCHIVE()).prompt(copy::DZ_ARCHIVE_ASK()).confirm(copy::DZ_YES()).cancel(copy::DZ_NO()).done(copy::DZ_ARCHIVED()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { DangerZoneVariant::Danger => InlineConfirmVariant::Danger, DangerZoneVariant::Plain => InlineConfirmVariant::Plain }))
                        .on_confirm(move || cx.emit(DangerZoneEvent::Archive))
                )
                .child(
                    divider().variant(DividerVariant::Heavy)
                )
                .child(
                    text_field().label(Prop::bind(move || SharedString::from(copy::DZ_TYPE().replace("{name}", &props.workspace.get())))).size(Size::Small).on_change(move |v: &String| typed.set(v.clone()))
                )
                .child(
                    hold_button().label(copy::DZ_DELETE()).variant(HoldButtonVariant::Erase).disabled(Prop::bind(move || typed.get() != props.workspace.get().as_ref())).on_confirm(move || cx.emit(DangerZoneEvent::Delete))
                )
        })
    })
}
