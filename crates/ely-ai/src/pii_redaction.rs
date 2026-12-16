//! 2627 PiiRedaction: hiding personal data: the kinds of data to hide, how many were found, and the text before and after side by side. (compose 20975926)

use ely_nsh_base::{CounterVariant, Size, SplitPaneVariant, StackVariant, chip_select, counter, split_pane, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PiiRedaction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PiiRedactionProps {
    /// The original text.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The personal data found in it.
    #[prop(default)]
    pub found: Prop<Vec<SharedString>>,
    /// The kinds of data.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Columns or rows.
    #[prop(default)]
    pub variant: Prop<PiiRedactionVariant>,
}

/// The looks of [`PiiRedaction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PiiRedactionVariant {
    /// Columns.
    #[default]
    Columns,
    /// Rows.
    Rows,
}

/// What a [`PiiRedaction`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PiiRedactionEvent {
    /// The kinds to hide changed.
    #[args(kinds)]
    Kinds(Vec<String>),
}

/// hiding personal data: the kinds of data to hide, how many were found, and the text before and after side by side.
#[component]
pub fn PiiRedaction(props: PiiRedactionProps, cx: Scope<PiiRedactionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let masked = move || props.found.with(|f| f.iter().fold(props.text.get().to_string(), |t, x| t.replace(x.as_str(), &copy::PI_MASK())));
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::PI_KINDS()).items(props.kinds).value(props.kinds).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(PiiRedactionEvent::Kinds(v.clone())))
                )
                .child(
                    counter().label(copy::PI_FOUND()).value(Prop::bind(move || props.found.with(|f| f.len()) as u32)).places(3u32).variant(CounterVariant::Ink).size(Size::Small)
                )
                .child(
                    split_pane().label(copy::PI_HANDLE()).panes(split(copy::PI_SIDES())).bodies(Prop::bind(move || vec![props.text.get(), SharedString::from(masked())]))
                        .variant(Prop::bind(move || match props.variant.get() { PiiRedactionVariant::Columns => SplitPaneVariant::Columns, PiiRedactionVariant::Rows => SplitPaneVariant::Rows }))
                )
        })
    })
}
