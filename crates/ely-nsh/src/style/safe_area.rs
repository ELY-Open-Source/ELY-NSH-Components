//! SafeArea: its content kept clear of notches, rounded corners, the home indicator and system bars.

use nsh_core::{element::safe_area as insets, prelude::*};

/// The props of [`SafeArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SafeAreaProps {
    /// What it keeps clear.
    pub children: Prop<Children>,
}

/// Padding that follows the platform's safe-area insets as they change (rotation, window); the on-screen keyboard is not one of them.
#[component]
pub fn SafeArea(props: SafeAreaProps) -> impl IntoElement {
    view()
        .flex_col()
        .flex_1()
        .pt(move || insets().top)
        .pr(move || insets().right)
        .pb(move || insets().bottom)
        .pl(move || insets().left)
        .child(props.children)
}
