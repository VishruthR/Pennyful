use tauri::{async_runtime::Mutex, Manager};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_store::StoreExt;
mod importers {
    pub(crate) mod american_express;
    pub(crate) mod bank_of_america;
    pub(crate) mod commands;
    pub(crate) mod types;
    pub(crate) mod wells_fargo;
}
mod credentials {
    pub(crate) mod commands;
}
mod plaid {
    pub(crate) mod commands;
    pub(crate) mod plaid_account;
    pub(crate) mod plaid_item;
    pub(crate) mod plaid_transaction;
    pub(crate) mod queries;
}
mod transactions {
    pub(crate) mod commands;
    pub(crate) mod dollars;
    pub(crate) mod full_transaction;
    pub(crate) mod queries;
    pub(crate) mod transaction;
}
mod accounts {
    pub(crate) mod account;
    pub(crate) mod account_type;
    pub(crate) mod commands;
    pub(crate) mod full_account;
    pub(crate) mod queries;
}
mod categories {
    pub(crate) mod category;
    pub(crate) mod category_overview;
    pub(crate) mod commands;
    pub(crate) mod queries;
}
mod banks {
    pub(crate) mod bank;
    pub(crate) mod commands;
    pub(crate) mod linked_institution;
    pub(crate) mod queries;
}
mod query {
    pub(crate) mod sort_dir;
}
mod db;

struct AppState {
    db: db::DatabaseState,
    link_token: Mutex<Option<String>>,
}

fn is_plaid_completion_url(urls: &[tauri::Url]) -> bool {
    urls.iter()
        .any(|u| u.as_str().starts_with("pennyful://plaid-complete"))
}

fn handle_plaid_deep_link(handle: &tauri::AppHandle, urls: Vec<tauri::Url>) {
    if !is_plaid_completion_url(&urls) {
        return;
    }

    let handle = handle.clone();
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<AppState>();
        match plaid::commands::complete_hosted_link(&handle, state.inner()).await {
            Ok(_access_token) => {}
            Err(e) => eprintln!("Plaid completion failed: {e}"),
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Add CrabNebula debugger to dev builds
    #[cfg(debug_assertions)]
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_devtools::init());
    #[cfg(not(debug_assertions))]
    let builder = tauri::Builder::default();

    builder
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Could not find applications data directory");

            /* Initialize persistent store */
            let _store = app.store("store.json")?;

            /* Initialize DB */
            let database = tauri::async_runtime::block_on(db::Database::new(&app_data_dir))
                .expect("Failed to initialize database");

            app.manage(AppState {
                db: db::DatabaseState(database.pool),
                link_token: Mutex::new(None),
            });

            /* Handle DeepLinks */
            let start_urls = app.deep_link().get_current()?;
            if let Some(urls) = start_urls {
                handle_plaid_deep_link(app.handle(), urls);
            }

            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                handle_plaid_deep_link(&handle, event.urls());
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_deep_link::init())
        .invoke_handler(tauri::generate_handler![
            categories::commands::get_category_details,
            categories::commands::get_category_overviews,
            categories::commands::set_category_budget,
            categories::commands::delete_category_budget,
            categories::commands::create_category,
            categories::commands::update_category,
            categories::commands::delete_category,
            accounts::commands::get_all_accounts,
            accounts::commands::get_accounts_of_item,
            banks::commands::get_linked_institutions,
            importers::commands::import_transactions,
            plaid::commands::get_plaid_items,
            plaid::commands::generate_link_token,
            plaid::commands::generate_access_token_from_hosted_link,
            plaid::commands::sync_transactions,
            plaid::commands::add_new_plaid_accounts,
            plaid::commands::get_accounts_of_item_from_plaid,
            plaid::commands::save_plaid_credentials,
            credentials::commands::save_plaid_client_id,
            credentials::commands::save_plaid_secret,
            transactions::commands::get_paginated_sorted_transactions,
            transactions::commands::update_transaction_category,
            transactions::commands::get_transactions_by_category,
            transactions::commands::get_num_transactions_by_category,
            transactions::commands::get_spending_and_income_by_date_range,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::Url;

    fn parse(list: &[&str]) -> Vec<Url> {
        list.iter()
            .map(|u| Url::parse(u).expect("valid url"))
            .collect()
    }

    #[test]
    fn matches_completion_url() {
        assert!(is_plaid_completion_url(&parse(&[
            "pennyful://plaid-complete"
        ])));
    }

    #[test]
    fn matches_completion_url_with_query_params() {
        assert!(is_plaid_completion_url(&parse(&[
            "pennyful://plaid-complete?status=success&code=abc"
        ])));
    }

    #[test]
    fn matches_when_completion_url_is_among_several() {
        assert!(is_plaid_completion_url(&parse(&[
            "pennyful://something-else",
            "pennyful://plaid-complete"
        ])));
    }

    #[test]
    fn ignores_other_deep_links() {
        assert!(!is_plaid_completion_url(&parse(&[
            "pennyful://something-else"
        ])));
        assert!(!is_plaid_completion_url(&parse(&[
            "https://plaid.com/plaid-complete"
        ])));
    }

    #[test]
    fn ignores_empty() {
        assert!(!is_plaid_completion_url(&[]));
    }
}
