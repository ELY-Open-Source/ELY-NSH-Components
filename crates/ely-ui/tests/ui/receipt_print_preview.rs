//! 0548 ReceiptPrintPreview: generated from compose; renders and answers its checks.

use ely_nsh_banking::{receipt_print_preview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(receipt_print_preview().shop("NORD CAFE").total("$9.40").code("R-1042").on_print(move || said.set("print".into())))))
}

#[test]
fn receipt_print_preview_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRINT RECEIPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_CODE".into(), "QV0S0".into()), ("PR_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PR_EMPTY".into(), "QV2S0".into()), ("PR_ITEMS".into(), "QV3S0".into()), ("PR_PRINT".into(), "QV4S0".into()), ("PR_TAG".into(), "QV5S0".into()), ("PR_TEAR".into(), "QV6S0".into()), ("PR_TOTAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(receipt_print_preview().shop("NORD CAFE").total("$9.40").code("R-1042").on_print(move || said.set("print".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(receipt_print_preview().shop("NORD CAFE").total("$9.40").code("R-1042").on_print(move || said.set("print".into())))))
}

#[test]
fn receipt_print_preview_overrides_copy() {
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
