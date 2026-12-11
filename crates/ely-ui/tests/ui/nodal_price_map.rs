//! 2362 NodalPriceMap: generated from compose; renders and answers its checks.

use ely_energy::{nodal_price_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nodal_price_map().nodes(vec!["N-104".into(), "N-221".into()]).points(vec![vec![0.0, 1.0, 1.0, 38.2], vec![1.0, 2.0, 3.0, 91.4]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn nodal_price_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:91.40").unwrap(), "missing {}; on screen: {:?}", "text:91.40", app.screen().texts());
    app.press("text:N-221").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
