use gtk::prelude::*;
use gtk::{gio, glib};

use crate::place::Place;

/// The sidebar is a `GtkListBox` bound to a model: one row per place, made
/// by a closure, with a "Trips" heading above the first trip.
///
/// This is where a list box is at its best. A sidebar is short, every row
/// is on screen anyway, and it wants things `ListView` makes awkward: a
/// heading between rows (`set_header_func`), the `navigation-sidebar`
/// style, and keyboard focus that walks the rows.
///
/// It's also where you can see its limit. `bind_model` calls the closure
/// once for *every* item, straight away, and keeps every row it made.
/// Nothing is recycled. Run from a terminal and watch `row for …`: each
/// place gets a row as soon as it's in the model, scrolled into view or
/// not. That's fine for eight places. For a few thousand photos it is a few
/// thousand widgets, which is the job `ListView` and its factory exist for.
pub fn build(
    places: &gio::ListStore,
    show_counts: &gtk::Switch,
) -> (gtk::ListBox, gtk::CustomFilter, gtk::FilterListModel) {
    // A bound list box can't sort or filter rows itself: with a model,
    // `set_sort_func` and `set_filter_func` are off the table. The model does
    // it, with the same SortListModel and FilterListModel as a ListView
    // would use.
    let sorter = gtk::CustomSorter::new(|a, b| {
        let (a, b) = (
            a.downcast_ref::<Place>().unwrap(),
            b.downcast_ref::<Place>().unwrap(),
        );
        match (a.is_trip(), b.is_trip()) {
            // Library places first, in the order they were added.
            (false, false) => gtk::Ordering::Equal,
            (false, true) => gtk::Ordering::Smaller,
            (true, false) => gtk::Ordering::Larger,
            (true, true) => a.title().cmp(&b.title()).into(),
        }
    });
    let sorted = gtk::SortListModel::new(Some(places.clone()), Some(sorter));
    let filter = gtk::CustomFilter::new(|_| true);
    let model = gtk::FilterListModel::new(Some(sorted), Some(filter.clone()));

    let list = gtk::ListBox::new();
    list.add_css_class("navigation-sidebar");

    let counts = show_counts.clone();
    list.bind_model(Some(&model), move |item| {
        let place = item.downcast_ref::<Place>().unwrap();
        println!("row for {}", place.title());
        row(place, &counts).upcast()
    });

    // Headers are the one row-level hook that still works with a model.
    // GTK calls this for a row and the row before it, whenever either
    // changes, so the heading follows the first trip wherever it goes.
    let positions = model.clone();
    list.set_header_func(move |row, before| {
        let place = |row: &gtk::ListBoxRow| {
            positions
                .item(row.index() as u32)
                .and_downcast::<Place>()
                .unwrap()
        };
        let first_trip =
            place(row).is_trip() && before.is_none_or(|before| !place(before).is_trip());
        if !first_trip {
            row.set_header(None::<&gtk::Widget>);
        } else if row.header().is_none() {
            let heading = gtk::Label::builder()
                .label("Trips")
                .xalign(0.0)
                .margin_top(12)
                .margin_start(12)
                .margin_bottom(6)
                .build();
            heading.add_css_class("heading");
            heading.add_css_class("dim-label");
            row.set_header(Some(&heading));
        }
    });

    (list, filter, model)
}

/// One sidebar row. Not a `ListBoxRow`: the list box wraps whatever the
/// closure returns in one.
fn row(place: &Place, show_counts: &gtk::Switch) -> gtk::Box {
    let icon = gtk::Image::from_icon_name(&place.icon_name());
    let title = gtk::Label::builder()
        .label(place.title())
        .xalign(0.0)
        .hexpand(true)
        .build();
    let count = gtk::Label::new(None);
    count.add_css_class("dim-label");
    count.add_css_class("numeric");

    place
        .bind_property("count", &count, "label")
        .transform_to(|_, n: u32| Some(n.to_string()))
        .sync_create()
        .build();
    show_counts
        .bind_property("active", &count, "visible")
        .sync_create()
        .build();

    let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    content.append(&icon);
    content.append(&title);
    content.append(&count);
    content
}

/// The place behind a row. The row's index is its position in the bound
/// model.
pub fn place_at(model: &gtk::FilterListModel, row: &gtk::ListBoxRow) -> Option<Place> {
    model.item(row.index() as u32).and_downcast::<Place>()
}

/// A trip with no photos yet. "Hide empty trips" filters these out of the
/// sidebar, and "Remove empty trips" deletes them from the store.
pub fn is_empty_trip(item: &glib::Object) -> bool {
    let place = item.downcast_ref::<Place>().unwrap();
    place.is_trip() && place.count() == 0
}
