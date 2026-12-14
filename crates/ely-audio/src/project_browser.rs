//! 1291 ProjectBrowser: the projects on disk: a search over them, the folders and project files, and the chosen project's tempo, length and last save. (compose 39f40aa2)

use ely_nsh_base::{DescriptionListVariant, FileBrowserVariant, Size, StackVariant, description_list, file_browser, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProjectBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProjectBrowserProps {
    /// The folders from the top down to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The folders in the one shown.
    #[prop(default)]
    pub folders: Prop<Vec<SharedString>>,
    /// The projects: name, size in bytes, when it changed, kind.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each project's tempo, length and key.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// List or grid view.
    #[prop(default)]
    pub variant: Prop<ProjectBrowserVariant>,
}

/// The looks of [`ProjectBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProjectBrowserVariant {
    /// A list.
    #[default]
    List,
    /// A grid.
    Grid,
}

/// What a [`ProjectBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProjectBrowserEvent {
    /// A project was opened.
    #[args(project)]
    Open(u32),
    /// A folder was opened.
    #[args(folder)]
    Enter(u32),
    /// The search changed.
    #[args(query)]
    Search(String),
}

/// the projects on disk: a search over them, the folders and project files, and the chosen project's tempo, length and last save.
#[component]
pub fn ProjectBrowser(props: ProjectBrowserProps, cx: Scope<ProjectBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(0u32);
            let facts = move || props.details.with(|d| d.get(shown.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::PJ_SEARCH()).placeholder(copy::PJ_SEARCH_HINT()).clear(copy::PJ_CLEAR()).size(Size::Small).on_change(move |q: &String| cx.emit(ProjectBrowserEvent::Search(q.clone())))
                )
                .child(
                    file_browser().label(copy::PJ_FILES()).path(props.path).folders(props.folders).rows(props.rows).labels(ely_nsh_base::copy::parts_n(copy::PJ_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { ProjectBrowserVariant::List => FileBrowserVariant::List, ProjectBrowserVariant::Grid => FileBrowserVariant::Grid }))
                        .on_open(move |i: &u32| { shown.set(*i); cx.emit(ProjectBrowserEvent::Open(*i)) })
                        .on_enter(move |i: &u32| cx.emit(ProjectBrowserEvent::Enter(*i)))
                )
                .child(
                    description_list().title(copy::PJ_DETAILS()).terms(split(copy::PJ_TERMS())).details(Prop::bind(facts)).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
