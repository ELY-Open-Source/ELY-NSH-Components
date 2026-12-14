//! 0999 AnnouncementComposer: a notice to classes: the headline, the text in a rich editor, which classes see it, when it goes out, whether it stays pinned, and keys to post now or schedule. (compose 0ca0a536)

use ely_nsh_base::{ChipSelectVariant, DatePickerVariant, RichTextEditorVariant, Size, SplitButtonVariant, StackVariant, chip_select, date_picker, rich_text_editor, split_button, stack, switch, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AnnouncementComposer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AnnouncementComposerProps {
    /// The classes it can go to.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// Docked or floating editor toolbar.
    #[prop(default)]
    pub variant: Prop<AnnouncementComposerVariant>,
}

/// The looks of [`AnnouncementComposer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AnnouncementComposerVariant {
    /// A docked toolbar.
    #[default]
    Docked,
    /// A floating toolbar.
    Floating,
}

/// What a [`AnnouncementComposer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnnouncementComposerEvent {
    /// It was posted.
    #[args(headline, text, classes)]
    Post(String, String, Vec<String>),
    /// It was scheduled.
    #[args(when)]
    Schedule(String),
}

/// a notice to classes: the headline, the text in a rich editor, which classes see it, when it goes out, whether it stays pinned, and keys to post now or schedule.
#[component]
pub fn AnnouncementComposer(props: AnnouncementComposerProps, cx: Scope<AnnouncementComposerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let headline = signal(String::new());
            let body = signal(String::new());
            let to = signal(Vec::<String>::new());
            let when = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::AM_HEADLINE()).placeholder(copy::AM_HEADLINE_HINT()).on_change(move |v: &String| headline.set(v.clone()))
                )
                .child(
                    rich_text_editor().label(copy::AM_TEXT()).placeholder(copy::AM_TEXT_HINT()).tools(split(copy::AM_TOOLS())).names(split(copy::AM_TOOL_NAMES())).count(copy::AM_COUNT())
                        .variant(Prop::bind(move || match props.variant.get() { AnnouncementComposerVariant::Docked => RichTextEditorVariant::Docked, AnnouncementComposerVariant::Floating => RichTextEditorVariant::Floating }))
                        .on_change(move |v: &String| body.set(v.clone()))
                )
                .child(
                    chip_select().label(copy::AM_CLASSES()).items(props.classes).variant(ChipSelectVariant::Accent).size(Size::Small).on_change(move |v: &Vec<String>| to.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            date_picker().label(copy::AM_WHEN()).keys(split(copy::AM_DATE_KEYS())).weekdays(split(copy::AM_WEEKDAYS())).months(split(copy::AM_MONTHS())).variant(DatePickerVariant::Time).size(Size::Small).on_change(move |v: &String| when.set(v.clone()))
                        )
                        .child(
                            switch().label(copy::AM_PIN()).on(copy::AM_ON()).off(copy::AM_OFF()).size(Size::Small)
                        )
                )
                .child(
                    split_button().label(copy::AM_POST()).items(split(copy::AM_MORE_KEYS())).more(copy::AM_MORE()).variant(SplitButtonVariant::Primary).disabled(Prop::bind(move || headline.with(|h| h.trim().is_empty()) || to.with(|t| t.is_empty())))
                        .on_press(move || cx.emit(AnnouncementComposerEvent::Post(headline.get(), body.get(), to.get())))
                        .on_select(move |_: &u32| cx.emit(AnnouncementComposerEvent::Schedule(when.get())))
                )
        })
    })
}
