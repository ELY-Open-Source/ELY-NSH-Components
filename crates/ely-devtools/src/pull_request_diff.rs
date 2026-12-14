//! 1167 PullRequestDiff: a pull request's changes file by file: a strip of files with their added and removed counts, the chosen file's diff side by side or unified, and a box to mark it viewed. (compose 849b3d11)

use ely_nsh_base::{DiffViewerVariant, Size, StackVariant, checkbox, diff_viewer, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PullRequestDiff`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PullRequestDiffProps {
    /// The changed files.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's text before.
    #[prop(default)]
    pub befores: Prop<Vec<SharedString>>,
    /// Each file's text after.
    #[prop(default)]
    pub afters: Prop<Vec<SharedString>>,
    /// Split or unified at first.
    #[prop(default)]
    pub variant: Prop<PullRequestDiffVariant>,
}

/// The looks of [`PullRequestDiff`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PullRequestDiffVariant {
    /// Side by side.
    #[default]
    Split,
    /// Unified.
    Unified,
}

/// What a [`PullRequestDiff`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PullRequestDiffEvent {
    /// A file was marked viewed or not.
    #[args(file, viewed)]
    Viewed(u32, bool),
}

/// a pull request's changes file by file: a strip of files with their added and removed counts, the chosen file's diff side by side or unified, and a box to mark it viewed.
#[component]
pub fn PullRequestDiff(props: PullRequestDiffProps, cx: Scope<PullRequestDiffEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let seen = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lines = |v: &Vec<SharedString>, i: usize| v.get(i).map(|t| t.lines().map(|l| SharedString::from(l.to_string())).collect::<Vec<_>>()).unwrap_or_default();
            let tally = move |i: usize| props.befores.with(|b| props.afters.with(|a| { let (old, new) = (lines(b, i), lines(a, i)); SharedString::from(copy::PD_TALLY().replace("{added}", &new.iter().filter(|l| !old.contains(l)).count().to_string()).replace("{removed}", &old.iter().filter(|l| !new.contains(l)).count().to_string())) }));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::PD_FILES()).items(props.files).current(Prop::bind(move || at.get())).size(Size::Small)
                        .counts(Prop::bind(move || props.files.with(|f| (0..f.len()).map(tally).collect::<Vec<_>>())))
                        .on_change(move |i: &u32| at.set(*i))
                )
                .child(
                    diff_viewer().label(copy::PD_LABEL()).titles(split(copy::PD_SIDES())).counts(split(copy::PD_COUNTS())).modes(split(copy::PD_MODES()))
                        .before(Prop::bind(move || props.befores.with(|b| lines(b, at.get() as usize))))
                        .after(Prop::bind(move || props.afters.with(|a| lines(a, at.get() as usize))))
                        .variant(Prop::bind(move || match props.variant.get() { PullRequestDiffVariant::Split => DiffViewerVariant::Split, PullRequestDiffVariant::Unified => DiffViewerVariant::Unified }))
                )
                .child(
                    checkbox().label(copy::PD_VIEWED()).size(Size::Small).checked(Prop::bind(move || seen.with(|s| s.contains(&at.get()))))
                        .on_change(move |v: &bool| { let f = at.get(); seen.update(|s| if *v { s.push(f) } else { s.retain(|x| *x != f) }); cx.emit(PullRequestDiffEvent::Viewed(f, *v)) })
                )
        })
    })
}
