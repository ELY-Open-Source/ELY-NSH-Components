//! 0396 PaperTradingToggle: generated from compose; renders and answers its checks.

use ely_nsh_finance::{paper_trading_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(paper_trading_toggle().on_change(move |on: &bool| said.set(format!("live {on}").into()))))
}

#[test]
fn paper_trading_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Paper trading active. Orders execute in simulation with no real capital at risk.").unwrap(), "missing {}; on screen: {:?}", "text:Paper trading active. Orders execute in simulation with no real capital at risk.", app.screen().texts());
    app.press("label:Trading environment").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:live true").unwrap(), "missing {}; on screen: {:?}", "text:said:live true", app.screen().texts());
    assert!(app.screen().matches("text:Live trading active. Orders route to real markets and commit real capital.").unwrap(), "missing {}; on screen: {:?}", "text:Live trading active. Orders route to real markets and commit real capital.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_LIVE".into(), "QV0S0".into()), ("PP_PAPER".into(), "QV1S0".into()), ("PP_SAFE".into(), "QV2S0".into()), ("PP_TITLE".into(), "QV3S0".into()), ("PP_WARNING".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(paper_trading_toggle().on_change(move |on: &bool| said.set(format!("live {on}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(paper_trading_toggle().on_change(move |on: &bool| said.set(format!("live {on}").into()))))
}

#[test]
fn paper_trading_toggle_overrides_copy() {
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
