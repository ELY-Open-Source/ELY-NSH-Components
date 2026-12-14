//! 2586 ParameterSliders: generated from compose; renders and answers its checks.

use ely_nsh_ai::{parameter_sliders};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parameter_sliders().temperature(0.7).top(0.9).tokens(1024.0).on_reset(move || said.set("reset".into())))))
}

#[test]
fn parameter_sliders_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESET DEFAULTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_DECIMAL".into(), "QV0S0 {value}".into()), ("PS_PENALTY".into(), "QV1S0".into()), ("PS_RESET".into(), "QV2S0".into()), ("PS_TEMPERATURE".into(), "QV3S0".into()), ("PS_TOKENS".into(), "QV4S0".into()), ("PS_TOP".into(), "QV5S0".into()), ("PS_WHOLE".into(), "QV6S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parameter_sliders().temperature(0.7).top(0.9).tokens(1024.0).on_reset(move || said.set("reset".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parameter_sliders().temperature(0.7).top(0.9).tokens(1024.0).on_reset(move || said.set("reset".into())))))
}

#[test]
fn parameter_sliders_overrides_copy() {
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
