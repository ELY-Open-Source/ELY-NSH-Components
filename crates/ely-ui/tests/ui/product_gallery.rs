//! 0591 ProductGallery: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{product_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_gallery().images(vec!["a.png".into(), "b.png".into(), "c.png".into()]).captions(vec!["FRONT".into(), "SIDE".into(), "BACK".into()]).on_change(move |i: &u32| said.set(format!("shot {i}").into()))))
}

#[test]
fn product_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:BACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shot 2").unwrap(), "missing {}; on screen: {:?}", "text:said:shot 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GA_BOX".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("GA_CONTROLS".into(), "QV1S0 | QV1S1 | QV1S2 {index} {count}".into()), ("GA_COUNTER".into(), "QV2S0 {n} {total}".into()), ("GA_LABEL".into(), "QV3S0".into()), ("GA_SHOW".into(), "QV4S0 {label}".into()), ("GA_ZOOM".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_gallery().images(vec!["a.png".into(), "b.png".into(), "c.png".into()]).captions(vec!["FRONT".into(), "SIDE".into(), "BACK".into()]).on_change(move |i: &u32| said.set(format!("shot {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_gallery().images(vec!["a.png".into(), "b.png".into(), "c.png".into()]).captions(vec!["FRONT".into(), "SIDE".into(), "BACK".into()]).on_change(move |i: &u32| said.set(format!("shot {i}").into()))))
}

#[test]
fn product_gallery_overrides_copy() {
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
