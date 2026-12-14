//! 2252 DefectImageGallery: generated from compose; renders and answers its checks.

use ely_nsh_industry::{defect_image_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_image_gallery().images(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Scratch".into()]).kinds(vec!["Scratch".into(), "Dent".into()]).on_filter(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[test]
fn defect_image_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kinds 1").unwrap(), "missing {}; on screen: {:?}", "text:said:kinds 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DG_FILTER".into(), "QV0S0".into()), ("DG_TITLE".into(), "QV1S0".into()), ("DG_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_image_gallery().images(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Scratch".into()]).kinds(vec!["Scratch".into(), "Dent".into()]).on_filter(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_image_gallery().images(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Scratch".into()]).kinds(vec!["Scratch".into(), "Dent".into()]).on_filter(move |v: &Vec<String>| said.set(format!("kinds {}", v.len()).into())))))
}

#[test]
fn defect_image_gallery_overrides_copy() {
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
