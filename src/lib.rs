//! Louarch GUI
//!
//! Louarch GUI is a GUI for Louarch, a linux management tool.
//! It provides a graphical interface for managing various aspects of the system.
//!
//! Louarch GUI is written in Rust and uses GTK4 for the GUI.
//!
//! Louarch GUI is licensed under the GPL-3.0 license.
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, glib};
use gtk4 as gtk;

pub mod components;
pub mod view;

/// Creates and launches the Louarch GUI window
///
/// This function creates and launches the Louarch GUI window.
/// It sets up the window, adds the main view, and presents the window.
///
/// # Arguments
/// * `app` - The application instance
pub fn launch_window(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Dyanmic content page")
        .default_width(350)
        .default_height(70)
        .build();

    window.set_child(Some(&view::main_view(app, &window)));
    window.present();
}

/// Starts the Louarch GUI
///
/// This function creates application instance and starts the Louarch
/// GUI.
///
/// # Returns
/// * `glib::ExitCode` - The exit code
pub fn start() -> glib::ExitCode {
    let application = Application::builder()
        .application_id("org.louarch.gui")
        .build();

    application.connect_activate(launch_window);
    application.run()
}
