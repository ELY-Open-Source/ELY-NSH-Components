//! 1265 CallStackPanel: the call stack when paused: a pick of thread, the frames from innermost out, and the chosen frame's function, file, line and module. (compose 82517136)

use ely_nsh_base::{DescriptionListVariant, ListVariant, SelectItem, SelectVariant, Size, StackVariant, description_list, list, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallStackPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallStackPanelProps {
    /// The threads.
    #[prop(default)]
    pub threads: Prop<Vec<SharedString>>,
    /// The frames' functions, innermost first.
    #[prop(default)]
    pub functions: Prop<Vec<SharedString>>,
    /// Each frame's file.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each frame's line.
    #[prop(default)]
    pub lines: Prop<Vec<u32>>,
    /// Each frame's module.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Index or rows.
    #[prop(default)]
    pub variant: Prop<CallStackPanelVariant>,
}

/// The looks of [`CallStackPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallStackPanelVariant {
    /// An index.
    #[default]
    Index,
    /// Rows.
    Rows,
}

/// What a [`CallStackPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallStackPanelEvent {
    /// Another thread was picked.
    #[args(thread)]
    Thread(u32),
    /// A frame was picked.
    #[args(frame)]
    Frame(u32),
}

/// the call stack when paused: a pick of thread, the frames from innermost out, and the chosen frame's function, file, line and module.
#[component]
pub fn CallStackPanel(props: CallStackPanelProps, cx: Scope<CallStackPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let thread = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    select().label(copy::CK_THREAD()).placeholder(copy::CK_PICK()).clear("").size(Size::Small).variant(SelectVariant::Quiet)
                        .items(Prop::bind(move || props.threads.with(|t| t.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>())))
                        .value(Prop::bind(move || Some(SharedString::from(thread.get().to_string()))))
                        .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { thread.set(i); cx.emit(CallStackPanelEvent::Thread(i)) } })
                )
                .child(
                    list().label(copy::CK_LABEL()).items(props.functions).empty(copy::CK_NONE()).size(Size::Small)
                        .descriptions(Prop::bind(move || props.files.with(|f| props.lines.with(|l| (0..f.len()).map(|i| SharedString::from(format!("{}:{}", f[i], l.get(i).copied().unwrap_or(0)))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { CallStackPanelVariant::Index => ListVariant::Index, CallStackPanelVariant::Rows => ListVariant::Rows }))
                        .on_select(move |i: &u32| { at.set(*i as usize); cx.emit(CallStackPanelEvent::Frame(*i)) })
                )
                .child(
                    description_list().title(copy::CK_FRAME()).terms(split(copy::CK_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![props.functions.with(|f| pick(f, at.get())), props.files.with(|f| pick(f, at.get())), SharedString::from(props.lines.with(|l| l.get(at.get()).copied().unwrap_or(0)).to_string()), props.modules.with(|m| pick(m, at.get()))]))
                )
        })
    })
}
