//! 0687 ProductEditor: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{product_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_editor().title("LAMP").price(49.0).currency("USD").tags(vec!["OAK".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v.len()).into()))))
}

#[test]
fn product_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PRODUCT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save LAMP 4").unwrap(), "missing {}; on screen: {:?}", "text:said:save LAMP 4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PE_ADD_TAG".into(), "QV0S0".into()), ("PE_BASICS".into(), "QV1S0".into()), ("PE_COLLAPSE".into(), "QV2S0 {name}".into()), ("PE_DESCRIPTION".into(), "QV3S0".into()), ("PE_EXPAND".into(), "QV4S0 {name}".into()), ("PE_MEDIA".into(), "QV5S0".into()), ("PE_NAME".into(), "QV6S0".into()), ("PE_ONE".into(), "QV7S0".into()), ("PE_PHOTO".into(), "QV8S0".into()), ("PE_PHOTO_LABELS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5".into()), ("PE_PRICE".into(), "QV10S0".into()), ("PE_PRICING".into(), "QV11S0".into()), ("PE_REMOVE_TAG".into(), "QV12S0 {tag}".into()), ("PE_SAVE".into(), "QV13S0".into()), ("PE_TAGS".into(), "QV14S0".into()), ("PE_TAG_HINT".into(), "QV15S0".into()), ("PE_THREE".into(), "QV16S0".into()), ("PE_TITLE".into(), "QV17S0".into()), ("PE_TWO".into(), "QV18S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_editor().title("LAMP").price(49.0).currency("USD").tags(vec!["OAK".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_editor().title("LAMP").price(49.0).currency("USD").tags(vec!["OAK".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v.len()).into()))))
}

#[test]
fn product_editor_overrides_copy() {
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
