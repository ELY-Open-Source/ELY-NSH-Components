//! 2620 OutputSchemaView: what a workflow returns: a switch between the schema and an example, the JSON as a tree, and whether the last output matched. (compose 20975926)

use ely_nsh_base::{JsonViewerVariant, LedIndicatorVariant, Size, StackVariant, json_viewer, led_indicator, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutputSchemaView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutputSchemaViewProps {
    /// The output schema as JSON.
    #[prop(default)]
    pub schema: Prop<SharedString>,
    /// An example output as JSON.
    #[prop(default)]
    pub example: Prop<SharedString>,
    /// The last output did not match.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// A tree or text.
    #[prop(default)]
    pub variant: Prop<OutputSchemaViewVariant>,
}

/// The looks of [`OutputSchemaView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutputSchemaViewVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// what a workflow returns: a switch between the schema and an example, the JSON as a tree, and whether the last output matched.
#[component]
pub fn OutputSchemaView(props: OutputSchemaViewProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::OS_VIEW()).items(split(copy::OS_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small).on_change(move |i: &u32| view.set(*i))
                )
                .child(
                    json_viewer().label(copy::OS_TITLE()).expand(copy::OS_EXPAND()).collapse(copy::OS_COLLAPSE()).copy(copy::OS_COPY()).copied(copy::OS_COPIED())
                        .source(Prop::bind(move || if view.get() == 0 { props.schema.get() } else { props.example.get() }))
                        .variant(Prop::bind(move || match props.variant.get() { OutputSchemaViewVariant::Tree => JsonViewerVariant::Tree, OutputSchemaViewVariant::Text => JsonViewerVariant::Text }))
                )
                .child(
                    led_indicator().label(copy::OS_LAST()).lit(Prop::bind(move || !props.invalid.get())).on(copy::OS_MATCH()).off(copy::OS_MISMATCH()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                )
        })
    })
}
