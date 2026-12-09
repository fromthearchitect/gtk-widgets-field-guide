use adw::prelude::*;

/// The widgets the rest of the window reads or drives.
pub struct Settings {
    pub page: gtk::Widget,
    pub show_counts: gtk::Switch,
    pub hide_empty: gtk::Switch,
    pub remove_empty: adw::ButtonRow,
}

/// A settings page made of list boxes. This is the other place a list box
/// beats `ListView`: a handful of rows, every one different. A switch here,
/// a folder button there, a read-only value, a pair of buttons. A
/// `ListView` would want one factory that can draw all of them. A list box
/// just takes the rows, in order.
///
/// `AdwPreferencesGroup` would build these boxes for you. They're built by
/// hand here so you can see what's inside one: a `GtkListBox` with no
/// selection and the `boxed-list` style.
pub fn build(photos: u32) -> Settings {
    let show_counts = switch(true);
    let hide_empty = switch(false);

    let folder = adw::ActionRow::builder()
        .title("Import folder")
        .subtitle("~/Pictures/Import")
        .build();
    let choose = gtk::Button::builder()
        .icon_name("document-open-symbolic")
        .tooltip_text("Choose a folder")
        .valign(gtk::Align::Center)
        .build();
    choose.add_css_class("flat");
    folder.add_suffix(&choose);
    // The whole row is the button: click anywhere on it, or focus it and
    // press Enter, and the button is clicked.
    folder.set_activatable_widget(Some(&choose));
    let row = folder.clone();
    choose.connect_clicked(move |button| {
        let row = row.clone();
        let window = button.root().and_downcast::<gtk::Window>();
        gtk::FileDialog::builder()
            .title("Import folder")
            .build()
            .select_folder(
                window.as_ref(),
                gtk::gio::Cancellable::NONE,
                move |result| {
                    if let Ok(path) = result.map(|folder| folder.parse_name()) {
                        row.set_subtitle(&path);
                    }
                },
            );
    });

    // Read-only: no suffix, nothing to activate. The `property` style puts
    // the value, the subtitle, in the foreground and the title behind it.
    let library = adw::ActionRow::builder()
        .title("Photos in the library")
        .subtitle(photos.to_string())
        .build();
    library.add_css_class("property");

    let reset = adw::ButtonRow::builder()
        .title("Reset to defaults")
        .start_icon_name("edit-undo-symbolic")
        .build();
    let remove_empty = adw::ButtonRow::builder()
        .title("Remove empty trips")
        .start_icon_name("user-trash-symbolic")
        .build();
    remove_empty.add_css_class("destructive-action");

    let (counts, empty, row) = (show_counts.clone(), hide_empty.clone(), folder.clone());
    reset.connect_activated(move |_| {
        counts.set_active(true);
        empty.set_active(false);
        row.set_subtitle("~/Pictures/Import");
    });

    let page = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(24)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(12)
        .margin_end(12)
        .build();
    page.append(&group(
        Some("Sidebar"),
        &[
            &switch_row(
                "Show photo counts",
                "The number beside each place",
                &show_counts,
            ),
            &switch_row("Hide empty trips", "Trips with no photos yet", &hide_empty),
        ],
    ));
    page.append(&group(
        Some("Import"),
        &[folder.upcast_ref(), library.upcast_ref()],
    ));
    page.append(&group(
        None,
        &[reset.upcast_ref(), remove_empty.upcast_ref()],
    ));

    let clamp = adw::Clamp::builder().maximum_size(560).child(&page).build();
    let page = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .build()
        .upcast();

    Settings {
        page,
        show_counts,
        hide_empty,
        remove_empty,
    }
}

/// A heading and a boxed list of rows.
fn group(title: Option<&str>, rows: &[&gtk::Widget]) -> gtk::Box {
    let group = gtk::Box::new(gtk::Orientation::Vertical, 12);
    if let Some(title) = title {
        let heading = gtk::Label::builder().label(title).xalign(0.0).build();
        heading.add_css_class("heading");
        group.append(&heading);
    }

    // `None`: rows in a settings list are activated, not selected. With
    // the default single selection, clicking a row would leave it
    // highlighted.
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .build();
    list.add_css_class("boxed-list");
    for row in rows {
        list.append(*row);
    }
    group.append(&list);
    group
}

fn switch(active: bool) -> gtk::Switch {
    gtk::Switch::builder()
        .active(active)
        .valign(gtk::Align::Center)
        .build()
}

/// An `AdwActionRow` with a switch at the end. `activatable-widget` makes
/// the whole row a toggle: click its title, or focus it and press Space,
/// and the switch flips. (`AdwSwitchRow` is this, prebuilt.)
fn switch_row(title: &str, subtitle: &str, switch: &gtk::Switch) -> gtk::Widget {
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    row.add_suffix(switch);
    row.set_activatable_widget(Some(switch));
    row.upcast()
}
