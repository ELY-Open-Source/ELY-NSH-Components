//! 2249 GaugeRnR: generated from compose; renders and answers its checks.

use ely_industry::{gauge_rn_r};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gauge_rn_r().gauge("CMM-2").grr(18.4).sources(vec![12.0, 6.4, 81.6]).categories(7))))
}

#[test]
fn gauge_rn_r_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MARGINAL").unwrap(), "missing {}; on screen: {:?}", "text:MARGINAL", app.screen().texts());
    assert!(app.screen().matches("label:/Distinct categories 7/").unwrap(), "missing {}; on screen: {:?}", "label:/Distinct categories 7/", app.screen().texts());
}
