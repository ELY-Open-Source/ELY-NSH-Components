//! 1171 ConflictResolver: one merge conflict: our side and theirs side by side, a choice to keep ours, theirs or both, the result in an editor that takes hand edits, and a key to mark it resolved. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, DiffViewerVariant, PanelVariant, Size, button, code_editor, diff_viewer, panel, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConflictResolver`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConflictResolverProps {
    /// The conflicted file.
    #[prop(default)]
    pub path: Prop<SharedString>,
    /// Our lines.
    #[prop(default)]
    pub ours: Prop<Vec<SharedString>>,
    /// Their lines.
    #[prop(default)]
    pub theirs: Prop<Vec<SharedString>>,
    /// Ruled or ink.
    #[prop(default)]
    pub variant: Prop<ConflictResolverVariant>,
}

/// The looks of [`ConflictResolver`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConflictResolverVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`ConflictResolver`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConflictResolverEvent {
    /// The conflict was marked resolved: 0 ours, 1 theirs, 2 both, 3 hand edit; and the result.
    #[args(choice, text)]
    Resolve(u32, String),
}

/// one merge conflict: our side and theirs side by side, a choice to keep ours, theirs or both, the result in an editor that takes hand edits, and a key to mark it resolved.
#[component]
pub fn ConflictResolver(props: ConflictResolverProps, cx: Scope<ConflictResolverEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let hand = signal(None::<String>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let join = |v: Vec<SharedString>| v.iter().map(|l| l.to_string()).collect::<Vec<_>>().join("\n");
            let merged = move || hand.get().unwrap_or_else(|| match pick.get() { 0 => join(props.ours.get()), 1 => join(props.theirs.get()), _ => join(props.ours.get().into_iter().chain(props.theirs.get()).collect()) });
            panel().title(props.path).meta(copy::CR_META())
                .variant(Prop::bind(move || match props.variant.get() { ConflictResolverVariant::Ruled => PanelVariant::Ruled, ConflictResolverVariant::Ink => PanelVariant::Ink }))
                .child(
                    diff_viewer().label(copy::CR_LABEL()).titles(split(copy::CR_SIDES())).before(props.ours).after(props.theirs).counts(split(copy::CR_COUNTS())).modes(split(copy::CR_MODES())).variant(DiffViewerVariant::Split)
                )
                .child(
                    radio_group().label(copy::CR_KEEP()).items(split(copy::CR_CHOICES())).value(Prop::bind(move || pick.get())).size(Size::Small).on_change(move |i: &u32| { hand.set(None); pick.set(*i) })
                )
                .child(
                    code_editor().label(copy::CR_RESULT()).filename(props.path).labels(split(copy::CR_EDITOR_WORDS())).size(Size::Small).value(Prop::bind(move || SharedString::from(merged())))
                        .on_change(move |v: &String| hand.set(Some(v.clone())))
                )
                .child(
                    button().label(copy::CR_MARK()).variant(ButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(ConflictResolverEvent::Resolve(if hand.with(|h| h.is_some()) { 3 } else { pick.get() }, merged())))
                )
        })
    })
}
