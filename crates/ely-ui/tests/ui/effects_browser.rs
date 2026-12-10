//! 1420 EffectsBrowser: generated from compose; renders and answers its checks.

use ely_video::{effects_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(effects_browser().groups(vec!["Blur".into(), "Color".into()]).counts(vec!["4".into(), "9".into()]).effects(vec!["Lens blur".into()]).details(vec!["Bokeh".into()]).on_add(move |i: &u32| said.set(format!("add {i}").into())))))
}

#[test]
fn effects_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/lens blur/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0", app.screen().texts());
}
