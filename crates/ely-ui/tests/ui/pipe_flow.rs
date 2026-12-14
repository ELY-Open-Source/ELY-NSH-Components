//! 2187 PipeFlow: generated from compose; renders and answers its checks.

use ely_nsh_industry::{pipe_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pipe_flow().name("L-12").rate(18.4).history(vec![17.0, 18.0, 18.4]).unit("m³/h").on_direction(move |i: &u32| said.set(format!("dir {i}").into())))))
}

#[test]
fn pipe_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:L-12").unwrap(), "missing {}; on screen: {:?}", "text:L-12", app.screen().texts());
    app.press("text:REVERSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dir 1").unwrap(), "missing {}; on screen: {:?}", "text:said:dir 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_DIRECTION".into(), "QV0S0".into()), ("PF_DIRECTIONS".into(), "QV1S0 | QV1S1".into()), ("PF_RATE".into(), "QV2S0".into()), ("PF_TREND".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pipe_flow().name("L-12").rate(18.4).history(vec![17.0, 18.0, 18.4]).unit("m³/h").on_direction(move |i: &u32| said.set(format!("dir {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pipe_flow().name("L-12").rate(18.4).history(vec![17.0, 18.0, 18.4]).unit("m³/h").on_direction(move |i: &u32| said.set(format!("dir {i}").into())))))
}

#[test]
fn pipe_flow_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
