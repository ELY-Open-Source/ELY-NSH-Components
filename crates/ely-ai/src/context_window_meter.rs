//! 2544 ContextWindowMeter: how full the context window is: tokens used of the limit, the share as cells, what fills it in tiles, and a lamp when it is near the limit. (compose 20975926)

use ely_nsh_base::{LedIndicatorVariant, MonoReadoutVariant, ProgressBarVariant, Size, StackVariant, TreemapVariant, led_indicator, mono_readout, progress_bar, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContextWindowMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContextWindowMeterProps {
    /// Tokens used.
    #[prop(default)]
    pub used: Prop<f64>,
    /// The window's size in tokens.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Thousands of tokens for system, tools, history and files.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Tiles or outlines.
    #[prop(default)]
    pub variant: Prop<ContextWindowMeterVariant>,
}

/// The looks of [`ContextWindowMeter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContextWindowMeterVariant {
    /// Tiles.
    #[default]
    Tiles,
    /// Outlines.
    Outline,
}

/// how full the context window is: tokens used of the limit, the share as cells, what fills it in tiles, and a lamp when it is near the limit.
#[component]
pub fn ContextWindowMeter(props: ContextWindowMeterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || { let l = props.limit.get(); if l <= 0.0 { 0.0 } else { (props.used.get() / l * 100.0).clamp(0.0, 100.0) } };
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::CW_USED()).unit(copy::CW_TOKENS()).places(9u32).variant(MonoReadoutVariant::Lcd)
                        .value(Prop::bind(move || SharedString::from(copy::CW_OF().replace("{used}", &format!("{:.0}", props.used.get() / 1000.0)).replace("{limit}", &format!("{:.0}", props.limit.get() / 1000.0)))))
                )
                .child(
                    progress_bar().label(copy::CW_TITLE()).value(Prop::bind(share)).format(copy::CW_PERCENT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    treemap().label(copy::CW_PARTS()).items(split(copy::CW_PART_NAMES())).values(props.sizes).unit(copy::CW_K())
                        .variant(Prop::bind(move || match props.variant.get() { ContextWindowMeterVariant::Tiles => TreemapVariant::Tiles, ContextWindowMeterVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    led_indicator().label(copy::CW_STATE()).lit(Prop::bind(move || share() >= 80.0)).on(copy::CW_NEAR()).off(copy::CW_ROOM()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
        })
    })
}
