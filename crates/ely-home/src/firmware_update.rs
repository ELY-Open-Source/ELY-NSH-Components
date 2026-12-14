//! 1601 FirmwareUpdate: a firmware update: the version now and the new one, the release notes folded to a few lines, the install progress, and a key to install. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, CodeVariant, ProgressBarVariant, Size, StackVariant, button, code, progress_bar, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FirmwareUpdate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FirmwareUpdateProps {
    /// The version now and the new one, as shown.
    #[prop(default)]
    pub versions: Prop<SharedString>,
    /// The release notes.
    #[prop(default)]
    pub notes: Prop<SharedString>,
    /// The install progress, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Fill or scan bar.
    #[prop(default)]
    pub variant: Prop<FirmwareUpdateVariant>,
}

/// The looks of [`FirmwareUpdate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FirmwareUpdateVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A scan bar.
    Scan,
}

/// What a [`FirmwareUpdate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FirmwareUpdateEvent {
    /// Install was pressed.
    Install,
}

/// a firmware update: the version now and the new one, the release notes folded to a few lines, the install progress, and a key to install.
#[component]
pub fn FirmwareUpdate(props: FirmwareUpdateProps, cx: Scope<FirmwareUpdateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            code().text(props.versions).variant(CodeVariant::Ink)
                        )
                        .child(
                            button().label(copy::FU_INSTALL()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(FirmwareUpdateEvent::Install))
                        )
                )
                .child(
                    truncate().text(props.notes).lines(3).more(copy::FU_MORE()).less(copy::FU_LESS())
                )
                .child(
                    progress_bar().label(copy::FU_PROGRESS()).value(props.progress).format(copy::FU_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { FirmwareUpdateVariant::Fill => ProgressBarVariant::Fill, FirmwareUpdateVariant::Scan => ProgressBarVariant::Scan }))
                )
        })
    })
}
