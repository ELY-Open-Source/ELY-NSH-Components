//! 2191 ConveyorView: a conveyor: each zone lit when loaded, items per minute on a counter, and keys to run or stop the belt. (compose 247baaca)

use ely_nsh_base::{CounterVariant, HeadingVariant, LedIndicatorVariant, Size, StackVariant, TransportKeyVariant, counter, heading, led_indicator, stack, transport_key};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConveyorView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConveyorViewProps {
    /// The conveyor.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Each zone.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// The zones with a load.
    #[prop(default)]
    pub loaded: Prop<Vec<u32>>,
    /// Items per minute.
    #[prop(default)]
    pub rate: Prop<u32>,
    /// Whether the belt runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Keys or a strip.
    #[prop(default)]
    pub variant: Prop<ConveyorViewVariant>,
}

/// The looks of [`ConveyorView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConveyorViewVariant {
    /// Keys.
    #[default]
    Keys,
    /// A strip.
    Strip,
}

/// What a [`ConveyorView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConveyorViewEvent {
    /// The belt was started.
    Start,
    /// The belt was stopped.
    Stop,
}

/// a conveyor: each zone lit when loaded, items per minute on a counter, and keys to run or stop the belt.
#[component]
pub fn ConveyorView(props: ConveyorViewProps, cx: Scope<ConveyorViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            counter().label(copy::CV_RATE()).value(props.rate).places(3u32).variant(CounterVariant::Cells)
                        )
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Row).children(props.zones.get().into_iter().enumerate().map(move |(i, z)|
                        led_indicator().label(z).lit(props.loaded.with(|l| l.contains(&(i as u32)))).on(copy::CV_LOADED()).off(copy::CV_EMPTY()).variant(LedIndicatorVariant::Signal).size(Size::Small).into_element()).collect::<Vec<_>>()))
                )
                .child(
                    transport_key().labels(Prop::bind(move || ely_nsh_base::copy::parts(copy::CV_KEYS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).playing(props.running)
                        .variant(Prop::bind(move || match props.variant.get() { ConveyorViewVariant::Keys => TransportKeyVariant::Keys, ConveyorViewVariant::Strip => TransportKeyVariant::Strip }))
                        .on_play(move || cx.emit(ConveyorViewEvent::Start)).on_stop(move || cx.emit(ConveyorViewEvent::Stop))
                )
        })
    })
}
