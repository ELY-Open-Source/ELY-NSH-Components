//! 1055 WorkspacePicker: choosing a workspace: a search over the workspaces this account belongs to as cards with their plan and members, and a key to create another. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CardGridVariant, Size, StackVariant, button, card_grid, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkspacePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkspacePickerProps {
    /// The workspaces.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each workspace's plan and member count.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// An even grid or masonry.
    #[prop(default)]
    pub variant: Prop<WorkspacePickerVariant>,
}

/// The looks of [`WorkspacePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkspacePickerVariant {
    /// An even grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`WorkspacePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkspacePickerEvent {
    /// A workspace was chosen.
    #[args(workspace)]
    Open(u32),
    /// Creating a workspace was asked for.
    Create,
}

/// choosing a workspace: a search over the workspaces this account belongs to as cards with their plan and members, and a key to create another.
#[component]
pub fn WorkspacePicker(props: WorkspacePickerProps, cx: Scope<WorkspacePickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || { let q = query.get().to_lowercase(); props.names.with(|n| n.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&q)).map(|(i, _)| i).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::WP_SEARCH()).placeholder(copy::WP_FIND()).clear(copy::WP_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    card_grid().label(copy::WP_LABEL())
                        .titles(Prop::bind(move || props.names.with(|n| keep().into_iter().filter_map(|i| n.get(i).cloned()).collect::<Vec<_>>())))
                        .meta(Prop::bind(move || props.details.with(|d| keep().into_iter().map(|i| d.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { WorkspacePickerVariant::Grid => CardGridVariant::Grid, WorkspacePickerVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(WorkspacePickerEvent::Open(*at as u32)) } })
                )
                .child(
                    button().label(copy::WP_NEW()).variant(ButtonVariant::Outline).on_press(move || cx.emit(WorkspacePickerEvent::Create))
                )
        })
    })
}
