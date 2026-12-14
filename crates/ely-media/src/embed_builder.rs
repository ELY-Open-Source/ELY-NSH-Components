//! 2064 EmbedBuilder: making embed code for a story or clip: the width, whether it autoplays and starts muted, the code it makes, and a copy key. (compose 91068e5b)

use ely_nsh_base::{ChipSelectVariant, CodeBlockVariant, SegmentedControlVariant, Size, StackVariant, chip_select, code_block, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmbedBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmbedBuilderProps {
    /// What is embedded.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// A panel or bare code.
    #[prop(default)]
    pub variant: Prop<EmbedBuilderVariant>,
}

/// The looks of [`EmbedBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmbedBuilderVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`EmbedBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmbedBuilderEvent {
    /// The code was copied.
    Copy,
}

/// making embed code for a story or clip: the width, whether it autoplays and starts muted, the code it makes, and a copy key.
#[component]
pub fn EmbedBuilder(props: EmbedBuilderProps, cx: Scope<EmbedBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let width = signal(0u32);
            let play = signal(Vec::<SharedString>::new());
            let snippet = move || { let w = ["100%", "640", "400"][width.get().min(2) as usize]; let p = play.get(); let names = split(copy::EB_OPTIONS());
              let auto = if p.contains(&names[0]) { " autoplay" } else { "" }; let mute = if p.contains(&names[1]) { " muted" } else { "" };
              SharedString::from(format!("<iframe src=\"{}\" width=\"{w}\"{auto}{mute}></iframe>", props.url.get())) };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::EB_WIDTH()).items(split(copy::EB_WIDTHS())).value(Prop::bind(move || width.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| width.set(*i))
                )
                .child(
                    chip_select().label(copy::EB_PLAYBACK()).items(split(copy::EB_OPTIONS())).value(Prop::bind(move || play.get())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .on_change(move |v: &Vec<String>| play.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    code_block().code(Prop::bind(move || snippet())).title(copy::EB_TITLE()).copy(copy::EB_COPY()).marked(Vec::<u32>::new())
                        .variant(Prop::bind(move || match props.variant.get() { EmbedBuilderVariant::Panel => CodeBlockVariant::Panel, EmbedBuilderVariant::Bare => CodeBlockVariant::Bare }))
                        .on_copy(move || cx.emit(EmbedBuilderEvent::Copy))
                )
        })
    })
}
