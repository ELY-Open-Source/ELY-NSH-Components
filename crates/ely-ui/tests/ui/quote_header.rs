//! 0361 QuoteHeader: generated from compose; renders and answers its checks.

use ely_nsh_finance::{quote_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quote_header().symbol("AAPL").name("Apple").values(vec![189.3, 1.25, 187.0, 190.1, 186.4, 52.1]).trend(vec![187.0, 188.2, 189.3])))
}

#[test]
fn quote_header_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL").unwrap(), "missing {}; on screen: {:?}", "text:AAPL", app.screen().texts());
    assert!(app.screen().matches("text:LAST").unwrap(), "missing {}; on screen: {:?}", "text:LAST", app.screen().texts());
    assert!(app.screen().matches("text:190.10").unwrap(), "missing {}; on screen: {:?}", "text:190.10", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QH_CHANGE".into(), "QV0S0".into()), ("QH_HIGH".into(), "QV1S0".into()), ("QH_LAST".into(), "QV2S0".into()), ("QH_LOW".into(), "QV3S0".into()), ("QH_OPEN".into(), "QV4S0".into()), ("QH_PERCENT".into(), "QV5S0".into()), ("QH_SESSION".into(), "QV6S0".into()), ("QH_TREND".into(), "QV7S0".into()), ("QH_VOLUME".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quote_header().symbol("AAPL").name("Apple").values(vec![189.3, 1.25, 187.0, 190.1, 186.4, 52.1]).trend(vec![187.0, 188.2, 189.3])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quote_header().symbol("AAPL").name("Apple").values(vec![189.3, 1.25, 187.0, 190.1, 186.4, 52.1]).trend(vec![187.0, 188.2, 189.3])))
}

#[test]
fn quote_header_overrides_copy() {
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
