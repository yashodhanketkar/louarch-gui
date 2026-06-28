//! About dialog
//! Creates a about dialog for about louarch-gui
use gtk::prelude::*;
use gtk4 as gtk;
use gtk4::glib;

use crate::view::_internal::add_margin;

/// Creates a dialog for about louarch-gui
///
/// # Arguments
/// * `window` - The parent window of the dialog
///
/// # Returns
/// * `gtk::Dialog` - The dialog
pub fn about_box(window: &gtk::ApplicationWindow) -> gtk::Dialog {
    let about_dia = gtk::Dialog::builder()
        .transient_for(window)
        .title("About louarch")
        .default_width(350)
        .default_height(70)
        .build();

    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 5);
    let close_button = close_button_dialog(&about_dia);
    add_margin(&view_box);
    add_about_text(&view_box);

    view_box.append(&close_button);
    about_dia.set_child(Some(&view_box));

    about_dia
}

/// Close dialog button
///
/// Closes the dialog when clicked
///
/// # Arguments
/// * `dialog` - The dialog to close
///
/// # Returns
/// * `gtk::Button` - The close button
fn close_button_dialog(dialog: &gtk::Dialog) -> gtk::Button {
    let btn = gtk::Button::with_label("Close");
    btn.connect_clicked(glib::clone!(
        #[weak]
        dialog,
        move |_| {
            dialog.destroy();
        }
    ));

    btn.set_halign(gtk::Align::Center);
    btn.set_valign(gtk::Align::Center);

    btn
}

/// Adds the about text to the view box
///
/// # Arguments
/// * `view_box` - The view box to add the text to
fn add_about_text(view_box: &gtk::Box) {
    for text in &[
        "About louarch-gui",
        "This is a gui for louarch",
        "Version: 0.1.0",
        "Author: Yashodhan Ketkar",
        "License: GPL-3.0",
        "Source: https://github.com/yashodhanketkar/louarch-gui",
    ] {
        let label = gtk::Label::new(Some(text));
        label.set_halign(gtk::Align::Start);
        view_box.append(&label);
    }
}
