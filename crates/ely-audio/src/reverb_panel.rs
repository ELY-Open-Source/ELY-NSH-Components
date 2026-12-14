//! 1350 ReverbPanel: a reverb: the kind of room as cards, room size and decay on a double knob, the pre-delay, and the mix. (compose 39f40aa2)

use ely_nsh_base::{DualKnobEvent, NumberRange, RadioGroupVariant, Size, SliderVariant, StackVariant, dual_knob, knob, radio_group, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReverbPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReverbPanelProps {
    /// The room kinds.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The room in use.
    #[prop(default)]
    pub room: Prop<u32>,
    /// The room size, 0 to 1.
    #[prop(default)]
    pub space: Prop<f32>,
    /// The decay, 0 to 1.
    #[prop(default)]
    pub decay: Prop<f32>,
    /// The pre-delay in ms, 0 to 250.
    #[prop(default)]
    pub predelay: Prop<f64>,
    /// The mix, 0 dry to 1 wet.
    #[prop(default)]
    pub mix: Prop<f32>,
    /// List or card rooms.
    #[prop(default)]
    pub variant: Prop<ReverbPanelVariant>,
}

/// The looks of [`ReverbPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReverbPanelVariant {
    /// Room cards.
    #[default]
    Card,
    /// A room list.
    List,
}

/// What a [`ReverbPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReverbPanelEvent {
    /// Another room was chosen.
    #[args(room)]
    Room(u32),
    /// A ring moved: 0 size, 1 decay.
    #[args(ring, value)]
    Change(u32, f32),
    /// The pre-delay moved.
    #[args(ms)]
    Predelay(f64),
    /// The mix moved.
    #[args(mix)]
    Mix(f32),
}

/// a reverb: the kind of room as cards, room size and decay on a double knob, the pre-delay, and the mix.
#[component]
pub fn ReverbPanel(props: ReverbPanelProps, cx: Scope<ReverbPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pre = signal(props.predelay.get_untracked());
            effect(move || pre.set(props.predelay.get()));
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::RV_ROOM()).items(props.rooms).value(props.room).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReverbPanelVariant::Card => RadioGroupVariant::Card, ReverbPanelVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| cx.emit(ReverbPanelEvent::Room(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dual_knob().labels(split(copy::RV_RINGS())).outer(props.space).inner(props.decay).size(Size::Small).on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(k, v) = e; cx.emit(ReverbPanelEvent::Change(*k, *v)) })
                        )
                        .child(
                            knob().label(copy::RV_MIX()).value(props.mix).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(ReverbPanelEvent::Mix(*v)))
                        )
                )
                .child(
                    slider().label(copy::RV_PREDELAY()).format(copy::RV_MS()).value(Prop::bind(move || vec![pre.get()])).range(NumberRange::new(0.0, 250.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| { let x = v.first().copied().unwrap_or(0.0); pre.set(x); cx.emit(ReverbPanelEvent::Predelay(x)) })
                )
        })
    })
}
