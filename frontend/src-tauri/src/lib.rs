// Prevents an additional console window from opening on Windows
// when running a release build (useful for GUI apps)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

// Local modules
mod database;
mod commands;
mod models;

// Import Tauri command handlers exposed to the frontend
use commands::{
    // Item commands
    get_items, create_item, delete_item,
    // Port commands
    get_ports, create_port, delete_port,
    // Quay commands
    get_quays, create_quay, delete_quay,
    // Goods commands
    get_goods, create_goods, delete_goods,
    // Activity commands
    get_activities, create_activity, delete_activity,
    // Ship commands
    get_ships, create_ship, delete_ship,
    // Company commands
    get_companies, create_company, delete_company,
    // Client commands
    get_clients, create_client, delete_client,
    // Invoice commands
    get_invoices, create_invoice, delete_invoice,
    // Section commands
    get_sections, create_section, delete_section,
    // Performance commands
    get_performances, create_performance, delete_performance,
    // Transport commands
    get_transports, create_transport, delete_transport,
};

/**
 * Main execution function for the Tauri application.
 */
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Enables the Tauri shell plugin (e.g. open URLs, run shell commands)
        .plugin(tauri_plugin_shell::init())

        // Runs custom setup logic before the app is fully started
        .setup(|app| {
            // Clone the application handle so it can be moved into an async task
            let handle = app.handle().clone();
            
            // Spawn an async task using Tauri's async runtime
            // (this avoids blocking the main thread during startup)
            tauri::async_runtime::spawn(async move {
                // Initialize the database asynchronously
                match database::init_database().await {
                    Ok(pool) => {
                        // Store the database connection pool in Tauri's state
                        // so it can be accessed by command handlers
                        handle.manage(pool);
                    }
                    Err(e) => {
                        // Log an error if database initialization fails
                        eprintln!("Failed to initialize database: {}", e);
                    }
                }
            });
            
            // Signal that setup completed successfully
            Ok(())
        })

        // Register Rust functions that can be invoked from the frontend
        .invoke_handler(tauri::generate_handler![
            // Item commands
            get_items,
            create_item,
            delete_item,
            // Port commands
            get_ports,
            create_port,
            delete_port,
            // Quay commands
            get_quays,
            create_quay,
            delete_quay,
            // Goods commands
            get_goods,
            create_goods,
            delete_goods,
            // Activity commands
            get_activities,
            create_activity,
            delete_activity,
            // Ship commands
            get_ships,
            create_ship,
            delete_ship,
            // Company commands
            get_companies,
            create_company,
            delete_company,
            // Client commands
            get_clients,
            create_client,
            delete_client,
            // Invoice commands
            get_invoices,
            create_invoice,
            delete_invoice,
            // Section commands
            get_sections,
            create_section,
            delete_section,
            // Performance commands
            get_performances,
            create_performance,
            delete_performance,
            // Transport commands
            get_transports,
            create_transport,
            delete_transport,
        ])

        // Start the Tauri application with the generated context
        .run(tauri::generate_context!())

        // Panic if the application fails to start
        .expect("error while running tauri application");
}
