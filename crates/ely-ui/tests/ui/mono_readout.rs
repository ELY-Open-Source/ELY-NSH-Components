//! 0072 MonoReadout: the reading shows over its ghost segments; screen readers hear only the reading.

use ely_base::mono_readout;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(mono_readout().label("carrier").value("440.00").unit("hz").places(7))
}

#[test]
fn reading_over_ghost() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("440.00") && app.shows("88888.88"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:carrier 440.00 hz").unwrap());
}
