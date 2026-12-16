//! 0882 WindowLevelControl: setting the image window and level: a two-ring knob, the outer ring the window width and the cap the level, presets for soft tissue, lung, bone and brain, and the numbers read back. (compose 7c58d73b)

use ely_nsh_base::{DualKnobEvent, DualKnobVariant, MonoReadoutVariant, Size, StackVariant, button_group, dual_knob, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WindowLevelControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WindowLevelControlProps {
    /// Outline or inverse knob.
    #[prop(default)]
    pub variant: Prop<WindowLevelControlVariant>,
    /// The knob's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`WindowLevelControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WindowLevelControlVariant {
    /// An outline knob.
    #[default]
    Outline,
    /// An inverse knob.
    Inverse,
}

/// What a [`WindowLevelControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WindowLevelControlEvent {
    /// The window changed, in Hounsfield units.
    #[args(width, level)]
    Change(f32, f32),
}

/// setting the image window and level: a two-ring knob, the outer ring the window width and the cap the level, presets for soft tissue, lung, bone and brain, and the numbers read back.
#[component]
pub fn WindowLevelControl(props: WindowLevelControlProps, cx: Scope<WindowLevelControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let outer = signal(0.2f32);
            let inner = signal(0.52f32);
            let width = move || outer.get() * 4000.0;
            let level = move || inner.get() * 4000.0 - 2000.0;
            let presets: [(f32, f32); 4] = [(0.1, 0.51), (0.375, 0.35), (0.45, 0.6), (0.02, 0.51)];
            stack().variant(StackVariant::Column)
                .child(
                    dual_knob().labels(split(copy::WW_KNOB())).outer(Prop::bind(move || outer.get())).inner(Prop::bind(move || inner.get())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { WindowLevelControlVariant::Outline => DualKnobVariant::Outline, WindowLevelControlVariant::Inverse => DualKnobVariant::Inverse }))
                        .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(ring, x) = e; if *ring == 0 { outer.set(*x) } else { inner.set(*x) } cx.emit(WindowLevelControlEvent::Change(width(), level())) })
                )
                .child(
                    button_group().label(copy::WW_PRESETS()).items(split(copy::WW_PRESET_NAMES())).size(Size::Small)
                        .on_press(move |i: &u32| { let (o, n) = presets[(*i as usize).min(3)]; outer.set(o); inner.set(n); cx.emit(WindowLevelControlEvent::Change(width(), level())) })
                )
                .child(
                    mono_readout().label(copy::WW_READOUT()).value(Prop::bind(move || SharedString::from(format!("{:.0} / {:.0}", width(), level())))).unit(copy::WW_HU()).variant(MonoReadoutVariant::Frame)
                )
        })
    })
}
