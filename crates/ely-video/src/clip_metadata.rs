//! 1427 ClipMetadata: a clip's metadata to edit, in groups: shot, camera and rights fields with a filter. (compose dd463052)

use ely_nsh_base::{PropertyGridVariant, property_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClipMetadata`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClipMetadataProps {
    /// The field names.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// Each field's group: 0 shot, 1 camera, 2 rights.
    #[prop(default)]
    pub groups: Prop<Vec<u32>>,
    /// Each field's value.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Panel or bare grid.
    #[prop(default)]
    pub variant: Prop<ClipMetadataVariant>,
}

/// The looks of [`ClipMetadata`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClipMetadataVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`ClipMetadata`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipMetadataEvent {
    /// A value changed: every value now.
    #[args(values)]
    Change(Vec<String>),
}

/// a clip's metadata to edit, in groups: shot, camera and rights fields with a filter.
#[component]
pub fn ClipMetadata(props: ClipMetadataProps, cx: Scope<ClipMetadataEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            property_grid().title(copy::CM_TITLE()).groups(split(copy::CM_GROUPS())).members(props.groups).properties(props.fields).values(props.values).placeholder(copy::CM_FILTER()).reset(copy::CM_RESET())
                .variant(Prop::bind(move || match props.variant.get() { ClipMetadataVariant::Panel => PropertyGridVariant::Panel, ClipMetadataVariant::Bare => PropertyGridVariant::Bare }))
                .on_change(move |v: &Vec<String>| cx.emit(ClipMetadataEvent::Change(v.clone())))
        })
    })
}
