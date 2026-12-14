//! 1190 RollbackDialog: rolling back a release: a key that opens a dialog with the version live now, the earlier versions to pick from with their dates, a warning, and a hold-to-confirm key. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DialogVariant, HoldButtonVariant, RadioGroupVariant, Size, StackVariant, button, callout, dialog, hold_button, radio_group, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RollbackDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RollbackDialogProps {
    /// The version live now.
    #[prop(default)]
    pub current: Prop<SharedString>,
    /// Earlier versions, newest first.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// When each went out.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Outline or destructive dialog.
    #[prop(default)]
    pub variant: Prop<RollbackDialogVariant>,
}

/// The looks of [`RollbackDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RollbackDialogVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Destructive.
    Destructive,
}

/// What a [`RollbackDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RollbackDialogEvent {
    /// A rollback to this version was confirmed.
    #[args(version)]
    Rollback(u32),
}

/// rolling back a release: a key that opens a dialog with the version live now, the earlier versions to pick from with their dates, a warning, and a hold-to-confirm key.
#[component]
pub fn RollbackDialog(props: RollbackDialogProps, cx: Scope<RollbackDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    button().label(copy::RB_OPEN()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || open.set(true))
                )
                .child(
                    dialog().open(Prop::bind(move || open.get())).title(copy::RB_TITLE()).size(Size::Small).on_close(move || open.set(false))
                        .variant(Prop::bind(move || match props.variant.get() { RollbackDialogVariant::Outline => DialogVariant::Outline, RollbackDialogVariant::Destructive => DialogVariant::Destructive }))
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::RB_LIVE().replace("{version}", &props.current.get()))))
                        )
                        .child(
                            radio_group().label(copy::RB_PICK()).items(props.versions).hints(props.dates).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::List).size(Size::Small).on_change(move |i: &u32| pick.set(*i))
                        )
                        .child(
                            callout().title(copy::RB_WARN()).body(copy::RB_WARN_BODY()).variant(CalloutVariant::Warning)
                        )
                        .child(
                            hold_button().label(copy::RB_HOLD()).variant(HoldButtonVariant::Erase).size(Size::Small).on_confirm(move || { open.set(false); cx.emit(RollbackDialogEvent::Rollback(pick.get())) })
                        )
                )
        })
    })
}
