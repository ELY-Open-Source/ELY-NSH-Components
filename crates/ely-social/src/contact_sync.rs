//! 1951 ContactSync: your address book in the app: a sync switch, when it last ran, how many contacts are here, a sync-now key and a remove that asks first. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, InlineConfirmVariant, KpiStripVariant, RelativeTimeVariant, StackVariant, SwitchVariant, button, caption, inline_confirm, kpi_strip, relative_time, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContactSync`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContactSyncProps {
    /// Contacts sync.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// When it last ran, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub last: Prop<f64>,
    /// Contacts uploaded and contacts found here.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// A strip or ink figures.
    #[prop(default)]
    pub variant: Prop<ContactSyncVariant>,
}

/// The looks of [`ContactSync`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContactSyncVariant {
    /// Figures on a strip.
    #[default]
    Strip,
    /// Figures in ink.
    Ink,
}

/// What a [`ContactSync`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContactSyncEvent {
    /// Syncing was turned on or off.
    #[args(on)]
    Change(bool),
    /// A sync was run.
    Sync,
    /// The uploaded contacts were removed.
    Remove,
}

/// your address book in the app: a sync switch, when it last ran, how many contacts are here, a sync-now key and a remove that asks first.
#[component]
pub fn ContactSync(props: ContactSyncProps, cx: Scope<ContactSyncEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::CS_LABEL()).hint(copy::CS_HINT()).on(copy::CS_ON()).off(copy::CS_OFF()).checked(props.checked).variant(SwitchVariant::Fill)
                        .on_change(move |v: &bool| cx.emit(ContactSyncEvent::Change(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().text(copy::CS_LAST()).variant(CaptionVariant::Note)
                        )
                        .child(
                            relative_time().time(props.last).label(copy::CS_LAST()).units(split(copy::CS_UNITS())).variant(RelativeTimeVariant::Inline)
                        )
                )
                .child(
                    kpi_strip().label(copy::CS_FIGURES()).items(split(copy::CS_ITEMS())).values(props.figures)
                        .variant(Prop::bind(move || match props.variant.get() { ContactSyncVariant::Strip => KpiStripVariant::Strip, ContactSyncVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CS_SYNC()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ContactSyncEvent::Sync))
                        )
                        .child(
                            inline_confirm().action(copy::CS_REMOVE()).prompt(copy::CS_ASK()).confirm(copy::CS_YES()).cancel(copy::CS_CANCEL()).done(copy::CS_DONE()).variant(InlineConfirmVariant::Danger)
                                .on_confirm(move || cx.emit(ContactSyncEvent::Remove))
                        )
                )
        })
    })
}
