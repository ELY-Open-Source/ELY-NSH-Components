//! 0884 ImagingReportEditor: writing an imaging report: a template picked to start from, the report in Markdown with a preview, normal findings dropped in from chips, and a key to finalise. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, MarkdownEditorVariant, Size, StackVariant, button, button_group, markdown_editor, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImagingReportEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImagingReportEditorProps {
    /// The templates' names.
    #[prop(default)]
    pub templates: Prop<Vec<SharedString>>,
    /// Each template's text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// Normal-finding phrases to drop in.
    #[prop(default)]
    pub phrases: Prop<Vec<SharedString>>,
    /// Split panes or tabs.
    #[prop(default)]
    pub variant: Prop<ImagingReportEditorVariant>,
    /// The pane height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ImagingReportEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImagingReportEditorVariant {
    /// Split panes.
    #[default]
    Split,
    /// Tabs.
    Tabs,
}

/// What a [`ImagingReportEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImagingReportEditorEvent {
    /// The report was finalised.
    #[args(report)]
    Finalise(String),
}

/// writing an imaging report: a template picked to start from, the report in Markdown with a preview, normal findings dropped in from chips, and a key to finalise.
#[component]
pub fn ImagingReportEditor(props: ImagingReportEditorProps, cx: Scope<ImagingReportEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tpl = signal(0u32);
            let text = signal(String::new());
            effect(move || text.set(props.bodies.with(|b| b.get(tpl.get() as usize).map(|x| x.to_string()).unwrap_or_default())));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::IE_TEMPLATE()).items(props.templates).current(Prop::bind(move || tpl.get())).size(Size::Small).on_change(move |i: &u32| tpl.set(*i))
                )
                .child(
                    markdown_editor().label(copy::IE_REPORT()).value(Prop::bind(move || SharedString::from(text.get()))).labels(split(copy::IE_WORDS())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { ImagingReportEditorVariant::Split => MarkdownEditorVariant::Split, ImagingReportEditorVariant::Tabs => MarkdownEditorVariant::Tabs }))
                        .on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    button_group().label(copy::IE_PHRASES()).items(props.phrases).size(Size::Small)
                        .on_press(move |i: &u32| { let p = props.phrases.with(|p| p.get(*i as usize).map(|x| x.to_string()).unwrap_or_default()); text.update(|t| { if !t.is_empty() { t.push('\n') } t.push_str(&p) }) })
                )
                .child(
                    button().label(copy::IE_FINALISE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || text.with(|t| t.trim().is_empty()))).on_press(move || cx.emit(ImagingReportEditorEvent::Finalise(text.get())))
                )
        })
    })
}
