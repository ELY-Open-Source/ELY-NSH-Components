//! AspectRatio: holds what it frames at a width-over-height ratio, as wide as its place.

use nsh_core::prelude::*;

use super::image::held;

/// The props of [`AspectRatio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AspectRatioProps {
    /// Width over height.
    #[prop(default = 1.0)]
    pub ratio: Prop<f32>,
    /// What it frames, stretched to fill it.
    pub children: Prop<Children>,
}

/// Its children fill a box whose height follows its width.
#[component]
pub fn AspectRatio(props: AspectRatioProps) -> impl IntoElement {
    view()
        .relative()
        .w_full()
        .overflow_hidden()
        .aspect_ratio(move || held(props.ratio.get()))
        .child(view().absolute().inset_0().child(props.children))
}
