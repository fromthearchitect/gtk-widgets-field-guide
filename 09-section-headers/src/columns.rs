use gtk::prelude::*;
use gtk::{glib, pango};

use crate::photo::Photo;

fn property(name: &str) -> gtk::PropertyExpression {
    gtk::PropertyExpression::new(Photo::static_type(), gtk::Expression::NONE, name)
}

/// A plain label cell. The cell's `item` is the Photo: no tree this time,
/// so no `TreeListRow` in the way.
fn label_factory(
    xalign: f32,
    label: impl Fn(gtk::PropertyExpression) -> gtk::Expression + 'static,
) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(move |_, cell| {
        let cell = cell.downcast_ref::<gtk::ColumnViewCell>().unwrap();

        let widget = gtk::Label::builder()
            .xalign(xalign)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        cell.set_child(Some(&widget));

        label(gtk::ColumnViewCell::this_expression("item")).bind(&widget, "label", Some(cell));
    });

    factory
}

fn text_column(title: &str, name: &str, expand: bool) -> gtk::ColumnViewColumn {
    let property_name = name.to_string();
    let factory = label_factory(0.0, move |photo| {
        photo.chain_property::<Photo>(&property_name).upcast()
    });

    gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .sorter(&gtk::StringSorter::new(Some(property(name))))
        .expand(expand)
        .resizable(true)
        .build()
}

pub fn name() -> gtk::ColumnViewColumn {
    text_column("Name", "name", true)
}

pub fn trip() -> gtk::ColumnViewColumn {
    text_column("Trip", "trip", true)
}

pub fn taken() -> gtk::ColumnViewColumn {
    text_column("Taken", "taken", false)
}

pub fn size() -> gtk::ColumnViewColumn {
    let factory = label_factory(1.0, |photo| {
        photo
            .chain_property::<Photo>("size")
            .chain_closure::<String>(glib::closure!(|_: Option<glib::Object>, size: u64| {
                glib::format_size(size).to_string()
            }))
            .upcast()
    });

    gtk::ColumnViewColumn::builder()
        .title("Size")
        .factory(&factory)
        .sorter(&gtk::NumericSorter::new(Some(property("size"))))
        .fixed_width(96)
        .build()
}
