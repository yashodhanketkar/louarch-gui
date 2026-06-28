//! Louarch GUI view
//!
//! This module provides the main view for the Louarch GUI.
//! It contains all the other views and widgets.
use crate::components;
use gtk::prelude::*;
use gtk4 as gtk;

mod _internal;
pub mod about;
mod audio;
mod bluetooth;
mod network;
mod osmode;
mod wallpaper;

/// Creates the main view for the Louarch GUI
///
/// This function creates the main view for the Louarch GUI.
/// It contains all the other views and widgets and is responsible for
/// setting up the layout and adding the widgets to the view.
///
/// # Arguments
/// * `app` - The application instance
/// * `window` - The application window
///
/// # Returns
/// * `gtk::Box` - The main view
pub fn main_view(app: &gtk::Application, window: &gtk::ApplicationWindow) -> gtk::Box {
    let view_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let lable_main = gtk::Label::new(Some("Louarch GUI"));
    let lable_desc = gtk::Label::new(Some("Louarch GUI is a gui for louarch"));

    _internal::add_margin(&view_box);
    lable_main.set_markup("<span size='16000' weight='bold'>Louarch GUI</span>");

    components::set_status_bar(app, window, &view_box);
    view_box.append(&lable_main);
    view_box.append(&lable_desc);

    view_box.append(&_internal::spacer());

    for v_box in &[
        audio::audio_box,
        bluetooth::bluetooth_box,
        osmode::osmode_box,
        wallpaper::wallpaper_box,
        network::network_box,
    ] {
        view_box.append(&v_box());
        view_box.append(&_internal::spacer());
    }

    view_box.append(&components::bottom_box());

    components::setup_esc_to_exit(window);

    view_box
}
