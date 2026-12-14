//! 1698 CableLockStatus: the charge cable lock: whether it is locked, a switch to keep it locked after charging, and a key held to release it. (compose eaaaed5c)

use ely_nsh_base::{HoldButtonVariant, PanelVariant, SegmentedControlVariant, Size, StatusDotVariant, hold_button, panel, segmented_control, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CableLockStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CableLockStatusProps {
    /// The cable is locked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// When to keep it locked: 0 while charging, 1 always.
    #[prop(default)]
    pub keep: Prop<u32>,
    /// Outline or solid keys.
    #[prop(default)]
    pub variant: Prop<CableLockStatusVariant>,
}

/// The looks of [`CableLockStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CableLockStatusVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`CableLockStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CableLockStatusEvent {
    /// When to keep it locked changed.
    #[args(mode)]
    Keep(u32),
    /// Release was held.
    Release,
}

/// the charge cable lock: whether it is locked, a switch to keep it locked after charging, and a key held to release it.
#[component]
pub fn CableLockStatus(props: CableLockStatusProps, cx: Scope<CableLockStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CB_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(if props.checked.get() { copy::CB_LOCKED() } else { copy::CB_FREE() }))).variant(Prop::bind(move || if props.checked.get() { StatusDotVariant::Busy } else { StatusDotVariant::Offline }))
                )
                .child(
                    segmented_control().label(copy::CB_KEEP()).items(split(copy::CB_MODES())).value(props.keep).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CableLockStatusVariant::Outline => SegmentedControlVariant::Outline, CableLockStatusVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(CableLockStatusEvent::Keep(*i)))
                )
                .child(
                    hold_button().label(copy::CB_RELEASE()).variant(HoldButtonVariant::Erase).on_confirm(move || cx.emit(CableLockStatusEvent::Release))
                )
        })
    })
}
