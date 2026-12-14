//! 1572 FilterLife: a filter's life left, when it was last changed, and keys to order a new one or reset the count. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, ProgressBarVariant, RelativeTimeVariant, Size, StackVariant, button_group, progress_bar, relative_time, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FilterLife`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FilterLifeProps {
    /// The filter.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The life left, 0 to 100.
    #[prop(default)]
    pub left: Prop<f64>,
    /// When it was last changed, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub changed: Prop<f64>,
    /// Fill or scan bar.
    #[prop(default)]
    pub variant: Prop<FilterLifeVariant>,
}

/// The looks of [`FilterLife`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FilterLifeVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A scan bar.
    Scan,
}

/// What a [`FilterLife`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterLifeEvent {
    /// A key was pressed: 0 order, 1 reset.
    #[args(action)]
    Act(u32),
}

/// a filter's life left, when it was last changed, and keys to order a new one or reset the count.
#[component]
pub fn FilterLife(props: FilterLifeProps, cx: Scope<FilterLifeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(props.name).value(props.left).format(copy::FL_LEFT())
                        .variant(Prop::bind(move || match props.variant.get() { FilterLifeVariant::Fill => ProgressBarVariant::Fill, FilterLifeVariant::Scan => ProgressBarVariant::Scan }))
                )
                .child(
                    relative_time().time(props.changed).label(copy::FL_CHANGED()).units(split(copy::FL_UNITS())).variant(RelativeTimeVariant::Stamp)
                )
                .child(
                    button_group().label(copy::FL_ACTIONS()).items(split(copy::FL_KEYS())).variant(ButtonGroupVariant::Outline).size(Size::Small).on_press(move |k: &u32| cx.emit(FilterLifeEvent::Act(*k)))
                )
        })
    })
}
