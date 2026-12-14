//! 1398 MarkerList: the edit's markers as a table of timecode, name and note, with the color for a new marker. (compose dd463052)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, color_swatch_picker, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarkerList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarkerListProps {
    /// The rows: timecode, name, note.
    #[prop(default)]
    pub markers: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<MarkerListVariant>,
}

/// The looks of [`MarkerList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarkerListVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`MarkerList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkerListEvent {
    /// A marker was chosen.
    #[args(marker)]
    Select(u32),
    /// The marker color changed.
    #[args(swatch)]
    Color(u32),
}

/// the edit's markers as a table of timecode, name and note, with the color for a new marker.
#[component]
pub fn MarkerList(props: MarkerListProps, cx: Scope<MarkerListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::ML_TABLE()).columns(split(copy::ML_COLUMNS())).rows(props.markers).empty(copy::ML_EMPTY()).sort(copy::ML_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MarkerListVariant::Outline => DataTableVariant::Outline, MarkerListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(MarkerListEvent::Select(*i)))
                )
                .child(
                    color_swatch_picker().label(copy::ML_COLOR()).names(split(copy::ML_SWATCHES())).size(Size::Small).on_change(move |i: &u32| cx.emit(MarkerListEvent::Color(*i)))
                )
        })
    })
}
