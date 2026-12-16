//! 1014 TranscriptView: a student's academic record: the terms as tabs, the courses taken that term with credits and grades, the term and overall grade point average with credits earned, and a key to download it. (compose 06b0671c)

use ely_nsh_base::{DataTableVariant, IconButtonVariant, IconGlyph, KpiStripVariant, SegmentedNavVariant, Size, StackVariant, data_table, icon_button, kpi_strip, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TranscriptView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TranscriptViewProps {
    /// The terms.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each term's courses: code, title, credits, grade.
    #[prop(default)]
    pub courses: Prop<Vec<Vec<Vec<SharedString>>>>,
    /// Each term's figures: term average, overall average, credits.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// Plain or striped rows.
    #[prop(default)]
    pub variant: Prop<TranscriptViewVariant>,
}

/// The looks of [`TranscriptView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TranscriptViewVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
}

/// What a [`TranscriptView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TranscriptViewEvent {
    /// Another term was shown.
    #[args(term)]
    Term(u32),
    /// Downloading was asked for.
    Download,
}

/// a student's academic record: the terms as tabs, the courses taken that term with credits and grades, the term and overall grade point average with credits earned, and a key to download it.
#[component]
pub fn TranscriptView(props: TranscriptViewProps, cx: Scope<TranscriptViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let term = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_nav().label(copy::TV_TERMS()).items(props.terms).current(Prop::bind(move || term.get())).variant(SegmentedNavVariant::Strip).size(Size::Small).on_change(move |i: &u32| { term.set(*i); cx.emit(TranscriptViewEvent::Term(*i)) })
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Download).label(copy::TV_DOWNLOAD()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(TranscriptViewEvent::Download))
                        )
                )
                .child(
                    data_table().label(copy::TV_LABEL()).columns(split(copy::TV_COLUMNS())).rows(Prop::bind(move || props.courses.with(|c| c.get(term.get() as usize).cloned().unwrap_or_default()))).empty(copy::TV_EMPTY()).sort(copy::TV_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { TranscriptViewVariant::Outline => DataTableVariant::Outline, TranscriptViewVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    kpi_strip().label(copy::TV_FIGURES()).items(split(copy::TV_ITEMS())).values(Prop::bind(move || props.values.with(|v| v.get(term.get() as usize).cloned().unwrap_or_default()))).variant(KpiStripVariant::Strip)
                )
        })
    })
}
