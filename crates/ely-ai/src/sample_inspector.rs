//! 2592 SampleInspector: one eval sample: keys to page through the samples, a pass or fail tag, the input, the expected answer and the model's answer, and a key to flag it. (compose 20975926)

use ely_nsh_base::{BadgeVariant, ButtonVariant, DescriptionListVariant, PaginationVariant, Size, StackVariant, badge, button, description_list, pagination, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SampleInspector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SampleInspectorProps {
    /// Each sample's input.
    #[prop(default)]
    pub inputs: Prop<Vec<SharedString>>,
    /// Each expected answer.
    #[prop(default)]
    pub expected: Prop<Vec<SharedString>>,
    /// Each model answer.
    #[prop(default)]
    pub outputs: Prop<Vec<SharedString>>,
    /// The samples that passed.
    #[prop(default)]
    pub passed: Prop<Vec<u32>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<SampleInspectorVariant>,
}

/// The looks of [`SampleInspector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SampleInspectorVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`SampleInspector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SampleInspectorEvent {
    /// A sample was flagged.
    #[args(sample)]
    Flag(u32),
}

/// one eval sample: keys to page through the samples, a pass or fail tag, the input, the expected answer and the model's answer, and a key to flag it.
#[component]
pub fn SampleInspector(props: SampleInspectorProps, cx: Scope<SampleInspectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let page = signal(1u32);
            let at = move |v: Prop<Vec<SharedString>>| v.with(|l| l.get(page.get().saturating_sub(1) as usize).cloned().unwrap_or_default());
            let ok = move || props.passed.with(|p| p.contains(&page.get().saturating_sub(1)));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            pagination().page(Prop::bind(move || page.get())).total(Prop::bind(move || props.inputs.with(|i| i.len()) as u32)).label(copy::SI_PAGES()).previous(copy::SI_PREVIOUS()).next(copy::SI_NEXT()).page_label(copy::SI_PAGE()).ellipsis(copy::SI_ELLIPSIS())
                                .variant(PaginationVariant::Compact).on_change(move |p: &u32| page.set(*p))
                        )
                        .child(
                            badge().size(Size::Small).label(Prop::bind(move || SharedString::from(if ok() { copy::SI_PASS() } else { copy::SI_FAIL() }))).variant(Prop::bind(move || if ok() { BadgeVariant::Ink } else { BadgeVariant::Accent }))
                        )
                )
                .child(
                    description_list().title(copy::SI_TITLE()).terms(split(copy::SI_TERMS())).details(Prop::bind(move || vec![at(props.inputs), at(props.expected), at(props.outputs)]))
                        .variant(Prop::bind(move || match props.variant.get() { SampleInspectorVariant::Rows => DescriptionListVariant::Rows, SampleInspectorVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button().label(copy::SI_FLAG()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(SampleInspectorEvent::Flag(page.get_untracked().saturating_sub(1))))
                )
        })
    })
}
