//! 0742 SkuDetail: generated from compose; renders and answers its checks.

use ely_logistics::{sku_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sku_detail().name("OAK LAMP").sku("LP-1").details(vec!["4006381".into(), "M".into(), "2.1 KG".into(), "NORDHUS".into()]).values(vec!["40".into(), "12".into(), "28".into()])))
}

#[test]
fn sku_detail_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NORDHUS").unwrap(), "missing {}; on screen: {:?}", "text:NORDHUS", app.screen().texts());
    assert!(app.screen().matches("text:28").unwrap(), "missing {}; on screen: {:?}", "text:28", app.screen().texts());
}
