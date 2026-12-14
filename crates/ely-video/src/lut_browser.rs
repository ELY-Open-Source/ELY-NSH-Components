//! 1409 LutBrowser: the looks to load: a search, the LUTs with their source, the picture before and after, and the strength. (compose dd463052)

use ely_nsh_base::{ImageCompareVariant, NumberRange, Size, SliderVariant, StackVariant, image_compare, list, search_field, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LutBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LutBrowserProps {
    /// The LUT names.
    #[prop(default)]
    pub luts: Prop<Vec<SharedString>>,
    /// A line under each, where it comes from.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The picture before.
    #[prop(default)]
    pub before: Prop<SharedString>,
    /// The picture with the LUT.
    #[prop(default)]
    pub after: Prop<SharedString>,
    /// A wipe or fade compare.
    #[prop(default)]
    pub variant: Prop<LutBrowserVariant>,
}

/// The looks of [`LutBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LutBrowserVariant {
    /// A wipe compare.
    #[default]
    Wipe,
    /// A fade compare.
    Fade,
}

/// What a [`LutBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LutBrowserEvent {
    /// The search changed.
    #[args(query)]
    Search(String),
    /// A LUT was chosen.
    #[args(lut)]
    Apply(u32),
    /// The strength moved, 0 to 1.
    #[args(share)]
    Strength(f64),
}

/// the looks to load: a search, the LUTs with their source, the picture before and after, and the strength.
#[component]
pub fn LutBrowser(props: LutBrowserProps, cx: Scope<LutBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(SharedString::default());
            let shown = move || { let q = query.get().to_lowercase(); props.luts.with(|l| l.iter().filter(|n| n.to_lowercase().contains(&q)).cloned().collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::LB_SEARCH()).placeholder(copy::LB_PLACEHOLDER()).clear(copy::LB_CLEAR()).size(Size::Small).on_change(move |q: &String| { query.set(q.clone().into()); cx.emit(LutBrowserEvent::Search(q.clone())) })
                )
                .child(
                    list().label(copy::LB_LIST()).items(Prop::bind(shown)).descriptions(props.sources).empty(copy::LB_EMPTY()).size(Size::Small).on_select(move |i: &u32| cx.emit(LutBrowserEvent::Apply(*i)))
                )
                .child(
                    image_compare().before(props.before).after(props.after).labels(split(copy::LB_SIDES())).value(0.5).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { LutBrowserVariant::Wipe => ImageCompareVariant::Wipe, LutBrowserVariant::Fade => ImageCompareVariant::Fade }))
                )
                .child(
                    slider().label(copy::LB_STRENGTH()).format(copy::LB_PERCENT()).value(vec![100.0]).range(NumberRange::new(0.0, 100.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(LutBrowserEvent::Strength(v.first().copied().unwrap_or(100.0) / 100.0)))
                )
        })
    })
}
