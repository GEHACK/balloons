//! The ticket template rules: no custom template means the built-in one, and
//! only a template that compiles is saved.

mod common;

use bode_backend::{printing::Printing, store::Store, ticket::DEFAULT_TEMPLATE, tracker::Tracker};
use common::fresh_store;
use std::sync::Arc;
use tempfile::TempDir;

const CUSTOM: &str = r#"
#set page(width: float(sys.inputs.at("page_width_mm")) * 1mm, height: auto, margin: 0pt)
custom
"#;

async fn printing() -> (Printing, Store, TempDir) {
    let (store, dir) = fresh_store().await;
    let tracker = Arc::new(Tracker::new(store.clone()));
    let (printing, _queue) = Printing::new(store.clone(), tracker);
    (printing, store, dir)
}

#[tokio::test(flavor = "multi_thread")]
async fn reads_the_built_in_template_until_one_is_saved() {
    let (printing, _store, _dir) = printing().await;
    let template = printing.template().await.unwrap();
    assert_eq!(template.current, DEFAULT_TEMPLATE);
    assert_eq!(template.default, DEFAULT_TEMPLATE);
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_an_empty_template() {
    let (printing, store, _dir) = printing().await;
    for empty in ["", " \n\t"] {
        let err = printing.save_template(empty.into()).await.unwrap_err();
        assert_eq!(
            format!("{err:#}"),
            "The template is empty. Use Restore default to start over."
        );
    }
    assert_eq!(store.ticket_template().await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_and_does_not_store_a_template_that_does_not_compile() {
    let (printing, store, _dir) = printing().await;
    let err = printing.save_template("#nope".into()).await.unwrap_err();
    assert!(format!("{err:#}").contains("nope"), "{err:#}");
    assert_eq!(store.ticket_template().await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_custom_template_is_stored_and_read_back() {
    let (printing, store, _dir) = printing().await;
    printing.save_template(CUSTOM.into()).await.unwrap();
    assert_eq!(
        store.ticket_template().await.unwrap().as_deref(),
        Some(CUSTOM)
    );
    let template = printing.template().await.unwrap();
    assert_eq!(template.current, CUSTOM);
    assert_eq!(template.default, DEFAULT_TEMPLATE);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_built_in_template_is_stored_as_none() {
    let (printing, store, _dir) = printing().await;
    printing.save_template(CUSTOM.into()).await.unwrap();
    printing
        .save_template(DEFAULT_TEMPLATE.into())
        .await
        .unwrap();
    assert_eq!(store.ticket_template().await.unwrap(), None);
    assert_eq!(printing.template().await.unwrap().current, DEFAULT_TEMPLATE);
}
