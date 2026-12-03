//! Contract test against a live Arquivix instance.
//!
//! Skipped unless BOTH `ARQUIVIX_API_KEY` and `ARQUIVIX_BASE_URL` are set:
//!
//! ```sh
//! ARQUIVIX_API_KEY=arquivix_test_... ARQUIVIX_BASE_URL=http://localhost:3000 cargo test --test contract
//! ```

use arquivix_notas::Arquivix;

#[tokio::test]
#[ignore = "contract test — needs ARQUIVIX_API_KEY + ARQUIVIX_BASE_URL; run with `cargo test -- --ignored`"]
async fn health_and_company_page_against_live_instance() {
    let enabled =
        std::env::var("ARQUIVIX_API_KEY").is_ok() && std::env::var("ARQUIVIX_BASE_URL").is_ok();
    if !enabled {
        eprintln!("skipping contract test: ARQUIVIX_API_KEY / ARQUIVIX_BASE_URL not both set");
        return;
    }

    let arquivix = Arquivix::from_env().expect("client from env");

    let live = arquivix.health().live().await.expect("health.live");
    assert_eq!(live["status"], "ok");

    let page = arquivix
        .companies()
        .list(arquivix_notas::CompanyListParams {
            limit: Some(1),
            cursor: None,
        })
        .await
        .expect("companies.list");
    assert_eq!(page.pagination.limit, 1);
    assert!(page.data.len() <= 1);
}
