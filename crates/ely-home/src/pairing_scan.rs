//! 1597 PairingScan: looking for new devices nearby: a spinner while it looks, the devices found with their protocol, and a key to stop or look again. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, CaptionVariant, ListVariant, Size, SpinnerVariant, StackVariant, button, caption, list, spinner, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PairingScan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PairingScanProps {
    /// The search runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The devices found.
    #[prop(default)]
    pub found: Prop<Vec<SharedString>>,
    /// Each device's protocol.
    #[prop(default)]
    pub protocols: Prop<Vec<SharedString>>,
    /// Block or bar spinner.
    #[prop(default)]
    pub variant: Prop<PairingScanVariant>,
}

/// The looks of [`PairingScan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PairingScanVariant {
    /// A block spinner.
    #[default]
    Blocks,
    /// A bar spinner.
    Bars,
}

/// What a [`PairingScan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PairingScanEvent {
    /// A found device was picked.
    #[args(index)]
    Add(u32),
    /// The search was started or stopped.
    #[args(on)]
    Search(bool),
}

/// looking for new devices nearby: a spinner while it looks, the devices found with their protocol, and a key to stop or look again.
#[component]
pub fn PairingScan(props: PairingScanProps, cx: Scope<PairingScanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let spin = dynamic(move || if props.running.get() {
              spinner().label(copy::PS_SEARCHING()).variant(match props.variant.get() { PairingScanVariant::Blocks => SpinnerVariant::Blocks, PairingScanVariant::Bars => SpinnerVariant::Bars }).into_element()
            } else {
              caption().text(copy::PS_STOPPED()).variant(CaptionVariant::Note).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            spin
                        )
                        .child(
                            button().label(Prop::bind(move || SharedString::from(if props.running.get() { copy::PS_STOP() } else { copy::PS_AGAIN() }))).variant(ButtonVariant::Outline).size(Size::Small)
                                .on_press(move || cx.emit(PairingScanEvent::Search(!props.running.get())))
                        )
                )
                .child(
                    list().label(copy::PS_FOUND()).items(props.found).descriptions(props.protocols).empty(copy::PS_EMPTY()).variant(ListVariant::Rows).on_select(move |i: &u32| cx.emit(PairingScanEvent::Add(*i)))
                )
        })
    })
}
