//! 1814 DirectionsButton: the directions key: go by the mode chosen, a chevron for the other modes, and the time it takes beside it. (compose cd2e5442)

use ely_nsh_base::{BadgeVariant, SplitButtonVariant, StackVariant, badge, split_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DirectionsButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DirectionsButtonProps {
    /// The time it takes, as shown.
    #[prop(default)]
    pub eta: Prop<SharedString>,
    /// 0 drive, 1 transit, 2 walk, 3 cycle.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Primary or accent key.
    #[prop(default)]
    pub variant: Prop<DirectionsButtonVariant>,
}

/// The looks of [`DirectionsButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DirectionsButtonVariant {
    /// A primary key.
    #[default]
    Primary,
    /// An accent key.
    Accent,
}

/// What a [`DirectionsButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DirectionsButtonEvent {
    /// The key was pressed with the mode.
    #[args(mode)]
    Go(u32),
}

/// the directions key: go by the mode chosen, a chevron for the other modes, and the time it takes beside it.
#[component]
pub fn DirectionsButton(props: DirectionsButtonProps, cx: Scope<DirectionsButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let by = signal(props.mode.get_untracked());
            effect(move || by.set(props.mode.get()));
            stack().variant(StackVariant::Row)
                .child(
                    split_button().label(Prop::bind(move || SharedString::from(copy::DN_GO().replace("{mode}", &ely_nsh_base::copy::part(copy::DN_MODES(), by.get() as usize))))).items(split(copy::DN_MODES())).more(copy::DN_MORE())
                        .variant(Prop::bind(move || match props.variant.get() { DirectionsButtonVariant::Primary => SplitButtonVariant::Primary, DirectionsButtonVariant::Accent => SplitButtonVariant::Accent }))
                        .on_press(move || cx.emit(DirectionsButtonEvent::Go(by.get_untracked()))).on_select(move |i: &u32| by.set(*i))
                )
                .child(
                    badge().label(props.eta).variant(BadgeVariant::Ink)
                )
        })
    })
}
