use gtk::glib;
use gtk::prelude::*;

use crate::photo::Photo;

/// The header for a section of photos taken in one year: "2025", and how
/// many photos are under it.
pub fn year() -> gtk::SignalListItemFactory {
    factory(|photo| {
        photo
            .chain_property::<Photo>("year")
            .chain_closure::<String>(glib::closure!(|_: Option<glib::Object>, year: u32| {
                year.to_string()
            }))
            .upcast()
    })
}

/// The header for a section of one trip. Trips don't cross years here, but
/// two years could each have a "Christmas", so the year goes in the title
/// too. That's why the trip sections are sorted by year first (see
/// `window.rs`).
pub fn trip() -> gtk::SignalListItemFactory {
    factory(|photo| {
        gtk::ClosureExpression::new::<String>(
            [
                photo.chain_property::<Photo>("trip").upcast(),
                photo.chain_property::<Photo>("year").upcast(),
            ],
            glib::closure!(|_: Option<glib::Object>, trip: String, year: u32| {
                match trip.as_str() {
                    "" => format!("No trip, {year}"),
                    trip => format!("{trip}, {year}"),
                }
            }),
        )
        .upcast()
    })
}

/// A header factory is an ordinary `SignalListItemFactory`. What it's handed
/// in setup is a `ListHeader`, not a `ListItem`, and a header's `item` is the
/// *first* item of its section. A section has no object of its own: the
/// title has to come from something every photo in it shares, which is the
/// same thing the section sorter compares.
fn factory(
    title: impl Fn(gtk::PropertyExpression) -> gtk::Expression + 'static,
) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(move |_, header| {
        let header = header.downcast_ref::<gtk::ListHeader>().unwrap();

        let label = gtk::Label::builder().xalign(0.0).hexpand(true).build();
        label.add_css_class("heading");
        let count = gtk::Label::new(None);
        count.add_css_class("dim-label");
        count.add_css_class("numeric");

        let content = gtk::Box::builder()
            .spacing(12)
            .margin_top(12)
            .margin_bottom(6)
            .margin_start(12)
            .margin_end(12)
            .build();
        content.append(&label);
        content.append(&count);
        header.set_child(Some(&content));

        title(gtk::ListHeader::this_expression("item")).bind(&label, "label", Some(header));

        // `n-items` is `end - start`, and it's a property, so a label bound
        // to it stays right whatever happens to the section. Don't count on
        // the header staying bound, though: on GTK 4.22, adding or removing
        // items in a section rebinds its header even when the first item
        // hasn't changed.
        gtk::ListHeader::this_expression("n-items")
            .chain_closure::<String>(glib::closure!(|_: Option<glib::Object>, n: u32| {
                match n {
                    1 => "1 photo".to_string(),
                    n => format!("{n} photos"),
                }
            }))
            .bind(&count, "label", Some(header));
    });

    factory
}
