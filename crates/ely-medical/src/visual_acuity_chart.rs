//! 0889 VisualAcuityChart: an eye chart test: the chart's lines on a display, the eye under test, each line marked read or missed to move down, and the acuity of the last line read. (compose 3d84b62d)

use ely_nsh_base::{ButtonGroupVariant, LcdReadoutVariant, MonoReadoutVariant, Size, StackVariant, button_group, lcd_readout, mono_readout, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VisualAcuityChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisualAcuityChartProps {
    /// The chart lines, largest first.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The acuity each line stands for.
    #[prop(default)]
    pub scores: Prop<Vec<SharedString>>,
    /// Backlit or reflective display.
    #[prop(default)]
    pub variant: Prop<VisualAcuityChartVariant>,
    /// The character cell.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`VisualAcuityChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisualAcuityChartVariant {
    /// A backlit display.
    #[default]
    Backlit,
    /// A reflective display.
    Reflective,
}

/// What a [`VisualAcuityChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VisualAcuityChartEvent {
    /// A result was set for an eye.
    #[args(eye, acuity)]
    Result(u32, String),
}

/// an eye chart test: the chart's lines on a display, the eye under test, each line marked read or missed to move down, and the acuity of the last line read.
#[component]
pub fn VisualAcuityChart(props: VisualAcuityChartProps, cx: Scope<VisualAcuityChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let eye = signal(0u32);
            let at = signal(0usize);
            let best = signal(None::<usize>);
            let score = move || best.get().and_then(|i| props.scores.with(|s| s.get(i).map(|x| x.to_string()))).unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::VA_EYE()).items(split(copy::VA_EYES())).value(Prop::bind(move || eye.get())).on_change(move |i: &u32| { eye.set(*i); at.set(0); best.set(None) })
                )
                .child(
                    lcd_readout().label(copy::VA_CHART()).lines(Prop::bind(move || props.lines.with(|l| l.iter().skip(at.get()).take(2).cloned().collect::<Vec<_>>()))).labels(split(copy::VA_LIGHT())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { VisualAcuityChartVariant::Backlit => LcdReadoutVariant::Backlit, VisualAcuityChartVariant::Reflective => LcdReadoutVariant::Reflective }))
                )
                .child(
                    button_group().label(copy::VA_MARK()).items(split(copy::VA_MARKS())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| { if *i == 0 { best.set(Some(at.get())); if at.get() + 1 < props.lines.with(|l| l.len()) { at.set(at.get() + 1) } } cx.emit(VisualAcuityChartEvent::Result(eye.get(), score())) })
                )
                .child(
                    mono_readout().label(copy::VA_ACUITY()).value(Prop::bind(move || SharedString::from(score()))).variant(MonoReadoutVariant::Frame)
                )
        })
    })
}
