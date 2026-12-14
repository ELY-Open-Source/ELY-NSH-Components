//! 1336 SampleEditor: editing one sample: its name and length, the waveform to select on, the edit tools, and the selection's start, end and length. (compose 39f40aa2)

use ely_nsh_base::{DescriptionListVariant, HeadingVariant, IconGlyph, Size, StackVariant, ToolbarVariant, WaveformEvent, description_list, heading, stack, toolbar, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SampleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SampleEditorProps {
    /// The sample name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// Bar or key tools.
    #[prop(default)]
    pub variant: Prop<SampleEditorVariant>,
}

/// The looks of [`SampleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SampleEditorVariant {
    /// A tool bar.
    #[default]
    Bar,
    /// Tool keys.
    Keys,
}

/// What a [`SampleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SampleEditorEvent {
    /// A tool was used: trim, fade in, fade out, normalize, reverse.
    #[args(tool)]
    Tool(u32),
    /// A region was chosen.
    #[args(start, end)]
    Select(f32, f32),
}

/// editing one sample: its name and length, the waveform to select on, the edit tools, and the selection's start, end and length.
#[component]
pub fn SampleEditor(props: SampleEditorProps, cx: Scope<SampleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let region = signal((0.0f32, props.duration.get_untracked()));
            let facts = move || { let (a, b) = region.get(); vec![SharedString::from(format!("{a:.2} s")), SharedString::from(format!("{b:.2} s")), SharedString::from(format!("{:.2} s", b - a))] };
            let glyphs = vec![IconGlyph::Minus, IconGlyph::ChevronUp, IconGlyph::ChevronDown, IconGlyph::Plus, IconGlyph::Restore];
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).index(Prop::bind(move || SharedString::from(format!("{:.1} s", props.duration.get())))).variant(HeadingVariant::Section)
                )
                .child(
                    toolbar().label(copy::SM_TOOLS()).tools(split(copy::SM_TOOL_NAMES())).glyphs(glyphs).groups(split(copy::SM_GROUPS())).members(vec![0, 1, 1, 2, 2]).more(copy::SM_MORE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SampleEditorVariant::Bar => ToolbarVariant::Bar, SampleEditorVariant::Keys => ToolbarVariant::Keys }))
                        .on_use(move |i: &u32| cx.emit(SampleEditorEvent::Tool(*i)))
                )
                .child(
                    waveform().label(props.name).peaks(props.peaks).duration(props.duration).labels(split(copy::SM_WORDS())).size(Size::Large)
                        .on_select(move |e: &WaveformEvent| if let WaveformEvent::Select(a, b) = e { region.set((*a, *b)); cx.emit(SampleEditorEvent::Select(*a, *b)) })
                )
                .child(
                    description_list().title(copy::SM_SELECTION()).terms(split(copy::SM_TERMS())).details(Prop::bind(facts)).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
