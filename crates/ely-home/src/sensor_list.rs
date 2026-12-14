//! 1547 SensorList: every sensor in a table: its room, its state and its battery; a row opens the sensor. (compose 7fde77d6)

use ely_nsh_base::{DataTableVariant, HeadingVariant, Size, StackVariant, data_table, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SensorList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SensorListProps {
    /// The sensors: name, room, state and battery.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<SensorListVariant>,
}

/// The looks of [`SensorList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SensorListVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`SensorList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SensorListEvent {
    /// A sensor was opened.
    #[args(index)]
    Select(u32),
}

/// every sensor in a table: its room, its state and its battery; a row opens the sensor.
#[component]
pub fn SensorList(props: SensorListProps, cx: Scope<SensorListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SL_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    data_table().columns(split(copy::SL_COLUMNS())).rows(props.rows).label(copy::SL_TITLE()).empty(copy::SL_EMPTY()).sort(copy::SL_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SensorListVariant::Outline => DataTableVariant::Outline, SensorListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(SensorListEvent::Select(*i)))
                )
        })
    })
}
