//! 1245 LoadBalancerConfig: generated from compose; renders and answers its checks.

use ely_devtools::{load_balancer_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_balancer_config().targets(vec!["10.0.0.4:80".into(), "10.0.0.5:80".into()]).path("/health").interval(10.0).on_save(move |e: &ely_devtools::LoadBalancerConfigEvent| { let ely_devtools::LoadBalancerConfigEvent::Save(m, t, p, i) = e; said.set(format!("save {m} {} {p} {i}", t.len()).into()) }))))
}

#[test]
fn load_balancer_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAST CONN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE CONFIG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1 2 /health 10").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1 2 /health 10", app.screen().texts());
}
