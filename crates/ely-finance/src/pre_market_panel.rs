//! 0379 PreMarketPanel: extended-hours trading: the session picked on a switch, its price and change on a stat card and its volume beside. (compose b5d59089)

use ely_nsh_base::{PanelVariant, Size, StackVariant, StatCardVariant, mono_readout, panel, segmented_control, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PreMarketPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PreMarketPanelProps {
    /// Pre and post: price, change and volume.
    #[prop(default)]
    pub sessions: Prop<Vec<Vec<SharedString>>>,
    /// Pre and post price lines.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f32>>>,
    /// The session shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<PreMarketPanelVariant>,
}

/// The looks of [`PreMarketPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PreMarketPanelVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An inverted card.
    Ink,
}

/// What a [`PreMarketPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreMarketPanelEvent {
    /// Another session was chosen.
    #[args(index)]
    Session(u32),
}

/// extended-hours trading: the session picked on a switch, its price and change on a stat card and its volume beside.
#[component]
pub fn PreMarketPanel(props: PreMarketPanelProps, cx: Scope<PreMarketPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let session = signal(0u32);
            effect(move || session.set(props.value.get()));
            let names: Vec<SharedString> = [copy::PM_PRE(), copy::PM_POST()].map(SharedString::from).to_vec();
            let cell = move |k: usize| props.sessions.with(|s| s.get(session.get() as usize).and_then(|r| r.get(k).cloned()).unwrap_or_default());
            panel().title(copy::PM_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::PM_SESSION()).items(names).value(Prop::bind(move || session.get())).size(Size::Small)
                        .on_change(move |i: &u32| { session.set(*i); cx.emit(PreMarketPanelEvent::Session(*i)); })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            stat_card().label(copy::PM_PRICE()).value(Prop::bind(move || cell(0))).delta(Prop::bind(move || cell(1))).up(copy::PM_UP()).down(copy::PM_DOWN()).period(copy::PM_PERIOD())
                                .trend(Prop::bind(move || props.trends.with(|t| t.get(session.get() as usize).cloned().unwrap_or_default())))
                                .variant(Prop::bind(move || match props.variant.get() { PreMarketPanelVariant::Plate => StatCardVariant::Plate, PreMarketPanelVariant::Ink => StatCardVariant::Ink }))
                        )
                        .child(
                            mono_readout().label(copy::PM_VOLUME()).value(Prop::bind(move || cell(2))).size(Size::Small)
                        )
                )
        })
    })
}
