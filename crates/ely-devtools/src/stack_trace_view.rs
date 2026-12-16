//! 1205 StackTraceView: a stack trace read top down: a switch between the app's frames and all frames, the frames with their file and line, and the chosen frame's source with the line marked. (compose 82517136)

use ely_nsh_base::{CodeBlockVariant, ListVariant, Size, StackVariant, code_block, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StackTraceView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StackTraceViewProps {
    /// The functions, innermost first.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// Each frame's file and line.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// The indexes of the app's own frames.
    #[prop(default)]
    pub app: Prop<Vec<u32>>,
    /// The code around each frame.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The frame's line within its code, from 1.
    #[prop(default)]
    pub lines: Prop<Vec<u32>>,
    /// Panel or bare code.
    #[prop(default)]
    pub variant: Prop<StackTraceViewVariant>,
}

/// The looks of [`StackTraceView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StackTraceViewVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`StackTraceView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StackTraceViewEvent {
    /// A frame was opened.
    #[args(frame)]
    Frame(u32),
}

/// a stack trace read top down: a switch between the app's frames and all frames, the frames with their file and line, and the chosen frame's source with the line marked.
#[component]
pub fn StackTraceView(props: StackTraceViewProps, cx: Scope<StackTraceViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let only = signal(0u32);
            let at = signal(None::<usize>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.frames.with(|f| props.app.with(|a| (0..f.len()).filter(|i| only.get() == 1 || a.contains(&(*i as u32))).collect::<Vec<_>>()));
            let chosen = move || at.get().or_else(|| keep().first().copied()).unwrap_or(0);
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::ST_SHOW()).items(split(copy::ST_SCOPES())).value(Prop::bind(move || only.get())).size(Size::Small).on_change(move |i: &u32| { at.set(None); only.set(*i) })
                )
                .child(
                    list().label(copy::ST_FRAMES()).empty(copy::ST_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .items(Prop::bind(move || props.frames.with(|f| keep().into_iter().map(|i| pick(f, i)).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.files.with(|f| keep().into_iter().map(|i| pick(f, i)).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { at.set(Some(*x)); cx.emit(StackTraceViewEvent::Frame(*x as u32)) } })
                )
                .child(
                    code_block().copy(copy::ST_COPY())
                        .code(Prop::bind(move || props.sources.with(|s| pick(s, chosen()))))
                        .title(Prop::bind(move || props.files.with(|f| pick(f, chosen()))))
                        .marked(Prop::bind(move || props.lines.with(|l| l.get(chosen()).map(|x| vec![*x]).unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { StackTraceViewVariant::Panel => CodeBlockVariant::Panel, StackTraceViewVariant::Bare => CodeBlockVariant::Bare }))
                )
        })
    })
}
