//! 1027 SkillTree: skills that unlock one another: the tree of skills with locked ones dimmed, the skill chosen with what it needs first and its progress, and a key to start it. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, ProgressBarVariant, StackVariant, TreeItem, button, description_list, progress_bar, stack, tree_select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkillTree`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkillTreeProps {
    /// The skills.
    #[prop(default)]
    pub skills: Prop<Vec<SharedString>>,
    /// Each skill's parent skill; a skill that is its own parent is a root.
    #[prop(default)]
    pub parents: Prop<Vec<u32>>,
    /// What each skill needs first.
    #[prop(default)]
    pub needs: Prop<Vec<SharedString>>,
    /// Each skill's progress, 0 to 100.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// The skills not yet unlocked.
    #[prop(default)]
    pub locked: Prop<Vec<u32>>,
    /// Fill or cell bar.
    #[prop(default)]
    pub variant: Prop<SkillTreeVariant>,
}

/// The looks of [`SkillTree`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkillTreeVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A cell bar.
    Cells,
}

/// What a [`SkillTree`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkillTreeEvent {
    /// Starting a skill was asked for.
    #[args(skill)]
    Start(u32),
}

/// skills that unlock one another: the tree of skills with locked ones dimmed, the skill chosen with what it needs first and its progress, and a key to start it.
#[component]
pub fn SkillTree(props: SkillTreeProps, cx: Scope<SkillTreeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            fn grow(i: usize, skills: &[SharedString], parents: &[u32], locked: &[u32]) -> TreeItem {
                TreeItem::new(i.to_string(), skills[i].clone()).disabled(locked.contains(&(i as u32)))
                    .children((0..skills.len()).filter(|j| *j != i && parents.get(*j) == Some(&(i as u32))).map(|j| grow(j, skills, parents, locked)))
            }
            let at = signal(None::<usize>);
            let items = move || props.skills.with(|s| props.parents.with(|p| props.locked.with(|l| (0..s.len()).filter(|i| p.get(*i).is_none_or(|x| *x as usize == *i)).map(|i| grow(i, s, p, l)).collect::<Vec<_>>())));
            stack().variant(StackVariant::Column)
                .child(
                    tree_select().label(copy::SK_LABEL()).items(Prop::bind(items)).placeholder(copy::SK_PICK()).on_change(move |v: &String| at.set(v.parse().ok()))
                )
                .child(
                    description_list().title(copy::SK_NEEDS_TITLE()).terms(vec![SharedString::from(copy::SK_NEEDS())]).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![at.get().and_then(|i| props.needs.with(|n| n.get(i).cloned())).unwrap_or_else(|| SharedString::from(copy::SK_NONE()))]))
                )
                .child(
                    progress_bar().label(copy::SK_PROGRESS()).value(Prop::bind(move || at.get().and_then(|i| props.progress.with(|p| p.get(i).copied())).unwrap_or(0.0))).format(copy::SK_FORMAT())
                        .variant(Prop::bind(move || match props.variant.get() { SkillTreeVariant::Fill => ProgressBarVariant::Fill, SkillTreeVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    button().label(copy::SK_START()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get().is_none_or(|i| props.locked.with(|l| l.contains(&(i as u32))))))
                        .on_press(move || { if let Some(i) = at.get() { cx.emit(SkillTreeEvent::Start(i as u32)) } })
                )
        })
    })
}
