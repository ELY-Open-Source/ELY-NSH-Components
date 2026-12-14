//! 1301 LoudnessMeter: loudness for delivery: integrated, short-term, range and true peak figures, the momentary level as a bar, the target to meet, and the short-term history. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, KpiStripVariant, LedBarVariant, LineChartVariant, Size, StackVariant, button, kpi_strip, led_bar, line_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoudnessMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoudnessMeterProps {
    /// The momentary loudness in LUFS, -60 to 0.
    #[prop(default)]
    pub momentary: Prop<f32>,
    /// The integrated loudness in LUFS.
    #[prop(default)]
    pub integrated: Prop<f32>,
    /// The loudness range in LU.
    #[prop(default)]
    pub range: Prop<f32>,
    /// The true peak in dBTP.
    #[prop(default)]
    pub peak: Prop<f32>,
    /// The short-term loudness over time in LUFS.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// Line or area history.
    #[prop(default)]
    pub variant: Prop<LoudnessMeterVariant>,
}

/// The looks of [`LoudnessMeter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoudnessMeterVariant {
    /// A line.
    #[default]
    Line,
    /// A filled area.
    Area,
}

/// What a [`LoudnessMeter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoudnessMeterEvent {
    /// Another delivery target was chosen.
    #[args(target)]
    Target(u32),
    /// The figures were reset.
    Reset,
}

/// loudness for delivery: integrated, short-term, range and true peak figures, the momentary level as a bar, the target to meet, and the short-term history.
#[component]
pub fn LoudnessMeter(props: LoudnessMeterProps, cx: Scope<LoudnessMeterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let figures = move || vec![SharedString::from(format!("{:.1}", props.integrated.get())), SharedString::from(format!("{:.1}", props.history.with(|h| h.last().copied().unwrap_or(-60.0)))), SharedString::from(format!("{:.1}", props.range.get())), SharedString::from(format!("{:.1}", props.peak.get()))];
            let ticks = move || props.history.with(|h| (1..=h.len()).map(|i| SharedString::from(i.to_string())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::LM_FIGURES()).items(split(copy::LM_NAMES())).values(Prop::bind(figures)).variant(KpiStripVariant::Ink)
                )
                .child(
                    led_bar().label(copy::LM_MOMENTARY()).value(Prop::bind(move || ((props.momentary.get() + 60.0) / 60.0).clamp(0.0, 1.0))).readout(copy::LM_READOUT()).segments(24).variant(LedBarVariant::Block).size(Size::Small)
                )
                .child(
                    segmented_control().label(copy::LM_TARGET()).items(split(copy::LM_TARGETS())).size(Size::Small).on_change(move |i: &u32| cx.emit(LoudnessMeterEvent::Target(*i)))
                )
                .child(
                    line_chart().label(copy::LM_HISTORY()).series(vec![SharedString::from(copy::LM_SHORT())]).values(Prop::bind(move || vec![props.history.get()])).ticks(Prop::bind(ticks)).unit(copy::LM_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { LoudnessMeterVariant::Line => LineChartVariant::Line, LoudnessMeterVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    button().label(copy::LM_RESET()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(LoudnessMeterEvent::Reset))
                )
        })
    })
}
