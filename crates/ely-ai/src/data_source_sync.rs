//! 2581 DataSourceSync: keeping sources in sync: how often they sync, then each source with its state, when it last synced, and a key to sync it now. (compose 20975926)

use ely_nsh_base::{LoadingButtonVariant, Size, StackVariant, StatusDotVariant, dropdown_menu, label, loading_button, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataSourceSync`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataSourceSyncProps {
    /// Each source.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// When each last synced.
    #[prop(default)]
    pub last: Prop<Vec<SharedString>>,
    /// 0 synced, 1 syncing, 2 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// How often they sync.
    #[prop(default)]
    pub schedule: Prop<u32>,
    /// Outline, primary or accent.
    #[prop(default)]
    pub variant: Prop<DataSourceSyncVariant>,
}

/// The looks of [`DataSourceSync`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataSourceSyncVariant {
    /// Outline.
    #[default]
    Outline,
    /// Primary.
    Primary,
    /// Accent.
    Accent,
}

/// What a [`DataSourceSync`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataSourceSyncEvent {
    /// A source was synced.
    #[args(source)]
    Sync(u32),
    /// A schedule was picked.
    #[args(schedule)]
    Schedule(u32),
}

/// keeping sources in sync: how often they sync, then each source with its state, when it last synced, and a key to sync it now.
#[component]
pub fn DataSourceSync(props: DataSourceSyncProps, cx: Scope<DataSourceSyncEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.sources.get().into_iter().enumerate().map(move |(i, s)| { let st = props.states.with(|v| v.get(i).copied().unwrap_or(0));
              stack().variant(StackVariant::Row)
                .child(status_dot().size(Size::Small).label(split(copy::DS_STATES()).get(st as usize).cloned().unwrap_or_default())
                  .variant(match st { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                .child(label().text(s).note(props.last.with(|l| l.get(i).cloned().unwrap_or_default())))
                .child(loading_button().label(copy::DS_SYNC()).loading(st == 1).size(Size::Small)
                  .variant(match props.variant.get() { DataSourceSyncVariant::Outline => LoadingButtonVariant::Outline, DataSourceSyncVariant::Primary => LoadingButtonVariant::Primary, DataSourceSyncVariant::Accent => LoadingButtonVariant::Accent })
                  .on_press(move || cx.emit(DataSourceSyncEvent::Sync(i as u32)))).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::DS_SCHEDULE()).items(split(copy::DS_SCHEDULES())).value(props.schedule).checked(copy::DS_CHECKED()).size(Size::Small)
                        .trigger(Prop::bind(move || split(copy::DS_SCHEDULES()).get(props.schedule.get() as usize).cloned().unwrap_or_default()))
                        .on_change(move |i: &u32| cx.emit(DataSourceSyncEvent::Schedule(*i)))
                )
                .child(
                    rows
                )
        })
    })
}
