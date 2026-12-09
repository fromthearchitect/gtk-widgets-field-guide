use std::cell::Cell;

use adw::prelude::*;

use crate::library::starting_places;
use crate::place::Place;
use crate::settings;
use crate::sidebar;

pub fn build(app: &adw::Application) {
    let places = starting_places();
    let photos = places.item(0).and_downcast::<Place>().unwrap().count();

    let settings = settings::build(photos);
    let (list, filter, model) = sidebar::build(&places, &settings.show_counts);

    // "Hide empty trips" filters the model, not the list box. Turning it
    // on can only hide more; turning it off can only show more. Saying so
    // lets the filter model skip rows it already knows about.
    let hide_empty = settings.hide_empty.clone();
    filter.set_filter_func(move |item| !(hide_empty.is_active() && sidebar::is_empty_trip(item)));
    let changed = filter.clone();
    settings.hide_empty.connect_active_notify(move |switch| {
        changed.changed(if switch.is_active() {
            gtk::FilterChange::MoreStrict
        } else {
            gtk::FilterChange::LessStrict
        });
    });

    // "Remove empty trips" goes to the store. The list box hears about it
    // the way a ListView would, through items-changed, and drops the rows.
    let store = places.clone();
    settings.remove_empty.connect_activated(move |_| {
        store.retain(|item| !sidebar::is_empty_trip(item));
    });

    // The content pane shows whichever place is selected.
    let content = adw::StatusPage::new();
    let content_page = adw::NavigationPage::builder()
        .title("Photos")
        .child(&toolbar(&adw::HeaderBar::new(), &content))
        .build();
    let (shown, page) = (model.clone(), content_page.clone());
    list.connect_row_selected(move |_, row| {
        match row.and_then(|row| sidebar::place_at(&shown, row)) {
            Some(place) => {
                content.set_icon_name(Some(&place.icon_name()));
                content.set_title(&place.title());
                content.set_description(Some(&match place.count() {
                    0 => "No photos yet".to_string(),
                    1 => "1 photo".to_string(),
                    n => format!("{n} photos"),
                }));
                page.set_title(&place.title());
            }
            None => {
                content.set_icon_name(None);
                content.set_title("Nothing selected");
                content.set_description(Some("Choose a place in the sidebar"));
                page.set_title("Photos");
            }
        }
    });
    list.select_row(list.row_at_index(0).as_ref());

    // New trip: a store append, like Add photo in the earlier examples. The
    // sorter puts it among the other trips, and the header function moves
    // the "Trips" heading if it lands first.
    let new_trip = gtk::Button::builder()
        .icon_name("list-add-symbolic")
        .tooltip_text("New trip")
        .build();
    let (store, view, rows) = (places.clone(), list.clone(), model.clone());
    let added = Cell::new(0);
    new_trip.connect_clicked(move |_| {
        added.set(added.get() + 1);
        let trip = Place::trip(&format!("New trip {}", added.get()), 0);
        store.append(&trip);
        let position =
            (0..rows.n_items()).find(|&i| rows.item(i).as_ref() == Some(trip.upcast_ref()));
        if let Some(position) = position {
            view.select_row(view.row_at_index(position as i32).as_ref());
        }
    });

    let preferences = gtk::Button::builder()
        .icon_name("preferences-system-symbolic")
        .tooltip_text("Preferences")
        .build();

    let sidebar_header = adw::HeaderBar::new();
    sidebar_header.pack_start(&new_trip);
    sidebar_header.pack_end(&preferences);
    let sidebar_page = adw::NavigationPage::builder()
        .title("Photos")
        .child(&toolbar(
            &sidebar_header,
            &gtk::ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .child(&list)
                .build(),
        ))
        .build();

    let split = adw::NavigationSplitView::builder()
        .sidebar(&sidebar_page)
        .content(&content_page)
        .build();
    // Narrow, the split view shows one page at a time: picking a place
    // moves on to it.
    let narrow = split.clone();
    list.connect_row_activated(move |_, _| narrow.set_show_content(true));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("List Boxes")
        .default_width(760)
        .default_height(520)
        .content(&split)
        .build();

    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        500.0,
        adw::LengthUnit::Sp,
    ));
    breakpoint.add_setter(&split, "collapsed", Some(&true.to_value()));
    window.add_breakpoint(breakpoint);

    let dialog = adw::Dialog::builder()
        .title("Preferences")
        .content_width(480)
        .content_height(560)
        .child(&toolbar(&adw::HeaderBar::new(), &settings.page))
        .build();
    let parent = window.clone();
    preferences.connect_clicked(move |_| dialog.present(Some(&parent)));

    window.present();
}

fn toolbar(header: &adw::HeaderBar, content: &impl IsA<gtk::Widget>) -> adw::ToolbarView {
    let view = adw::ToolbarView::new();
    view.add_top_bar(header);
    view.set_content(Some(content));
    view
}
