//! 1743 RideReceipt: generated from compose; renders and answers its checks.

use ely_nsh_travel::{ride_receipt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_receipt().total("£14.20").on_download(move || said.set("download".into())))))
}

#[test]
fn ride_receipt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Download receipt/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RC_CHARGES".into(), "QV0S0".into()), ("RC_COLUMNS".into(), "QV1S0 | QV1S1".into()), ("RC_DOWNLOAD".into(), "QV2S0".into()), ("RC_EMPTY".into(), "QV3S0".into()), ("RC_SORT".into(), "QV4S0 {column}".into()), ("RC_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("RC_TITLE".into(), "QV6S0".into()), ("RC_TOTAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_receipt().total("£14.20").on_download(move || said.set("download".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_receipt().total("£14.20").on_download(move || said.set("download".into())))))
}

#[test]
fn ride_receipt_overrides_copy() {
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
