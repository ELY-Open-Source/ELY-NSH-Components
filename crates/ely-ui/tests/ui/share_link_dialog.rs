//! 1470 ShareLinkDialog: generated from compose; renders and answers its checks.

use ely_nsh_video::{share_link_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(share_link_dialog().link("https://review.example/h3").on_downloads(move |v: &bool| said.set(format!("downloads {v}").into())))))
}

#[test]
fn share_link_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Allow downloads/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:downloads true").unwrap(), "missing {}; on screen: {:?}", "text:said:downloads true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SK_DOWNLOADS".into(), "QV0S0".into()), ("SK_DOWNLOADS_HINT".into(), "QV1S0".into()), ("SK_OFF".into(), "QV2S0".into()), ("SK_ON".into(), "QV3S0".into()), ("SK_PASSWORD".into(), "QV4S0".into()), ("SK_PASSWORD_HINT".into(), "QV5S0".into()), ("SK_REVEAL".into(), "QV6S0".into()), ("SK_TARGETS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5".into()), ("SK_TITLE".into(), "QV8S0".into()), ("SK_WORDS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(share_link_dialog().link("https://review.example/h3").on_downloads(move |v: &bool| said.set(format!("downloads {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(share_link_dialog().link("https://review.example/h3").on_downloads(move |v: &bool| said.set(format!("downloads {v}").into())))))
}

#[test]
fn share_link_dialog_overrides_copy() {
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
