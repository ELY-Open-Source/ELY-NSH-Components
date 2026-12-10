//! 2282 ChillerPlant: generated from compose; renders and answers its checks.

use ely_industry::{chiller_plant};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chiller_plant().supply("6.7").back("12.2").efficiency(0.62).chillers(vec!["CH-1".into()]).states(vec!["On, 78%".into()]).on_stage(move |i: &u32| said.set(format!("stage {i}").into())))))
}

#[test]
fn chiller_plant_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Chilled supply 6\\.7/").unwrap(), "missing {}; on screen: {:?}", "label:/Chilled supply 6\\.7/", app.screen().texts());
    app.press("text:CH-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stage 0").unwrap(), "missing {}; on screen: {:?}", "text:said:stage 0", app.screen().texts());
}
