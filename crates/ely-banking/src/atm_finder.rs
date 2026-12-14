//! 0586 AtmFinder: cash machines around you plotted by bearing and distance, narrowed to fee-free or deposit-taking, the nearest listed. (compose 4b766c6f)

use ely_nsh_base::{ListVariant, ScatterChartVariant, Size, StackVariant, ToggleChipVariant, list, scatter_chart, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AtmFinder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AtmFinderProps {
    /// Each machine's place.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each machine's east and north offset from you, in kilometres.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each machine's features: 1 fee-free, 2 takes deposits, 3 both.
    #[prop(default)]
    pub flags: Prop<Vec<u32>>,
    /// Dots or sized bubbles.
    #[prop(default)]
    pub variant: Prop<AtmFinderVariant>,
}

/// The looks of [`AtmFinder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AtmFinderVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles sized by nearness.
    Bubble,
}

/// What a [`AtmFinder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AtmFinderEvent {
    /// A machine was opened, by its index among all machines.
    #[args(index)]
    Select(u32),
}

/// cash machines around you plotted by bearing and distance, narrowed to fee-free or deposit-taking, the nearest listed.
#[component]
pub fn AtmFinder(props: AtmFinderProps, cx: Scope<AtmFinderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let free = signal(false);
            let deposit = signal(false);
            let kept = move || props.flags.with(|f| (0..props.names.with(Vec::len)).filter(|i| { let v = f.get(*i).copied().unwrap_or_default(); (!free.get() || v & 1 == 1) && (!deposit.get() || v & 2 == 2) }).collect::<Vec<_>>());
            let far = move |i: usize| props.points.with(|p| p.get(i).map_or(0.0, |xy| (xy.first().copied().unwrap_or_default().powi(2) + xy.get(1).copied().unwrap_or_default().powi(2)).sqrt()));
            let nearest = move || { let mut k = kept(); k.sort_by(|a, b| far(*a).total_cmp(&far(*b))); k };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_chip().label(copy::AF_FREE()).pressed(Prop::bind(move || free.get())).variant(ToggleChipVariant::Accent).on_change(move |v: &bool| free.set(*v))
                        )
                        .child(
                            toggle_chip().label(copy::AF_DEPOSIT()).pressed(Prop::bind(move || deposit.get())).variant(ToggleChipVariant::Accent).on_change(move |v: &bool| deposit.set(*v))
                        )
                )
                .child(
                    scatter_chart().label(copy::AF_MAP()).series(vec![SharedString::from(copy::AF_SERIES())]).units(vec![SharedString::from(copy::AF_UNIT()), SharedString::from(copy::AF_UNIT())])
                        .points(Prop::bind(move || props.points.with(|p| kept().into_iter().map(|i| { let xy = p.get(i).cloned().unwrap_or_default(); vec![0.0, xy.first().copied().unwrap_or_default(), xy.get(1).copied().unwrap_or_default(), (3.0 - far(i)).max(0.5)] }).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { AtmFinderVariant::Scatter => ScatterChartVariant::Scatter, AtmFinderVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::AF_NEAREST()).empty(copy::AF_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                        .items(Prop::bind(move || props.names.with(|n| nearest().into_iter().map(|i| n[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || nearest().into_iter().map(|i| SharedString::from(copy::AF_AWAY().replace("{km}", &format!("{:.1}", far(i))))).collect::<Vec<_>>()))
                        .on_select(move |i: &u32| cx.emit(AtmFinderEvent::Select(nearest().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
        })
    })
}
