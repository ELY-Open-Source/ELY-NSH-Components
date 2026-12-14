//! 1361 ParametricEq: a parametric equalizer worked one band at a time: the curve, the band picked, its width on a knob, and its frequency, gain and width as a list. (compose 39f40aa2)

use ely_nsh_base::{DescriptionListVariant, EqCurveEvent, EqCurveVariant, Size, StackVariant, description_list, eq_curve, knob, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParametricEq`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParametricEqProps {
    /// The four band names, low shelf to high shelf.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Per band, its frequency as a share of the log axis and its gain from -1 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each band's Q, 0.1 to 10.
    #[prop(default)]
    pub widths: Prop<Vec<f32>>,
    /// Rows or cells list.
    #[prop(default)]
    pub variant: Prop<ParametricEqVariant>,
}

/// The looks of [`ParametricEq`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParametricEqVariant {
    /// A row list.
    #[default]
    Rows,
    /// A cell list.
    Cells,
}

/// What a [`ParametricEq`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParametricEqEvent {
    /// A band moved.
    #[args(band, hz, db)]
    Change(u32, f32, f32),
    /// A band's Q moved.
    #[args(band, q)]
    Width(u32, f32),
}

/// a parametric equalizer worked one band at a time: the curve, the band picked, its width on a knob, and its frequency, gain and width as a list.
#[component]
pub fn ParametricEq(props: ParametricEqProps, cx: Scope<ParametricEqEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let band = signal(0u32);
            let last = signal((0u32, 1000.0f32, 0.0f32));
            let q = move || props.widths.with(|w| w.get(band.get() as usize).copied().unwrap_or(1.0));
            let facts = move || { let (b, f, g) = last.get(); let shown = b == band.get(); vec![SharedString::from(if shown { format!("{f:.0}") } else { "—".into() }), SharedString::from(if shown { format!("{g:+.1}") } else { "—".into() }), SharedString::from(format!("{:.2}", q()))] };
            stack().variant(StackVariant::Column)
                .child(
                    eq_curve().label(copy::PE_CURVE()).bands(props.bands).values(props.values).labels(split(copy::PE_WORDS())).variant(EqCurveVariant::Outline).size(Size::Small)
                        .on_change(move |e: &EqCurveEvent| if let EqCurveEvent::Change(b, f, g) = e { band.set(*b); last.set((*b, *f, *g)); cx.emit(ParametricEqEvent::Change(*b, *f, *g)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::PE_BAND()).items(props.bands).value(Prop::bind(move || band.get())).size(Size::Small).on_change(move |i: &u32| band.set(*i))
                        )
                        .child(
                            knob().label(copy::PE_Q()).value(Prop::bind(q)).min(0.1).max(10.0).step(0.05).size(Size::Small).on_change(move |v: &f32| cx.emit(ParametricEqEvent::Width(band.get(), *v)))
                        )
                )
                .child(
                    description_list().title(copy::PE_FACTS()).terms(split(copy::PE_TERMS())).details(Prop::bind(facts))
                        .variant(Prop::bind(move || match props.variant.get() { ParametricEqVariant::Rows => DescriptionListVariant::Rows, ParametricEqVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
