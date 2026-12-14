//! 1585 DelayAction: a wait between steps: hours, minutes and seconds on wheels, with the wait read back. (compose 7fde77d6)

use ely_nsh_base::{CaptionVariant, PickerWheelEvent, PickerWheelVariant, StackVariant, caption, picker_wheel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DelayAction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DelayActionProps {
    /// The hours, minutes and seconds chosen.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// A drum or flat wheel.
    #[prop(default)]
    pub variant: Prop<DelayActionVariant>,
}

/// The looks of [`DelayAction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DelayActionVariant {
    /// A drum.
    #[default]
    Drum,
    /// Flat.
    Flat,
}

/// What a [`DelayAction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DelayActionEvent {
    /// The wait changed, in seconds.
    #[args(seconds)]
    Change(u32),
}

/// a wait between steps: hours, minutes and seconds on wheels, with the wait read back.
#[component]
pub fn DelayAction(props: DelayActionProps, cx: Scope<DelayActionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let wait = signal(props.values.get_untracked());
            effect(move || wait.set(props.values.get()));
            let columns = vec![(0..24).map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>(), (0..60).map(|n| SharedString::from(format!("{n:02}"))).collect(), (0..60).map(|n| SharedString::from(format!("{n:02}"))).collect()];
            let total = move || wait.with(|w| w.iter().zip([3600u32, 60, 1]).map(|(v, k)| v * k).sum::<u32>());
            stack().variant(StackVariant::Column)
                .child(
                    picker_wheel().label(copy::DA_LABEL()).names(split(copy::DA_UNITS())).columns(columns).values(Prop::bind(move || wait.get()))
                        .variant(Prop::bind(move || match props.variant.get() { DelayActionVariant::Drum => PickerWheelVariant::Drum, DelayActionVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(c, o) = e; wait.update(|w| { if let Some(v) = w.get_mut(*c as usize) { *v = *o } }); cx.emit(DelayActionEvent::Change(total())) })
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::DA_READ().replace("{s}", &total().to_string())))).variant(CaptionVariant::Note)
                )
        })
    })
}
