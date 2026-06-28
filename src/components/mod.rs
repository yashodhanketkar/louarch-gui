//! Louarch GUI components
//!
//! This module provides various components for the Louarch GUI.
use gtk::prelude::*;
use gtk4 as gtk;
use gtk4::{ApplicationWindow, EventControllerKey, glib};

use crate::view;

/// Status bar for the Louarch GUI
///
/// This function sets up the status bar for the Louarch GUI.
/// It includes the application name, quit button, and about button.
///
/// # Arguments
/// * `app` - The application instance
/// * `window` - The application window
/// * `view_box` - The view box to add the status bar to
pub fn set_status_bar(
    app: &gtk::Application,
    window: &gtk::ApplicationWindow,
    view_box: &gtk::Box,
) {
    let top_box = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let status_bar = gtk::Statusbar::new();
    let context_id = status_bar.context_id("statusbar");
    let quit_button = gtk::Button::from_icon_name("window-close");
    let about_button = about_button(window);

    status_bar.set_hexpand(true);
    status_bar.push(context_id, "Louarch | GUI");

    quit_button.connect_clicked(glib::clone!(
        #[weak]
        app,
        move |_| app.quit()
    ));

    top_box.append(&status_bar);
    top_box.append(&about_button);
    top_box.append(&quit_button);

    view_box.append(&top_box);
}

/// Closing source for the Louarch GUI
///
/// This function provides contact information and source code links for
/// the Louarch GUI.
///
/// # Returns
/// * `gtk::Box` - The closing source box
pub fn bottom_box() -> gtk::Box {
    let src_box = gtk::Box::new(gtk::Orientation::Horizontal, 10);

    let src_btn = gtk::LinkButton::builder()
        .label("Source Code")
        .uri("https://github.com/yashodhanketkar/louarch")
        .build();

    let email_btn = gtk::LinkButton::builder()
        .label("Email")
        .uri("mailto:kykyashodhan@gmail.com")
        .build();

    src_box.set_valign(gtk::Align::Center);
    src_box.set_halign(gtk::Align::End);

    src_box.append(&email_btn);
    src_box.append(&src_btn);

    src_box
}

/// About button for the Louarch GUI
///
/// This function creates an about button for the Louarch GUI.
/// When clicked, it opens the about dialog for the Louarch GUI.
///
/// # Arguments
/// * `window` - The application window
///
/// # Returns
/// * `gtk::Button` - The about button
pub fn about_button(window: &gtk::ApplicationWindow) -> gtk::Button {
    let btn = gtk::Button::from_icon_name("help-about");
    btn.connect_clicked(glib::clone!(
        #[weak]
        window,
        move |_| {
            let about_dialog = &view::about::about_box(&window);
            about_dialog.show();
        }
    ));

    btn
}

/// Sets up the escape key to exit the Louarch GUI
///
/// # Arguments
/// * `window` - The application window
pub fn setup_esc_to_exit(window: &ApplicationWindow) {
    let esc_controller = EventControllerKey::new();

    esc_controller.connect_key_pressed(|_, key, _, _| {
        if let gtk::gdk::Key::Escape = key {
            std::process::exit(0);
        }
        glib::Propagation::Proceed
    });

    window.add_controller(esc_controller);
}
