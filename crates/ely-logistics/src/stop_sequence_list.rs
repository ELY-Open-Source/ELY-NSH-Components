//! 0780 StopSequenceList: the order of the day's stops, each a slot moved up or down or removed, with the next stop named above. (compose ad5a89da)

use ely_nsh_base::{DynamicFieldListVariant, MonoReadoutVariant, StackVariant, dynamic_field_list, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StopSequenceList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StopSequenceListProps {
    /// The stops, in order.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// Slots or rows.
    #[prop(default)]
    pub variant: Prop<StopSequenceListVariant>,
}

/// The looks of [`StopSequenceList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StopSequenceListVariant {
    /// Slots.
    #[default]
    Slots,
    /// Rows.
    Rows,
}

/// What a [`StopSequenceList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StopSequenceListEvent {
    /// The order changed.
    #[args(stops)]
    Change(Vec<String>),
}

/// the order of the day's stops, each a slot moved up or down or removed, with the next stop named above.
#[component]
pub fn StopSequenceList(props: StopSequenceListProps, cx: Scope<StopSequenceListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let order = signal(Vec::<String>::new());
            effect(move || order.set(props.stops.with(|s| s.iter().map(|x| x.to_string()).collect())));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::SQ_NEXT()).value(Prop::bind(move || SharedString::from(order.with(|o| o.first().cloned().unwrap_or_default())))).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    dynamic_field_list().title(copy::SQ_TITLE()).item_label(copy::SQ_SLOT()).items(props.stops).max(40).add(copy::SQ_ADD()).limit(copy::SQ_LIMIT()).actions(split(copy::SQ_ACTIONS()))
                        .variant(Prop::bind(move || match props.variant.get() { StopSequenceListVariant::Slots => DynamicFieldListVariant::Slots, StopSequenceListVariant::Rows => DynamicFieldListVariant::Rows }))
                        .on_change(move |v: &Vec<String>| { order.set(v.clone()); cx.emit(StopSequenceListEvent::Change(v.clone())) })
                )
        })
    })
}
