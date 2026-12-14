//! 2056 MediaLibrary: generated from compose; renders and answers its checks.

use ely_nsh_media::{media_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_library().on_kind(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[test]
fn media_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIDEO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kinds 1").unwrap(), "missing {}; on screen: {:?}", "text:said:kinds 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ML_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("ML_CLEAR".into(), "QV1S0".into()), ("ML_DROP".into(), "QV2S0".into()), ("ML_DROP_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 {n} | QV3S5".into()), ("ML_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("ML_KINDS".into(), "QV5S0".into()), ("ML_KIND_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("ML_LABEL".into(), "QV7S0".into()), ("ML_SEARCH".into(), "QV8S0".into()), ("ML_SEARCH_HINT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_library().on_kind(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_library().on_kind(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[test]
fn media_library_overrides_copy() {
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
