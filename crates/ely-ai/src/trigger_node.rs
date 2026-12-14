//! 2610 TriggerNode: what starts a workflow: the trigger kind, a switch to listen for it, and when it next fires. (compose 56501100)

use ely_nsh_base::{CaptionVariant, PanelVariant, Size, SwitchVariant, caption, panel, segmented_control, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TriggerNode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TriggerNodeProps {
    /// Manual, schedule, webhook or event.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// Listening for the trigger.
    #[prop(default)]
    pub live: Prop<bool>,
    /// When it next fires.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// A fill or a dot.
    #[prop(default)]
    pub variant: Prop<TriggerNodeVariant>,
}

/// The looks of [`TriggerNode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TriggerNodeVariant {
    /// A fill.
    #[default]
    Fill,
    /// A dot.
    Dot,
}

/// What a [`TriggerNode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TriggerNodeEvent {
    /// A kind was picked.
    #[args(kind)]
    Kind(u32),
    /// Listening was turned on or off.
    #[args(live)]
    Live(bool),
}

/// what starts a workflow: the trigger kind, a switch to listen for it, and when it next fires.
#[component]
pub fn TriggerNode(props: TriggerNodeProps, cx: Scope<TriggerNodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TG_TITLE()).variant(PanelVariant::Ink)
                .child(
                    segmented_control().label(copy::TG_KIND()).items(split(copy::TG_KINDS())).value(props.kind).size(Size::Small).on_change(move |i: &u32| cx.emit(TriggerNodeEvent::Kind(*i)))
                )
                .child(
                    switch().label(copy::TG_LISTEN()).hint(copy::TG_LISTEN_HINT()).on(copy::TG_ON()).off(copy::TG_OFF()).checked(props.live)
                        .variant(Prop::bind(move || match props.variant.get() { TriggerNodeVariant::Fill => SwitchVariant::Fill, TriggerNodeVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |on: &bool| cx.emit(TriggerNodeEvent::Live(*on)))
                )
                .child(
                    caption().index(copy::TG_NEXT()).text(props.next).variant(CaptionVariant::Note)
                )
        })
    })
}
