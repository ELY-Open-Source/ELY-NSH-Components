//! 2272 NearMissReport: reporting a near miss fast: what kind, what happened, where, whether to stay anonymous, and a key to send it. (compose 0b56c0d9)

use ely_nsh_base::{FormVariant, SwitchVariant, form, segmented_control, switch, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NearMissReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NearMissReportProps {
    /// The site.
    #[prop(default)]
    pub site: Prop<SharedString>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<NearMissReportVariant>,
}

/// The looks of [`NearMissReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NearMissReportVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`NearMissReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NearMissReportEvent {
    /// The report was sent.
    #[args(kind, text, place)]
    Send(u32, String, String),
}

/// reporting a near miss fast: what kind, what happened, where, whether to stay anonymous, and a key to send it.
#[component]
pub fn NearMissReport(props: NearMissReportProps, cx: Scope<NearMissReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kind = signal(0u32);
            let text = signal(String::new());
            let place = signal(String::new());
            form().title(Prop::bind(move || SharedString::from(copy::NM_TITLE().replace("{site}", &props.site.get())))).submit(copy::NM_SEND()).reset(copy::NM_CLEAR())
                .variant(Prop::bind(move || match props.variant.get() { NearMissReportVariant::Sheet => FormVariant::Sheet, NearMissReportVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(NearMissReportEvent::Send(kind.get_untracked(), text.get_untracked(), place.get_untracked())))
                .on_reset(move || { kind.set(0); text.set(String::new()); place.set(String::new()) })
                .child(
                    segmented_control().label(copy::NM_KIND()).items(split(copy::NM_KINDS())).value(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    text_area().label(copy::NM_WHAT()).placeholder(copy::NM_WHAT_HINT()).value(Prop::bind(move || SharedString::from(text.get()))).on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    text_field().label(copy::NM_WHERE()).placeholder(copy::NM_WHERE_HINT()).value(Prop::bind(move || SharedString::from(place.get()))).on_change(move |v: &String| place.set(v.clone()))
                )
                .child(
                    switch().label(copy::NM_ANON()).hint(copy::NM_ANON_HINT()).on(copy::NM_YES()).off(copy::NM_NO()).variant(SwitchVariant::Dot)
                )
        })
    })
}
