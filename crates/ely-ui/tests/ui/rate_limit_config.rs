//! 2625 RateLimitConfig: generated from compose; renders and answers its checks.

use ely_nsh_ai::{RateLimitConfigEvent, rate_limit_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_limit_config().requests(600.0).tokens(200000.0).concurrent(8.0).on_save(move |e: &RateLimitConfigEvent| { let RateLimitConfigEvent::Save(r, _, c) = e; said.set(format!("save {r} {c}").into()) }))))
}

#[test]
fn rate_limit_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE LIMITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 600 8").unwrap(), "missing {}; on screen: {:?}", "text:said:save 600 8", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RL_CONCURRENT".into(), "QV0S0".into()), ("RL_FORMAT".into(), "QV1S0 {value}".into()), ("RL_REQUESTS".into(), "QV2S0".into()), ("RL_REQUESTS_HINT".into(), "QV3S0".into()), ("RL_SAVE".into(), "QV4S0".into()), ("RL_TOKENS".into(), "QV5S0".into()), ("RL_TOKENS_HINT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_limit_config().requests(600.0).tokens(200000.0).concurrent(8.0).on_save(move |e: &RateLimitConfigEvent| { let RateLimitConfigEvent::Save(r, _, c) = e; said.set(format!("save {r} {c}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_limit_config().requests(600.0).tokens(200000.0).concurrent(8.0).on_save(move |e: &RateLimitConfigEvent| { let RateLimitConfigEvent::Save(r, _, c) = e; said.set(format!("save {r} {c}").into()) }))))
}

#[test]
fn rate_limit_config_overrides_copy() {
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
