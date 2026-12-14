//! 1256 CodeMinimap: a long file with its overview: the lines in view, and beside them every line's length as a thin bar trace with a slider to move the view. (compose 849b3d11)

use ely_nsh_base::{CodeBlockVariant, NumberRange, Size, SliderVariant, SparklineVariant, StackVariant, code_block, slider, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CodeMinimap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodeMinimapProps {
    /// The file's lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// How many lines show at once.
    #[prop(default)]
    pub window: Prop<u32>,
    /// Bars or a line trace.
    #[prop(default)]
    pub variant: Prop<CodeMinimapVariant>,
}

/// The looks of [`CodeMinimap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeMinimapVariant {
    /// Bars.
    #[default]
    Bars,
    /// A line.
    Line,
}

/// What a [`CodeMinimap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeMinimapEvent {
    /// The view moved: its top line, from 1.
    #[args(line)]
    Scroll(u32),
}

/// a long file with its overview: the lines in view, and beside them every line's length as a thin bar trace with a slider to move the view.
#[component]
pub fn CodeMinimap(props: CodeMinimapProps, cx: Scope<CodeMinimapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let top = signal(0usize);
            let last = move || props.lines.with(|l| l.len().saturating_sub(props.window.get() as usize));
            stack().variant(StackVariant::Row)
                .child(
                    code_block().title(Prop::bind(move || SharedString::from(copy::MM_RANGE().replace("{from}", &(top.get() + 1).to_string()).replace("{to}", &props.lines.with(|l| (top.get() + props.window.get() as usize).min(l.len())).to_string()))))
                        .copy(copy::MM_COPY()).variant(CodeBlockVariant::Bare)
                        .code(Prop::bind(move || SharedString::from(props.lines.with(|l| l.iter().skip(top.get()).take(props.window.get() as usize).map(|x| x.to_string()).collect::<Vec<_>>().join("\n")))))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            sparkline().label(copy::MM_LABEL()).unit("").size(Size::Small).values(Prop::bind(move || props.lines.with(|l| l.iter().map(|x| x.len() as f64).collect::<Vec<_>>())))
                                .variant(Prop::bind(move || match props.variant.get() { CodeMinimapVariant::Bars => SparklineVariant::Bars, CodeMinimapVariant::Line => SparklineVariant::Line }))
                        )
                        .child(
                            slider().label(copy::MM_VIEW()).value(Prop::bind(move || vec![top.get() as f64])).range(Prop::bind(move || NumberRange::new(0.0, last().max(1) as f64, 1.0))).format(copy::MM_FORMAT()).variant(SliderVariant::Vertical).size(Size::Small)
                                .on_change(move |v: &Vec<f64>| { let t = (v.first().copied().unwrap_or(0.0) as usize).min(last()); top.set(t); cx.emit(CodeMinimapEvent::Scroll(t as u32 + 1)) })
                        )
                )
        })
    })
}
