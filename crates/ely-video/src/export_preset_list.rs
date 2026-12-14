//! 1475 ExportPresetList: the export presets with what each makes, and an export key with the other presets in its menu. (compose dd463052)

use ely_nsh_base::{ListVariant, Size, SplitButtonVariant, StackVariant, list, split_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExportPresetList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExportPresetListProps {
    /// The presets.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// A line under each.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<ExportPresetListVariant>,
}

/// The looks of [`ExportPresetList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExportPresetListVariant {
    /// Rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`ExportPresetList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExportPresetListEvent {
    /// A preset was chosen.
    #[args(preset)]
    Select(u32),
    /// Export was pressed for a preset.
    #[args(preset)]
    Export(u32),
}

/// the export presets with what each makes, and an export key with the other presets in its menu.
#[component]
pub fn ExportPresetList(props: ExportPresetListProps, cx: Scope<ExportPresetListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(0u32);
            let others = move || props.presets.with(|p| p.iter().enumerate().filter(|(i, _)| *i as u32 != chosen.get()).map(|(_, n)| n.clone()).collect::<Vec<_>>());
            let other = move |i: u32| if i >= chosen.get() { i + 1 } else { i };
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::EP_LIST()).items(props.presets).descriptions(props.details).empty(copy::EP_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ExportPresetListVariant::Rows => ListVariant::Rows, ExportPresetListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| { chosen.set(*i); cx.emit(ExportPresetListEvent::Select(*i)) })
                )
                .child(
                    split_button().label(copy::EP_EXPORT()).items(Prop::bind(others)).more(copy::EP_MORE()).variant(SplitButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(ExportPresetListEvent::Export(chosen.get())))
                        .on_select(move |i: &u32| cx.emit(ExportPresetListEvent::Export(other(*i))))
                )
        })
    })
}
