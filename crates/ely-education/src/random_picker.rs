//! 0962 RandomPicker: picking a student at random: the class on a wheel, a key that spins it, the name it lands on large, and a switch that leaves out anyone already picked. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, HeadingVariant, PickerWheelEvent, PickerWheelVariant, Size, StackVariant, button, heading, picker_wheel, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RandomPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RandomPickerProps {
    /// The class.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A drum or flat wheel.
    #[prop(default)]
    pub variant: Prop<RandomPickerVariant>,
}

/// The looks of [`RandomPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RandomPickerVariant {
    /// A drum.
    #[default]
    Drum,
    /// Flat.
    Flat,
}

/// What a [`RandomPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RandomPickerEvent {
    /// A student was picked.
    #[args(student)]
    Pick(u32),
}

/// picking a student at random: the class on a wheel, a key that spins it, the name it lands on large, and a switch that leaves out anyone already picked.
#[component]
pub fn RandomPicker(props: RandomPickerProps, cx: Scope<RandomPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let done = signal(Vec::<u32>::new());
            let skip = signal(true);
            let spin = move || {
                let n = props.names.with(|n| n.len() as u32);
                let left: Vec<u32> = (0..n).filter(|i| !skip.get() || !done.with(|d| d.contains(i))).collect();
                if left.is_empty() { return; }
                let seed = nsh_core::time::unix_ms() as u64;
                let i = left[(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) >> 33) as usize % left.len()];
                at.set(i);
                done.update(|d| d.push(i));
                cx.emit(RandomPickerEvent::Pick(i));
            };
            stack().variant(StackVariant::Column)
                .child(
                    picker_wheel().label(copy::RP_WHEEL()).names(vec![SharedString::from(copy::RP_CLASS())]).columns(Prop::bind(move || vec![props.names.get()])).values(Prop::bind(move || vec![at.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { RandomPickerVariant::Drum => PickerWheelVariant::Drum, RandomPickerVariant::Flat => PickerWheelVariant::Flat }))
                        .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(_, i) = e; at.set(*i) })
                )
                .child(
                    heading().text(Prop::bind(move || props.names.with(|n| n.get(at.get() as usize).cloned().unwrap_or_default()))).index(copy::RP_PICKED()).variant(HeadingVariant::Display)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::RP_SPIN()).variant(ButtonVariant::Primary).on_press(move || spin())
                        )
                        .child(
                            switch().label(copy::RP_SKIP()).on(copy::RP_ON()).off(copy::RP_OFF()).checked(Prop::bind(move || skip.get())).size(Size::Small).on_change(move |v: &bool| skip.set(*v))
                        )
                )
        })
    })
}
