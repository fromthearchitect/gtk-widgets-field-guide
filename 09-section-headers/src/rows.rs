use gtk::prelude::*;
use gtk::{glib, pango};

use crate::photo::Photo;

/// The list's rows: name, trip and date underneath, size on the right.
/// Nothing in here knows about sections. The headers are a second factory
/// on the same view, and the rows are laid out exactly as they would be
/// without them.
pub fn factory() -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();

        let name = gtk::Label::builder()
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        let detail = gtk::Label::builder()
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        detail.add_css_class("dim-label");
        detail.add_css_class("caption");

        let text = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .hexpand(true)
            .build();
        text.append(&name);
        text.append(&detail);

        let size = gtk::Label::new(None);
        size.add_css_class("dim-label");
        size.add_css_class("numeric");

        let content = gtk::Box::builder()
            .spacing(12)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(12)
            .margin_end(12)
            .build();
        content.append(&text);
        content.append(&size);
        list_item.set_child(Some(&content));

        let photo = gtk::ListItem::this_expression("item");
        photo
            .chain_property::<Photo>("name")
            .bind(&name, "label", Some(list_item));
        gtk::ClosureExpression::new::<String>(
            [
                photo.chain_property::<Photo>("trip").upcast(),
                photo.chain_property::<Photo>("taken").upcast(),
            ],
            glib::closure!(|_: Option<glib::Object>, trip: String, taken: String| {
                match trip.as_str() {
                    "" => taken,
                    trip => format!("{trip} · {taken}"),
                }
            }),
        )
        .bind(&detail, "label", Some(list_item));
        photo
            .chain_property::<Photo>("size")
            .chain_closure::<String>(glib::closure!(|_: Option<glib::Object>, size: u64| {
                glib::format_size(size).to_string()
            }))
            .bind(&size, "label", Some(list_item));
    });

    factory
}
