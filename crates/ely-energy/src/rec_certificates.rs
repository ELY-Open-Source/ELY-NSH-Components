//! 2364 RecCertificates: renewable energy certificates: the certificates held, each batch to pick with its source and vintage, and a key to retire those picked. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, NumberDisplayVariant, StackVariant, button, checkbox_group, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecCertificates`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecCertificatesProps {
    /// Certificates held.
    #[prop(default)]
    pub held: Prop<f64>,
    /// Each batch.
    #[prop(default)]
    pub batches: Prop<Vec<SharedString>>,
    /// Each batch's source and vintage.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<RecCertificatesVariant>,
}

/// The looks of [`RecCertificates`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecCertificatesVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`RecCertificates`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecCertificatesEvent {
    /// The picked batches were retired.
    #[args(batches)]
    Retire(Vec<String>),
}

/// renewable energy certificates: the certificates held, each batch to pick with its source and vintage, and a key to retire those picked.
#[component]
pub fn RecCertificates(props: RecCertificatesProps, cx: Scope<RecCertificatesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<SharedString>::new());
            stack().variant(StackVariant::Column)
                .child(
                    number_display().value(props.held).decimals(0).label(copy::RC_HELD()).unit(copy::RC_UNIT()).variant(NumberDisplayVariant::Plain)
                )
                .child(
                    checkbox_group().label(copy::RC_BATCHES()).items(props.batches).hints(props.sources).value(Prop::bind(move || picked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RecCertificatesVariant::Card => CheckboxGroupVariant::Card, RecCertificatesVariant::List => CheckboxGroupVariant::List }))
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    button().label(copy::RC_RETIRE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RecCertificatesEvent::Retire(picked.get_untracked().iter().map(|s| s.to_string()).collect())))
                )
        })
    })
}
