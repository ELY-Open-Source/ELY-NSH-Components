//! 2556 LiveBrowserView: generated from compose; renders and answers its checks.

use ely_nsh_ai::{live_browser_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_browser_view().url("rail.example/fares").action("Filling the form").on_take_over(move || said.set("take".into())))))
}

#[test]
fn live_browser_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:rail.example/fares").unwrap(), "missing {}; on screen: {:?}", "text:rail.example/fares", app.screen().texts());
    app.press("text:TAKE CONTROL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take").unwrap(), "missing {}; on screen: {:?}", "text:said:take", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LB_DRIVING".into(), "QV0S0".into()), ("LB_LIVE".into(), "QV1S0".into()), ("LB_PAUSE".into(), "QV2S0".into()), ("LB_PAUSED".into(), "QV3S0".into()), ("LB_PLAY".into(), "QV4S0".into()), ("LB_STOP".into(), "QV5S0".into()), ("LB_TAKE".into(), "QV6S0".into()), ("LB_TIME".into(), "QV7S0 {t}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_browser_view().url("rail.example/fares").action("Filling the form").on_take_over(move || said.set("take".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_browser_view().url("rail.example/fares").action("Filling the form").on_take_over(move || said.set("take".into())))))
}

#[test]
fn live_browser_view_overrides_copy() {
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
