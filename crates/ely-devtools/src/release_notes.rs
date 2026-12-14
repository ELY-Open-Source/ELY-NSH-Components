//! 1176 ReleaseNotes: what a release holds: a menu of versions, the release date and change count, the changes under sticky feature, fix and breaking bands, and the files to download. (compose 849b3d11)

use ely_nsh_base::{DescriptionListVariant, DropdownMenuVariant, ListVariant, Size, StackVariant, StickyHeaderVariant, description_list, dropdown_menu, list, stack, sticky_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReleaseNotes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReleaseNotesProps {
    /// The releases, newest first.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// When each was released.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// The changes in the chosen release.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Each change's kind: 0 feature, 1 fix, 2 breaking.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// The files attached to it.
    #[prop(default)]
    pub assets: Prop<Vec<SharedString>>,
    /// Rows or cells for the facts.
    #[prop(default)]
    pub variant: Prop<ReleaseNotesVariant>,
}

/// The looks of [`ReleaseNotes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReleaseNotesVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ReleaseNotes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReleaseNotesEvent {
    /// Another release was chosen.
    #[args(release)]
    Version(u32),
    /// A file was asked for.
    #[args(asset)]
    Download(u32),
}

/// what a release holds: a menu of versions, the release date and change count, the changes under sticky feature, fix and breaking bands, and the files to download.
#[component]
pub fn ReleaseNotes(props: ReleaseNotesProps, cx: Scope<ReleaseNotesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = move || props.kinds.with(|k| { let mut o = (0..k.len()).collect::<Vec<_>>(); o.sort_by_key(|i| k[*i].min(2)); o });
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::RN_VERSION()).items(props.versions).value(Prop::bind(move || at.get())).checked(copy::RN_CHECKED()).variant(DropdownMenuVariant::Field).size(Size::Small)
                        .trigger(Prop::bind(move || props.versions.with(|v| v.get(at.get() as usize).cloned().unwrap_or_default())))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(ReleaseNotesEvent::Version(*i)) })
                )
                .child(
                    description_list().title("").terms(split(copy::RN_TERMS()))
                        .details(Prop::bind(move || vec![props.dates.with(|d| d.get(at.get() as usize).cloned().unwrap_or_default()), SharedString::from(props.notes.with(|n| n.len()).to_string())]))
                        .variant(Prop::bind(move || match props.variant.get() { ReleaseNotesVariant::Rows => DescriptionListVariant::Rows, ReleaseNotesVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    sticky_header().label(copy::RN_LABEL()).sections(split(copy::RN_KINDS())).variant(StickyHeaderVariant::Rule)
                        .counts(Prop::bind(move || props.kinds.with(|k| (0..3).map(|n| k.iter().filter(|x| (**x).min(2) == n).count() as u32).collect::<Vec<_>>())))
                        .rows(Prop::bind(move || props.notes.with(|n| order().into_iter().map(|i| n.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                )
                .child(
                    list().label(copy::RN_ASSETS()).items(props.assets).empty(copy::RN_NO_ASSETS()).variant(ListVariant::Index).size(Size::Small).on_select(move |i: &u32| cx.emit(ReleaseNotesEvent::Download(*i)))
                )
        })
    })
}
