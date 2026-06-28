//! Network options
//!
//! This module provides a view for network options.
use gtk::prelude::*;
use gtk4 as gtk;
use std::process;

use crate::view::_internal::add_margin;

/// Creates a view for network options
///
/// # Returns
/// * `gtk::Box` - The view
pub fn network_box() -> gtk::Box {
    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let network_label = gtk::Label::new(Some("WiFi Options"));
    let action_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);

    let connect_button = connect_button();
    let disconnect_button = disconnect_button();

    add_margin(&view_box);

    network_label.set_halign(gtk::Align::Center);
    action_row.set_halign(gtk::Align::Center);
    network_label.set_valign(gtk::Align::Center);
    action_row.set_valign(gtk::Align::Center);

    action_row.append(&connect_button);
    action_row.append(&disconnect_button);

    view_box.append(&network_label);
    view_box.append(&action_row);

    view_box
}

/// Creates a button for wifi connection
///
/// # Returns
/// * `gtk::Button` - The button
fn connect_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Connect");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["wifi", "connect"])
            .output();
    });

    btn
}

/// Creates a button for wifi disconnection
///
/// # Returns
/// * `gtk::Button` - The button
fn disconnect_button() -> gtk::Button {
    let btn = gtk::Button::with_label("Disconnect");
    btn.connect_clicked(|_| {
        let _ = process::Command::new("louarch")
            .args(["wifi", "disconnect"])
            .output();
    });

    btn
}
