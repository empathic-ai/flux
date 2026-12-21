//! SurrealDB's IndexedDB storage, in a real browser.
//!
//! From the workspace root:
//!
//! ```sh
//! cargo empathic exec --platform web --preset client -- cargo test -p flux \
//!   --target wasm32-unknown-unknown --no-default-features \
//!   --features surrealdb,bevy_std,futures,tokio,common/futures --test indexeddb --no-run
//! ```
//!
//! then run the built `.wasm` with `wasm-bindgen-test-runner` (it needs a WebDriver,
//! or `NO_HEADLESS=1` and a browser opened at the address it prints).
//!
//! The first connection on a page needs SurrealDB's browser router to register a
//! session before serving its first request (`select_biased!` in
//! `engine/local/wasm.rs`); without that it fails with "Session not found".
#![cfg(all(target_arch = "wasm32", feature = "surrealdb"))]

use surrealdb::engine::any::{connect, Any};
use surrealdb::Surreal;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

async fn open(name: &str) -> Surreal<Any> {
    let db = connect(format!("indxdb://{name}")).await.expect("open IndexedDB");
    db.use_ns("flux").use_db("test").await.expect("select namespace");
    db
}

async fn count(db: &Surreal<Any>) -> i64 {
    let mut response = db
        .query("RETURN count(SELECT * FROM note)")
        .await
        .expect("count notes");
    response.take::<Option<i64>>(0).expect("read count").unwrap_or(0)
}

#[wasm_bindgen_test]
async fn records_survive_reopening_and_concurrent_writes() {
    let name = "flux-indexeddb-test";

    let db = open(name).await;
    db.query("DELETE note").await.expect("clear").check().expect("clear ok");
    db.query("CREATE note:first SET text = 'hello'").await.expect("create").check().expect("create ok");
    db.query("UPDATE note:first SET text = 'changed'").await.expect("update").check().expect("update ok");

    // Several writes in flight at once, as Bevy systems would issue them.
    let writes = (0..20).map(|i| {
        let db = db.clone();
        async move {
            db.query(format!("CREATE note:n{i} SET text = 'note {i}'"))
                .await
                .expect("concurrent create")
                .check()
                .expect("concurrent create ok");
        }
    });
    futures::future::join_all(writes).await;
    assert_eq!(count(&db).await, 21);
    drop(db);

    // A fresh connection reads what the first one stored.
    let db = open(name).await;
    assert_eq!(count(&db).await, 21);
    let mut response = db.query("RETURN (SELECT VALUE text FROM ONLY note:first)").await.expect("select");
    let text: Option<String> = response.take(0).expect("read text");
    assert_eq!(text.as_deref(), Some("changed"));

    db.query("DELETE note").await.expect("delete").check().expect("delete ok");
    assert_eq!(count(&db).await, 0);
}

/// Adds one visit per page load. Run twice in one browser profile to see records
/// outlive the page: the logged count goes up.
#[wasm_bindgen_test]
async fn records_outlive_the_page() {
    let db = open("flux-indexeddb-visits").await;
    db.query("CREATE visit").await.expect("create").check().expect("create ok");
    let mut response = db.query("RETURN count(SELECT * FROM visit)").await.expect("count");
    let visits: Option<i64> = response.take(0).expect("read count");
    assert!(visits.unwrap_or(0) >= 1);
    console_log!("indexeddb visits: {}", visits.unwrap_or(0));
}
