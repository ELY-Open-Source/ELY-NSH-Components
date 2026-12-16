//! 1222 SdkSnippetTabs: the same call in each SDK: a switch between languages, the install line, and that language's snippet with a copy key. (compose 82517136)

use ely_nsh_base::{CodeBlockVariant, CodeVariant, Size, StackVariant, code, code_block, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SdkSnippetTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SdkSnippetTabsProps {
    /// The languages.
    #[prop(default)]
    pub languages: Prop<Vec<SharedString>>,
    /// Each language's install command.
    #[prop(default)]
    pub installs: Prop<Vec<SharedString>>,
    /// Each language's snippet.
    #[prop(default)]
    pub snippets: Prop<Vec<SharedString>>,
    /// Panel or bare code.
    #[prop(default)]
    pub variant: Prop<SdkSnippetTabsVariant>,
}

/// The looks of [`SdkSnippetTabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SdkSnippetTabsVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`SdkSnippetTabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SdkSnippetTabsEvent {
    /// A snippet was copied.
    #[args(language)]
    Copy(u32),
}

/// the same call in each SDK: a switch between languages, the install line, and that language's snippet with a copy key.
#[component]
pub fn SdkSnippetTabs(props: SdkSnippetTabsProps, cx: Scope<SdkSnippetTabsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let pick = move |v: &Vec<SharedString>| v.get(at.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::SN_LANGUAGE()).items(props.languages).value(Prop::bind(move || at.get())).size(Size::Small).on_change(move |i: &u32| at.set(*i))
                )
                .child(
                    code().text(Prop::bind(move || props.installs.with(pick))).variant(CodeVariant::Muted)
                )
                .child(
                    code_block().copy(copy::SN_COPY()).code(Prop::bind(move || props.snippets.with(pick))).title(Prop::bind(move || props.languages.with(pick)))
                        .variant(Prop::bind(move || match props.variant.get() { SdkSnippetTabsVariant::Panel => CodeBlockVariant::Panel, SdkSnippetTabsVariant::Bare => CodeBlockVariant::Bare }))
                        .on_copy(move || cx.emit(SdkSnippetTabsEvent::Copy(at.get())))
                )
        })
    })
}
