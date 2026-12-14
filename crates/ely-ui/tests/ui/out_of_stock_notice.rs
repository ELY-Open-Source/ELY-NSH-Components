//! 0642 OutOfStockNotice: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{out_of_stock_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(out_of_stock_notice().product("LAMP").email("ana@nord.example").on_notify(move |e: &String| said.set(format!("notify {e}").into()))))
}

#[test]
fn out_of_stock_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NOTIFY ME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notify ana@nord.example").unwrap(), "missing {}; on screen: {:?}", "text:said:notify ana@nord.example", app.screen().texts());
    assert!(app.screen().matches("text:ALERT SET").unwrap(), "missing {}; on screen: {:?}", "text:ALERT SET", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OS_ASKED".into(), "QV0S0".into()), ("OS_ASKED_BODY".into(), "QV1S0 {email}".into()), ("OS_BODY".into(), "QV2S0 {product}".into()), ("OS_EMAIL".into(), "QV3S0".into()), ("OS_NOTIFY".into(), "QV4S0".into()), ("OS_SIMILAR".into(), "QV5S0".into()), ("OS_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(out_of_stock_notice().product("LAMP").email("ana@nord.example").on_notify(move |e: &String| said.set(format!("notify {e}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(out_of_stock_notice().product("LAMP").email("ana@nord.example").on_notify(move |e: &String| said.set(format!("notify {e}").into()))))
}

#[test]
fn out_of_stock_notice_overrides_copy() {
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
