//! Skeleton: grey bars where content will land, lit in turn while it loads.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::{LINE, RADIUS};
use crate::{
    copy,
    headless::press::{cycle, cycle_cell},
};

/// The look of a [`Skeleton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkeletonVariant {
    /// Text lines, the last one short.
    #[default]
    Lines,
    /// One block, for an image or a chart.
    Block,
}

/// The props of [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    /// What is loading, for screen readers; empty says loading.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Lines, 1 to 8.
    #[prop(default = 3)]
    pub lines: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SkeletonVariant>,
}

/// One sweep over the bars.
const SWEEP_MS: f32 = 960.0;
const LINE_HEIGHT: f32 = 12.0;
const BLOCK_HEIGHT: f32 = 96.0;

/// The bars drawn, with the width share of each.
fn bars(variant: SkeletonVariant, lines: u32) -> Vec<f32> {
    match variant {
        SkeletonVariant::Block => vec![1.0],
        SkeletonVariant::Lines => {
            let n = lines.clamp(1, 8) as usize;
            (0..n)
                .map(|i| if i + 1 == n && n > 1 { 0.6 } else { 1.0 })
                .collect()
        }
    }
}

/// Bars light in turn on a stepped loop (resting under reduced motion); screen readers hear one busy progress.
#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let shares = bars(variant, props.lines.get_untracked());
    let n = shares.len();
    let phase = cycle(n.max(2), SWEEP_MS);
    let height = if variant == SkeletonVariant::Block {
        BLOCK_HEIGHT
    } else {
        LINE_HEIGHT
    };
    let spoken = move || {
        let label = props.label.get();
        if label.is_empty() {
            SharedString::from(copy::LOADING)
        } else {
            label
        }
    };
    view()
        .flex_col()
        .w_full()
        .gap(px(8.0))
        .role(AccessibilityRole::Progressbar)
        .label(spoken)
        .accessibility_state(AccessibilityState {
            busy: true,
            ..Default::default()
        })
        .children(shares.into_iter().enumerate().map(move |(i, share)| {
            view()
                .w(relative(share))
                .h(px(height))
                .relative()
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .bg(move || theme().background)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || theme().border)
                        .bind_opacity(&cycle_cell(&phase, i, n.max(2), 0.0)),
                )
                .into_element()
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_line_is_short_and_a_block_is_one_bar() {
        assert_eq!(bars(SkeletonVariant::Lines, 3), vec![1.0, 1.0, 0.6]);
        assert_eq!(bars(SkeletonVariant::Lines, 1), vec![1.0]);
        assert_eq!(bars(SkeletonVariant::Lines, 20).len(), 8);
        assert_eq!(bars(SkeletonVariant::Block, 3), vec![1.0]);
    }
}
