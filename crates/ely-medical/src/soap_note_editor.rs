//! 0859 SoapNoteEditor: writing a SOAP note: subjective, objective, assessment and plan as sections, each with its own page kept while moving between them, and a key to sign the note. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, PanelVariant, RichTextEditorVariant, button, panel, rich_text_editor, segmented_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SoapNoteEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SoapNoteEditorProps {
    /// Who the note is for.
    #[prop(default)]
    pub patient: Prop<SharedString>,
    /// Docked or floating tools.
    #[prop(default)]
    pub variant: Prop<SoapNoteEditorVariant>,
}

/// The looks of [`SoapNoteEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SoapNoteEditorVariant {
    /// Docked tools.
    #[default]
    Docked,
    /// Floating tools.
    Floating,
}

/// What a [`SoapNoteEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SoapNoteEditorEvent {
    /// The note was signed.
    #[args(sections)]
    Sign(Vec<String>),
}

/// writing a SOAP note: subjective, objective, assessment and plan as sections, each with its own page kept while moving between them, and a key to sign the note.
#[component]
pub fn SoapNoteEditor(props: SoapNoteEditorProps, cx: Scope<SoapNoteEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let pages = signal(vec![String::new(); 4]);
            let page = dynamic(move || {
                let i = at.get() as usize;
                rich_text_editor().label(split(copy::SN_SECTIONS())[i].clone()).value(SharedString::from(pages.with(|p| p[i].clone()))).placeholder(split(copy::SN_PROMPTS())[i].clone()).tools(split(copy::SN_TOOLS())).names(split(copy::SN_TOOL_NAMES())).count(copy::SN_COUNT())
                    .variant(match props.variant.get() { SoapNoteEditorVariant::Docked => RichTextEditorVariant::Docked, SoapNoteEditorVariant::Floating => RichTextEditorVariant::Floating })
                    .on_change(move |t: &String| pages.update(|p| p[i] = t.clone())).into_element()
            });
            panel().title(copy::SN_TITLE()).meta(props.patient).variant(PanelVariant::Ruled)
                .child(
                    segmented_nav().label(copy::SN_NAV()).items(split(copy::SN_SECTIONS())).current(Prop::bind(move || at.get())).on_change(move |i: &u32| at.set(*i))
                )
                .child(
                    page
                )
                .child(
                    button().label(copy::SN_SIGN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || pages.with(|p| p.iter().all(|x| x.trim().is_empty())))).on_press(move || cx.emit(SoapNoteEditorEvent::Sign(pages.get())))
                )
        })
    })
}
