//! 1261 GitPanel: source control in an editor: the branch, the changed files with their status to tick for staging, a commit message, and a split key to commit or commit and push. (compose 849b3d11)

use ely_nsh_base::{BadgeVariant, CheckboxGroupVariant, Size, SplitButtonVariant, StackVariant, TextVariant, badge, checkbox_group, split_button, stack, text, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GitPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GitPanelProps {
    /// The branch checked out.
    #[prop(default)]
    pub branch: Prop<SharedString>,
    /// The changed files.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's status letter.
    #[prop(default)]
    pub statuses: Prop<Vec<SharedString>>,
    /// The files staged.
    #[prop(default)]
    pub staged: Prop<Vec<SharedString>>,
    /// A list or a card set.
    #[prop(default)]
    pub variant: Prop<GitPanelVariant>,
}

/// The looks of [`GitPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GitPanelVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Cards,
}

/// What a [`GitPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GitPanelEvent {
    /// A commit was made: 0 commit, then the menu's in order.
    #[args(action, message, files)]
    Commit(u32, String, Vec<String>),
}

/// source control in an editor: the branch, the changed files with their status to tick for staging, a commit message, and a split key to commit or commit and push.
#[component]
pub fn GitPanel(props: GitPanelProps, cx: Scope<GitPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let message = signal(String::new());
            let staged = signal(props.staged.get_untracked());
            effect(move || staged.set(props.staged.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let send = move |k: u32| cx.emit(GitPanelEvent::Commit(k, message.get(), staged.get().iter().map(|x| x.to_string()).collect()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(props.branch).variant(BadgeVariant::Ink).size(Size::Small)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::GT_CHANGES().replace("{n}", &props.files.with(|f| f.len()).to_string()))))
                        )
                )
                .child(
                    checkbox_group().label(copy::GT_STAGE()).size(Size::Small)
                        .items(Prop::bind(move || props.files.with(|f| props.statuses.with(|s| (0..f.len()).map(|i| SharedString::from(format!("{} {}", s.get(i).cloned().unwrap_or_default(), f[i]))).collect::<Vec<_>>()))))
                        .value(Prop::bind(move || props.files.with(|f| props.statuses.with(|s| (0..f.len()).filter(|i| staged.with(|g| g.contains(&f[*i]))).map(|i| SharedString::from(format!("{} {}", s.get(i).cloned().unwrap_or_default(), f[i]))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { GitPanelVariant::List => CheckboxGroupVariant::List, GitPanelVariant::Cards => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| staged.set(v.iter().map(|x| SharedString::from(x.split_once(' ').map(|p| p.1).unwrap_or(x).to_string())).collect()))
                )
                .child(
                    text_area().label(copy::GT_MESSAGE()).placeholder(copy::GT_MESSAGE_HINT()).max(500).on_change(move |v: &String| message.set(v.clone()))
                )
                .child(
                    split_button().label(copy::GT_COMMIT()).items(split(copy::GT_MORE_ITEMS())).more(copy::GT_MORE()).variant(SplitButtonVariant::Primary).size(Size::Small)
                        .on_press(move || send(0))
                        .on_select(move |i: &u32| send(i + 1))
                )
        })
    })
}
