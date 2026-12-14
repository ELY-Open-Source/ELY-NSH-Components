//! 1360 BitcrusherPanel: a bitcrusher: the bit depth and the sample rate it drops to on step sliders, both as a figure, and the mix. (compose 39f40aa2)

use ely_nsh_base::{NumberRange, SegmentDisplayVariant, Size, SliderVariant, StackVariant, knob, segment_display, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BitcrusherPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BitcrusherPanelProps {
    /// The bit depth, 1 to 16.
    #[prop(default)]
    pub bits: Prop<f64>,
    /// The sample rate in kHz, 1 to 48.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The mix, 0 to 1.
    #[prop(default)]
    pub mix: Prop<f32>,
    /// LED or LCD figure.
    #[prop(default)]
    pub variant: Prop<BitcrusherPanelVariant>,
}

/// The looks of [`BitcrusherPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BitcrusherPanelVariant {
    /// An LED figure.
    #[default]
    Led,
    /// An LCD figure.
    Lcd,
}

/// What a [`BitcrusherPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BitcrusherPanelEvent {
    /// A slider moved: 0 bits, 1 kHz.
    #[args(control, value)]
    Change(u32, f64),
    /// The mix moved.
    #[args(mix)]
    Mix(f32),
}

/// a bitcrusher: the bit depth and the sample rate it drops to on step sliders, both as a figure, and the mix.
#[component]
pub fn BitcrusherPanel(props: BitcrusherPanelProps, cx: Scope<BitcrusherPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let crush = signal((props.bits.get_untracked(), props.rate.get_untracked()));
            let figure = move || { let (b, r) = crush.get(); SharedString::from(format!("{b:.0}-{r:.0}")) };
            stack().variant(StackVariant::Column)
                .child(
                    segment_display().label(copy::BC_FIGURE()).value(Prop::bind(figure)).unit(copy::BC_UNIT()).places(5)
                        .variant(Prop::bind(move || match props.variant.get() { BitcrusherPanelVariant::Led => SegmentDisplayVariant::Led, BitcrusherPanelVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    slider().label(copy::BC_BITS()).format(copy::BC_BITS_VALUE()).value(Prop::bind(move || vec![crush.get().0])).range(NumberRange::new(1.0, 16.0, 1.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| { let x = v.first().copied().unwrap_or(16.0); crush.update(|c| c.0 = x); cx.emit(BitcrusherPanelEvent::Change(0, x)) })
                )
                .child(
                    slider().label(copy::BC_RATE()).format(copy::BC_KHZ()).value(Prop::bind(move || vec![crush.get().1])).range(NumberRange::new(1.0, 48.0, 1.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| { let x = v.first().copied().unwrap_or(48.0); crush.update(|c| c.1 = x); cx.emit(BitcrusherPanelEvent::Change(1, x)) })
                )
                .child(
                    knob().label(copy::BC_MIX()).value(props.mix).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(BitcrusherPanelEvent::Mix(*v)))
                )
        })
    })
}
