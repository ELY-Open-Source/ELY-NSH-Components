//! 1718 RecallNotice: a safety recall on the car: what is wrong, the campaign, remedy and date, a key to book the repair and one to close the notice. (compose eaaaed5c)

use ely_nsh_base::{AlertVariant, DescriptionListVariant, StackVariant, alert, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecallNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecallNoticeProps {
    /// The recall.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What is wrong.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The campaign, remedy and date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A warning or danger banner.
    #[prop(default)]
    pub variant: Prop<RecallNoticeVariant>,
}

/// The looks of [`RecallNotice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecallNoticeVariant {
    /// Warning.
    #[default]
    Warning,
    /// Danger.
    Danger,
}

/// What a [`RecallNotice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecallNoticeEvent {
    /// Book repair was pressed.
    Book,
    /// The notice was closed.
    Dismiss,
}

/// a safety recall on the car: what is wrong, the campaign, remedy and date, a key to book the repair and one to close the notice.
#[component]
pub fn RecallNotice(props: RecallNoticeProps, cx: Scope<RecallNoticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(props.title).body(props.body).action(copy::RN_BOOK()).dismiss(copy::RN_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { RecallNoticeVariant::Warning => AlertVariant::Warning, RecallNoticeVariant::Danger => AlertVariant::Danger }))
                        .on_action(move || cx.emit(RecallNoticeEvent::Book)).on_dismiss(move || cx.emit(RecallNoticeEvent::Dismiss))
                )
                .child(
                    description_list().title(copy::RN_DETAILS()).terms(split(copy::RN_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
