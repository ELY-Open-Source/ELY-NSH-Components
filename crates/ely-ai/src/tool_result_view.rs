//! 2548 ToolResultView: what a tool returned: the tool and its status, the result as a tree or as text by a switch, and the facts on it: status, size and time. (compose 56501100)

use ely_nsh_base::{DescriptionListVariant, HeadingVariant, JsonViewerVariant, Size, StackVariant, description_list, heading, json_viewer, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ToolResultView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ToolResultViewProps {
    /// The tool.
    #[prop(default)]
    pub tool: Prop<SharedString>,
    /// Its status.
    #[prop(default)]
    pub status: Prop<SharedString>,
    /// The result as JSON.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// The status code, size and time.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ToolResultViewVariant>,
}

/// The looks of [`ToolResultView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolResultViewVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// what a tool returned: the tool and its status, the result as a tree or as text by a switch, and the facts on it: status, size and time.
#[component]
pub fn ToolResultView(props: ToolResultViewProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.tool).index(props.status).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_control().label(copy::RV_VIEW()).items(split(copy::RV_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small).on_change(move |i: &u32| view.set(*i))
                )
                .child(
                    json_viewer().label(copy::RV_RESULT()).source(props.source).expand(copy::RV_EXPAND()).collapse(copy::RV_COLLAPSE()).copy(copy::RV_COPY()).copied(copy::RV_COPIED())
                        .variant(Prop::bind(move || if view.get() == 0 { JsonViewerVariant::Tree } else { JsonViewerVariant::Text }))
                )
                .child(
                    description_list().title(copy::RV_FACTS()).terms(split(copy::RV_TERMS())).details(props.facts)
                        .variant(Prop::bind(move || match props.variant.get() { ToolResultViewVariant::Rows => DescriptionListVariant::Rows, ToolResultViewVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
