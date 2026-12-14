//! 1305 SidechainRouting: what keys a compressor from another track: the source track, a filter on the key signal, the key's level, and a key to listen to it. (compose 39f40aa2)

use ely_nsh_base::{LedBarVariant, NumberRange, PanelVariant, Size, SliderVariant, ToggleButtonVariant, dropdown_menu, led_bar, panel, slider, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SidechainRouting`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SidechainRoutingProps {
    /// The tracks that can key it.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The track keying it.
    #[prop(default)]
    pub source: Prop<u32>,
    /// The key's high-pass in Hz, 20 to 500.
    #[prop(default)]
    pub filter: Prop<f64>,
    /// The key level, 0 to 1.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<SidechainRoutingVariant>,
}

/// The looks of [`SidechainRouting`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SidechainRoutingVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`SidechainRouting`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidechainRoutingEvent {
    /// Another track keys it.
    #[args(track)]
    Source(u32),
    /// The key filter moved.
    #[args(hz)]
    Filter(f64),
    /// Listening to the key was switched.
    #[args(on)]
    Listen(bool),
}

/// what keys a compressor from another track: the source track, a filter on the key signal, the key's level, and a key to listen to it.
#[component]
pub fn SidechainRouting(props: SidechainRoutingProps, cx: Scope<SidechainRoutingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cut = signal(props.filter.get_untracked());
            effect(move || cut.set(props.filter.get()));
            panel().title(copy::SC_TITLE()).meta(Prop::bind(move || props.sources.with(|s| s.get(props.source.get() as usize).cloned().unwrap_or_default()))).variant(Prop::bind(move || match props.variant.get() { SidechainRoutingVariant::Ruled => PanelVariant::Ruled, SidechainRoutingVariant::Ink => PanelVariant::Ink }))
                .child(
                    dropdown_menu().label(copy::SC_SOURCE()).trigger(copy::SC_PICK()).checked(copy::SC_CHECKED()).items(props.sources).value(props.source).size(Size::Small).on_change(move |i: &u32| cx.emit(SidechainRoutingEvent::Source(*i)))
                )
                .child(
                    slider().label(copy::SC_FILTER()).format(copy::SC_FILTER_VALUE()).value(Prop::bind(move || vec![cut.get()])).range(NumberRange::new(20.0, 500.0, 5.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| { let f = v.first().copied().unwrap_or(20.0); cut.set(f); cx.emit(SidechainRoutingEvent::Filter(f)) })
                )
                .child(
                    led_bar().label(copy::SC_LEVEL()).value(props.level).readout(copy::SC_LEVEL_READOUT()).segments(16).variant(LedBarVariant::Block).size(Size::Small)
                )
                .child(
                    toggle_button().label(copy::SC_LISTEN()).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(SidechainRoutingEvent::Listen(*v)))
                )
        })
    })
}
