//! 0367 TimeAndSales: generated from compose; renders and answers its checks.

use ely_nsh_finance::{time_and_sales};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(time_and_sales().block(1000.0).prints(vec![
    vec!["09:30:01".into(), "189.30".into(), "200".into(), "B".into()],
    vec!["09:30:02".into(), "189.31".into(), "5,000".into(), "S".into()],
])))
}

#[test]
fn time_and_sales_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:30:01").unwrap(), "missing {}; on screen: {:?}", "text:09:30:01", app.screen().texts());
    app.press("label:Blocks only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:09:30:01").unwrap(), "still shows {}; on screen: {:?}", "text:09:30:01", app.screen().texts());
    assert!(app.screen().matches("text:09:30:02").unwrap(), "missing {}; on screen: {:?}", "text:09:30:02", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_BLOCKS".into(), "QV0S0".into()), ("TS_EMPTY".into(), "QV1S0".into()), ("TS_PRICE".into(), "QV2S0".into()), ("TS_SIDE".into(), "QV3S0".into()), ("TS_SIZE".into(), "QV4S0".into()), ("TS_TIME".into(), "QV5S0".into()), ("TS_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(time_and_sales().block(1000.0).prints(vec![
    vec!["09:30:01".into(), "189.30".into(), "200".into(), "B".into()],
    vec!["09:30:02".into(), "189.31".into(), "5,000".into(), "S".into()],
])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(time_and_sales().block(1000.0).prints(vec![
    vec!["09:30:01".into(), "189.30".into(), "200".into(), "B".into()],
    vec!["09:30:02".into(), "189.31".into(), "5,000".into(), "S".into()],
])))
}

#[test]
fn time_and_sales_overrides_copy() {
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
