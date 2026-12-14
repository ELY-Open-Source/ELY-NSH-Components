//! 0363 TickerTape: generated from compose; renders and answers its checks.

use ely_nsh_finance::{ticker_tape};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ticker_tape().quotes(vec!["AAPL 189.30 +1.2%".into(), "MSFT 411.20 -0.4%".into()]).live(true)))
}

#[test]
fn ticker_tape_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Market ticker tape: AAPL 189.30 +1.2%").unwrap(), "missing {}; on screen: {:?}", "label:Market ticker tape: AAPL 189.30 +1.2%", app.screen().texts());
    assert!(app.screen().matches("label:Feed Live").unwrap(), "missing {}; on screen: {:?}", "label:Feed Live", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TT_FEED".into(), "QV0S0".into()), ("TT_LIVE".into(), "QV1S0".into()), ("TT_PAUSED".into(), "QV2S0".into()), ("TT_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ticker_tape().quotes(vec!["AAPL 189.30 +1.2%".into(), "MSFT 411.20 -0.4%".into()]).live(true)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ticker_tape().quotes(vec!["AAPL 189.30 +1.2%".into(), "MSFT 411.20 -0.4%".into()]).live(true)))
}

#[test]
fn ticker_tape_overrides_copy() {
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
