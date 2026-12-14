//! 0368 IntradayChart: generated from compose; renders and answers its checks.

use ely_nsh_finance::{intraday_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(intraday_chart().prices(vec![187.0, 188.5, 189.3]).vwap(vec![187.0, 187.8, 188.3]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[test]
fn intraday_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Last price 189.30").unwrap(), "missing {}; on screen: {:?}", "label:Last price 189.30", app.screen().texts());
    app.press("text:5D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 1").unwrap(), "missing {}; on screen: {:?}", "text:said:range 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ID_DAY".into(), "QV0S0".into()), ("ID_LAST".into(), "QV1S0".into()), ("ID_PRICE".into(), "QV2S0".into()), ("ID_RANGE".into(), "QV3S0".into()), ("ID_TITLE".into(), "QV4S0".into()), ("ID_UNIT".into(), "QV5S0".into()), ("ID_VWAP".into(), "QV6S0".into()), ("ID_WEEK".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(intraday_chart().prices(vec![187.0, 188.5, 189.3]).vwap(vec![187.0, 187.8, 188.3]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(intraday_chart().prices(vec![187.0, 188.5, 189.3]).vwap(vec![187.0, 187.8, 188.3]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[test]
fn intraday_chart_overrides_copy() {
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
