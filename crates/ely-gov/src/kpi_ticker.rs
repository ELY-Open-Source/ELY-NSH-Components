//! 2434 KpiTicker: a scrolling ticker of city readings on a dot matrix: one reading at a time with its change, and lamps for which reading is up. (compose 5fb7f096)

use ely_nsh_base::{DotMatrixDisplayVariant, Size, StackVariant, dot_matrix_display, page_indicator_leds, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KpiTicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KpiTickerProps {
    /// The readings as ticker lines: capitals, digits and `. - : / % +`.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The line shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ink or paper dots.
    #[prop(default)]
    pub variant: Prop<KpiTickerVariant>,
}

/// The looks of [`KpiTicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KpiTickerVariant {
    /// Ink dots.
    #[default]
    Ink,
    /// Paper dots.
    Paper,
}

/// What a [`KpiTicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KpiTickerEvent {
    /// Another line was shown.
    #[args(line)]
    Change(u32),
}

/// a scrolling ticker of city readings on a dot matrix: one reading at a time with its change, and lamps for which reading is up.
#[component]
pub fn KpiTicker(props: KpiTickerProps, cx: Scope<KpiTickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    dot_matrix_display().label(copy::KT_TICKER()).messages(props.lines).value(props.value).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { KpiTickerVariant::Ink => DotMatrixDisplayVariant::Ink, KpiTickerVariant::Paper => DotMatrixDisplayVariant::Paper }))
                        .on_change(move |i: &u32| cx.emit(KpiTickerEvent::Change(*i)))
                )
                .child(
                    page_indicator_leds().label(copy::KT_PAGES()).total(Prop::bind(move || props.lines.with(|l| l.len() as u32))).value(props.value).labels(split(copy::KT_LED_WORDS())).size(Size::Small)
                        .on_change(move |i: &u32| cx.emit(KpiTickerEvent::Change(*i)))
                )
        })
    })
}
