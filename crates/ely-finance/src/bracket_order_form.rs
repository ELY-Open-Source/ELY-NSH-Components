//! 0383 BracketOrderForm: an entry with its take-profit and stop-loss on one price slider, the risk to reward worked out below. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, FormVariant, NumberRange, Size, SliderVariant, description_list, form, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BracketOrderForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BracketOrderFormProps {
    /// The last price the bracket starts around.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The quantity.
    #[prop(default)]
    pub qty: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<BracketOrderFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`BracketOrderForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BracketOrderFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`BracketOrderForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BracketOrderFormEvent {
    /// The bracket was sent.
    #[args(stop, entry, target)]
    Submit(f64, f64, f64),
}

/// an entry with its take-profit and stop-loss on one price slider, the risk to reward worked out below.
#[component]
pub fn BracketOrderForm(props: BracketOrderFormProps, cx: Scope<BracketOrderFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let levels = signal(vec![0.0f64, 0.0, 0.0]);
            let seed = signal(vec![0.0f64, 0.0, 0.0]);
            effect(move || { let p = props.price.get(); let next = vec![p * 0.97, p, p * 1.06]; if levels.with_untracked(|l| seed.with_untracked(|s| l == s)) { levels.set(next.clone()) } seed.set(next); });
            let at = move |i: usize| levels.with(|l| l.get(i).copied().unwrap_or_default());
            let ratio = move || { let risk = at(1) - at(0); if risk > 0.0 { (at(2) - at(1)) / risk } else { 0.0 } };
            let thumbs = ely_nsh_base::copy::parts(copy::BO_THUMBS()).into_iter().map(SharedString::from).step_by(2).collect::<Vec<_>>();
            let terms = ely_nsh_base::copy::parts(copy::BO_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            form().title(copy::BO_TITLE()).submit(copy::BO_SUBMIT())
                .invalid(Prop::bind(move || !(at(0) < at(1) && at(1) < at(2)))).message(Prop::bind(move || SharedString::from(if at(0) < at(1) && at(1) < at(2) { SharedString::default() } else { copy::BO_ORDER() })))
                .variant(Prop::bind(move || match props.variant.get() { BracketOrderFormVariant::Sheet => FormVariant::Sheet, BracketOrderFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(BracketOrderFormEvent::Submit(at(0), at(1), at(2))))
                .child(
                    slider().label(copy::BO_LEVELS()).thumbs(thumbs).format(copy::BO_FORMAT()).variant(SliderVariant::Range).size(props.size)
                        .value(Prop::bind(move || vec![at(0), at(2)])).range(Prop::bind(move || NumberRange::new(props.price.get() * 0.8, props.price.get() * 1.2, 0.01)))
                        .on_change(move |v: &Vec<f64>| levels.update(|l| { l[0] = v[0]; l[2] = v[1]; }))
                )
                .child(
                    description_list().title(copy::BO_RISK()).terms(terms).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || vec![format!("{:.2}", (at(1) - at(0)) * props.qty.get()).into(), format!("{:.2}", (at(2) - at(1)) * props.qty.get()).into(), format!("{:.2}", ratio()).into()]))
                )
        })
    })
}
