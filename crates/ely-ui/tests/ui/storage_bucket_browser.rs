//! 1246 StorageBucketBrowser: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{storage_bucket_browser};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(storage_bucket_browser().buckets(vec!["assets".into()]).used(0.42).path(vec!["assets".into()]).folders(vec!["img".into()]).rows(vec![vec!["logo.svg".into(), "2048".into(), "1 Dec".into(), "svg".into()]]).on_upload(move || said.set("upload".into())))))
}

#[test]
fn storage_bucket_browser_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPLOAD OBJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SG_BUCKET".into(), "QV0S0".into()), ("SG_LABEL".into(), "QV1S0".into()), ("SG_PICK".into(), "QV2S0".into()), ("SG_READOUT".into(), "QV3S0 {value}".into()), ("SG_UPLOAD".into(), "QV4S0".into()), ("SG_USED".into(), "QV5S0".into()), ("SG_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(storage_bucket_browser().buckets(vec!["assets".into()]).used(0.42).path(vec!["assets".into()]).folders(vec!["img".into()]).rows(vec![vec!["logo.svg".into(), "2048".into(), "1 Dec".into(), "svg".into()]]).on_upload(move || said.set("upload".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(storage_bucket_browser().buckets(vec!["assets".into()]).used(0.42).path(vec!["assets".into()]).folders(vec!["img".into()]).rows(vec![vec!["logo.svg".into(), "2048".into(), "1 Dec".into(), "svg".into()]]).on_upload(move || said.set("upload".into())))))
}

#[test]
fn storage_bucket_browser_overrides_copy() {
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
