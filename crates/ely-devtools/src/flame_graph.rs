//! 1213 FlameGraph: where time goes in a profile: a trail of the frames zoomed into, the frames under the current one as tiles sized by time, and the same frames as a list to zoom further. (compose 849b3d11)

use ely_nsh_base::{BreadcrumbVariant, Size, StackVariant, TreemapVariant, breadcrumb, list, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlameGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlameGraphProps {
    /// The frames, parents before children.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// Each frame's depth, 0 for roots.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each frame's total time in milliseconds.
    #[prop(default)]
    pub millis: Prop<Vec<f64>>,
    /// Tiles or outlines.
    #[prop(default)]
    pub variant: Prop<FlameGraphVariant>,
}

/// The looks of [`FlameGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlameGraphVariant {
    /// Tiles.
    #[default]
    Tiles,
    /// Outlines.
    Outline,
}

/// What a [`FlameGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlameGraphEvent {
    /// The view zoomed into a frame.
    #[args(frame)]
    Zoom(u32),
}

/// where time goes in a profile: a trail of the frames zoomed into, the frames under the current one as tiles sized by time, and the same frames as a list to zoom further.
#[component]
pub fn FlameGraph(props: FlameGraphProps, cx: Scope<FlameGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let root = signal(None::<usize>);
            let kids = move || props.depths.with(|d| match root.get() { None => (0..d.len()).filter(|j| d[*j] == 0).collect::<Vec<_>>(), Some(p) => (p + 1..d.len()).take_while(|j| d[*j] > d[p]).filter(|j| d[*j] == d[p] + 1).collect() });
            let path = move || props.depths.with(|d| { let mut out = Vec::new(); let mut at = root.get(); while let Some(p) = at { out.push(p); at = (0..p).rev().find(|j| d[*j] < d[p]) } out.reverse(); out });
            let name = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    breadcrumb().label(copy::FG_PATH()).expand(copy::FG_EXPAND()).variant(BreadcrumbVariant::Slash)
                        .items(Prop::bind(move || props.frames.with(|f| std::iter::once(SharedString::from(copy::FG_ALL())).chain(path().into_iter().map(|i| name(f, i))).collect::<Vec<_>>())))
                        .on_navigate(move |i: &u32| root.set(if *i == 0 { None } else { path().get(*i as usize - 1).copied() }))
                )
                .child(
                    treemap().label(copy::FG_LABEL()).unit(copy::FG_UNIT())
                        .items(Prop::bind(move || props.frames.with(|f| kids().into_iter().map(|i| name(f, i)).collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.millis.with(|m| kids().into_iter().map(|i| m.get(i).copied().unwrap_or(0.0)).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { FlameGraphVariant::Tiles => TreemapVariant::Tiles, FlameGraphVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    list().label(copy::FG_FRAMES()).empty(copy::FG_LEAF()).size(Size::Small)
                        .items(Prop::bind(move || props.frames.with(|f| kids().into_iter().map(|i| name(f, i)).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.millis.with(|m| kids().into_iter().map(|i| SharedString::from(copy::FG_MS().replace("{n}", &format!("{:.1}", m.get(i).copied().unwrap_or(0.0))))).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| { if let Some(x) = kids().get(*i as usize).copied() { root.set(Some(x)); cx.emit(FlameGraphEvent::Zoom(x as u32)) } })
                )
        })
    })
}
