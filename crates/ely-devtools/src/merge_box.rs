//! 1170 MergeBox: the merge gate of a pull request: whether it can merge, each check with its state, a box to delete the branch after, and a split key that merges by the chosen method. (compose 82517136)

use ely_nsh_base::{AlertVariant, PanelVariant, Size, SplitButtonVariant, alert, checkbox, list, panel, split_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MergeBox`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MergeBoxProps {
    /// The checks.
    #[prop(default)]
    pub checks: Prop<Vec<SharedString>>,
    /// Each check: 0 passed, 1 running, 2 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// The branch conflicts with the base.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Ruled or inset.
    #[prop(default)]
    pub variant: Prop<MergeBoxVariant>,
}

/// The looks of [`MergeBox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MergeBoxVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`MergeBox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MergeBoxEvent {
    /// A merge was asked for: 0 merge, 1 squash, 2 rebase; and whether to delete the branch.
    #[args(method, delete_branch)]
    Merge(u32, bool),
}

/// the merge gate of a pull request: whether it can merge, each check with its state, a box to delete the branch after, and a split key that merges by the chosen method.
#[component]
pub fn MergeBox(props: MergeBoxProps, cx: Scope<MergeBoxEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            let drop = signal(true);
            let word = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let passing = move || props.states.with(|s| s.iter().filter(|x| **x == 0).count());
            let blocked = move || props.invalid.get() || props.states.with(|s| s.iter().any(|x| *x != 0));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::MB_TITLE()).meta(Prop::bind(move || SharedString::from(copy::MB_PASSING().replace("{n}", &passing().to_string()).replace("{total}", &props.states.with(|s| s.len()).to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { MergeBoxVariant::Ruled => PanelVariant::Ruled, MergeBoxVariant::Inset => PanelVariant::Inset }))
                .child(
                    alert().action("").dismiss("")
                        .title(Prop::bind(move || word(copy::MB_VERDICTS(), if props.invalid.get() { 2 } else if blocked() { 1 } else { 0 })))
                        .body(Prop::bind(move || word(copy::MB_VERDICT_BODIES(), if props.invalid.get() { 2 } else if blocked() { 1 } else { 0 })))
                        .variant(Prop::bind(move || if props.invalid.get() { AlertVariant::Danger } else if blocked() { AlertVariant::Warning } else { AlertVariant::Success }))
                )
                .child(
                    list().label(copy::MB_CHECKS()).items(props.checks).empty(copy::MB_NO_CHECKS()).size(Size::Small)
                        .descriptions(Prop::bind(move || props.states.with(|s| s.iter().map(|x| word(copy::MB_STATES(), (*x).min(2))).collect::<Vec<_>>())))
                )
                .child(
                    checkbox().label(copy::MB_DELETE()).checked(Prop::bind(move || drop.get())).size(Size::Small).on_change(move |v: &bool| drop.set(*v))
                )
                .child(
                    split_button().items(split(copy::MB_METHODS())).more(copy::MB_MORE()).variant(SplitButtonVariant::Primary).disabled(Prop::bind(blocked))
                        .label(Prop::bind(move || word(copy::MB_METHODS(), method.get())))
                        .on_press(move || cx.emit(MergeBoxEvent::Merge(method.get(), drop.get())))
                        .on_select(move |i: &u32| method.set(*i))
                )
        })
    })
}
