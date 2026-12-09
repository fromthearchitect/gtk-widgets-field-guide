use gtk::glib;

mod imp {
    use std::cell::{Cell, RefCell};

    use gtk::glib;
    use gtk::glib::Properties;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    #[derive(Default, Properties)]
    #[properties(wrapper_type = super::Place)]
    pub struct Place {
        #[property(get, set)]
        title: RefCell<String>,
        #[property(get, set)]
        icon_name: RefCell<String>,
        /// How many photos are in it. A trip you've planned but not been on
        /// yet has none.
        #[property(get, set)]
        count: Cell<u32>,
        /// Trips sort by name under a "Trips" heading; the library's own
        /// places stay where they were put, above it.
        #[property(get, set)]
        is_trip: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Place {
        const NAME: &'static str = "FieldGuidePlace";
        type Type = super::Place;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Place {}
}

glib::wrapper! {
    /// One entry in the sidebar: a place in the photo library.
    pub struct Place(ObjectSubclass<imp::Place>);
}

impl Place {
    pub fn library(title: &str, icon_name: &str, count: u32) -> Self {
        glib::Object::builder()
            .property("title", title)
            .property("icon-name", icon_name)
            .property("count", count)
            .property("is-trip", false)
            .build()
    }

    pub fn trip(title: &str, count: u32) -> Self {
        glib::Object::builder()
            .property("title", title)
            .property("icon-name", "mark-location-symbolic")
            .property("count", count)
            .property("is-trip", true)
            .build()
    }
}
