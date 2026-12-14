//! 1668 VoiceCommandOverlay: the voice assistant over the screen: the listening dots, what was heard so far, things to try, and a key to stop. (compose eaaaed5c)

use ely_nsh_base::{OverlayVariant, Size, StackVariant, list, overlay, stack, typing_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VoiceCommandOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VoiceCommandOverlayProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What was heard so far.
    #[prop(default)]
    pub heard: Prop<SharedString>,
    /// A dim or hatched backdrop.
    #[prop(default)]
    pub variant: Prop<VoiceCommandOverlayVariant>,
}

/// The looks of [`VoiceCommandOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VoiceCommandOverlayVariant {
    /// A dim backdrop.
    #[default]
    Dim,
    /// A hatched backdrop.
    Hatch,
}

/// What a [`VoiceCommandOverlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceCommandOverlayEvent {
    /// Stop was pressed.
    Stop,
}

/// the voice assistant over the screen: the listening dots, what was heard so far, things to try, and a key to stop.
#[component]
pub fn VoiceCommandOverlay(props: VoiceCommandOverlayProps, cx: Scope<VoiceCommandOverlayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            overlay().open(props.open).message(copy::VC_LISTENING()).detail(props.heard).dismiss(copy::VC_STOP())
                .variant(Prop::bind(move || match props.variant.get() { VoiceCommandOverlayVariant::Dim => OverlayVariant::Dim, VoiceCommandOverlayVariant::Hatch => OverlayVariant::Hatch }))
                .on_dismiss(move || cx.emit(VoiceCommandOverlayEvent::Stop))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            typing_indicator().names(vec![SharedString::from(copy::VC_NAME())]).labels(split(copy::VC_WORDS()))
                        )
                        .child(
                            list().label(copy::VC_TRY()).items(split(copy::VC_IDEAS())).size(Size::Small)
                        )
                )
        })
    })
}
