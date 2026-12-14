//! 1498 ProducerNotes: the producer's running notes for the show, with a lamp while on air. (compose dd463052)

use ely_nsh_base::{LedIndicatorVariant, RichTextEditorVariant, Size, StackVariant, led_indicator, rich_text_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProducerNotes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProducerNotesProps {
    /// The notes, a paragraph per line.
    #[prop(default)]
    pub notes: Prop<SharedString>,
    /// The show is on air.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Docked or floating tools.
    #[prop(default)]
    pub variant: Prop<ProducerNotesVariant>,
}

/// The looks of [`ProducerNotes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProducerNotesVariant {
    /// Docked tools.
    #[default]
    Docked,
    /// Floating tools.
    Floating,
}

/// What a [`ProducerNotes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProducerNotesEvent {
    /// The notes changed.
    #[args(notes)]
    Change(String),
}

/// the producer's running notes for the show, with a lamp while on air.
#[component]
pub fn ProducerNotes(props: ProducerNotesProps, cx: Scope<ProducerNotesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::PN_AIR()).lit(props.live).on(copy::PN_ON()).off(copy::PN_OFF()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
                .child(
                    rich_text_editor().label(copy::PN_LABEL()).value(props.notes).placeholder(copy::PN_PLACEHOLDER()).tools(split(copy::PN_TOOLS())).names(split(copy::PN_NAMES())).count(copy::PN_COUNT())
                        .variant(Prop::bind(move || match props.variant.get() { ProducerNotesVariant::Docked => RichTextEditorVariant::Docked, ProducerNotesVariant::Floating => RichTextEditorVariant::Floating }))
                        .on_change(move |t: &String| cx.emit(ProducerNotesEvent::Change(t.clone())))
                )
        })
    })
}
