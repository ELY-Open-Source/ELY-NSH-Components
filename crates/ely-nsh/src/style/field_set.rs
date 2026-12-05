//! FieldSet: related fields under an uppercase legend; FormSection sets them under a bold title, spaced further from what comes before.

use nsh_core::prelude::*;

use super::{
    stack::space,
    tokens::Size,
    typography::{label, title},
};
use crate::alias;

/// The look of a [`FieldSet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FieldSetVariant {
    /// The legend as an uppercase label.
    #[default]
    Default,
    /// The legend as a bold heading, with more space above (FormSection).
    Section,
}

/// The props of [`FieldSet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSetProps {
    /// The name of the group.
    #[prop(default)]
    pub legend: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FieldSetVariant>,
    /// The gap between the fields: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The fields.
    pub children: Prop<Children>,
}

/// A group named by its legend; a section's legend is a heading screen readers jump between.
#[component]
pub fn FieldSet(props: FieldSetProps) -> impl IntoElement {
    let section = props.variant.get_untracked() == FieldSetVariant::Section;
    let gap = move || space(props.size.get());
    let legend = if section {
        title(props.legend)
            .role(AccessibilityRole::Header)
            .into_element()
    } else {
        label(props.legend).into_element()
    };
    view()
        .flex_col()
        .gap(gap)
        .pt(move || if section { gap() } else { px(0.0) })
        .role(AccessibilityRole::Group)
        .label(props.legend)
        .child(legend)
        .child(props.children)
}

alias!(
    FieldSet,
    FieldSetVariant::Section,
    #[doc = "Fields under a bold heading, spaced from what comes before."]
    FormSection
);
