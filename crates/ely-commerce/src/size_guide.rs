//! 0594 SizeGuide: a size chart behind a key: a sheet with each size's measurements in a table, switched between centimetres and inches in place. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, DataTableVariant, Size, StackVariant, TextVariant, button, data_table, dialog, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SizeGuide`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SizeGuideProps {
    /// The size names, one per row.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// What is measured, one per column.
    #[prop(default)]
    pub measures: Prop<Vec<SharedString>>,
    /// Each size's measurements in centimetres.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<SizeGuideVariant>,
}

/// The looks of [`SizeGuide`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SizeGuideVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// a size chart behind a key: a sheet with each size's measurements in a table, switched between centimetres and inches in place.
#[component]
pub fn SizeGuide(props: SizeGuideProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let unit = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let columns = move || std::iter::once(SharedString::from(copy::SG_SIZE())).chain(props.measures.get()).collect::<Vec<_>>();
            let rows = move || props.sizes.get().into_iter().enumerate().map(|(i, size)| std::iter::once(size).chain(props.values.with(|v| v.get(i).cloned().unwrap_or_default()).into_iter()
                .map(|cm| SharedString::from(if unit.get() == 0 { format!("{cm:.0}") } else { format!("{:.1}", cm / 2.54) })))
                .collect::<Vec<_>>()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    button().label(copy::SG_OPEN()).variant(ButtonVariant::Link).on_press(move || open.set(true))
                )
                .child(
                    dialog().open(Prop::bind(move || open.get())).title(copy::SG_TITLE()).on_close(move || open.set(false))
                        .child(
                            segmented_control().label(copy::SG_UNIT()).items(split(copy::SG_UNITS())).value(Prop::bind(move || unit.get())).on_change(move |i: &u32| unit.set(*i))
                        )
                        .child(
                            data_table().label(copy::SG_TITLE()).columns(Prop::bind(columns)).rows(Prop::bind(rows)).empty(copy::SG_EMPTY()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { SizeGuideVariant::Outline => DataTableVariant::Outline, SizeGuideVariant::Striped => DataTableVariant::Striped }))
                        )
                        .child(
                            text().text(copy::SG_NOTE()).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
