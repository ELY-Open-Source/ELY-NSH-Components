//! 0405 CostBasisPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{cost_basis_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_basis_panel().cost(150.0).last(189.0).qty(10.0).on_method(move |i: &u32| said.set(format!("method {i}").into()))))
}

#[test]
fn cost_basis_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1500.00").unwrap(), "missing {}; on screen: {:?}", "text:1500.00", app.screen().texts());
    assert!(app.screen().matches("text:390.00").unwrap(), "missing {}; on screen: {:?}", "text:390.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_BASIS".into(), "QV0S0".into()), ("CB_FORMAT".into(), "QV1S0 {value}".into()), ("CB_METHOD".into(), "QV2S0".into()), ("CB_METHODS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CB_RAIL".into(), "QV4S0".into()), ("CB_TERMS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CB_THUMBS".into(), "QV6S0 | QV6S1".into()), ("CB_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_basis_panel().cost(150.0).last(189.0).qty(10.0).on_method(move |i: &u32| said.set(format!("method {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_basis_panel().cost(150.0).last(189.0).qty(10.0).on_method(move |i: &u32| said.set(format!("method {i}").into()))))
}

#[test]
fn cost_basis_panel_overrides_copy() {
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
