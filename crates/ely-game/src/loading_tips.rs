//! 2095 LoadingTips: tips shown while loading: the tip, its place in the run, dots to pick one, and a key for the next, a spinner turning beside them. (compose d6285785)

use ely_nsh_base::{ButtonVariant, PageDotsVariant, PanelVariant, Size, SpinnerVariant, StackVariant, TextVariant, button, page_dots, panel, spinner, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadingTips`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadingTipsProps {
    /// The tips.
    #[prop(default)]
    pub tips: Prop<Vec<SharedString>>,
    /// The tip shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Dots or bars.
    #[prop(default)]
    pub variant: Prop<LoadingTipsVariant>,
}

/// The looks of [`LoadingTips`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadingTipsVariant {
    /// Dots.
    #[default]
    Dots,
    /// Bars.
    Bars,
}

/// What a [`LoadingTips`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadingTipsEvent {
    /// Another tip was shown.
    #[args(tip)]
    Change(u32),
}

/// tips shown while loading: the tip, its place in the run, dots to pick one, and a key for the next, a spinner turning beside them.
#[component]
pub fn LoadingTips(props: LoadingTipsProps, cx: Scope<LoadingTipsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            let total = move || props.tips.with(|t| t.len() as u32).max(1);
            let go = move |i: u32| { at.set(i % total()); cx.emit(LoadingTipsEvent::Change(at.get_untracked())) };
            panel().title(copy::LT_TITLE()).variant(PanelVariant::Inset)
                .meta(Prop::bind(move || SharedString::from(copy::LT_PLACE().replace("{n}", &(at.get() + 1).to_string()).replace("{total}", &total().to_string()))))
                .child(
                    text().text(Prop::bind(move || props.tips.with(|t| t.get(at.get() as usize).cloned().unwrap_or_default()))).variant(TextVariant::Body)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            spinner().label(copy::LT_LOADING()).variant(SpinnerVariant::Blocks).size(Size::Small)
                        )
                        .child(
                            page_dots().label(copy::LT_TITLE()).item_label(copy::LT_DOT()).total(Prop::bind(total)).value(Prop::bind(move || at.get())).on_change(move |i: &u32| go(*i))
                                .variant(Prop::bind(move || match props.variant.get() { LoadingTipsVariant::Dots => PageDotsVariant::Dots, LoadingTipsVariant::Bars => PageDotsVariant::Bars }))
                        )
                        .child(
                            button().label(copy::LT_NEXT()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || go(at.get_untracked() + 1))
                        )
                )
        })
    })
}
