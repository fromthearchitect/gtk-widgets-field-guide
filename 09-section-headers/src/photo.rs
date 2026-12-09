use gtk::glib;

mod imp {
    use std::cell::{Cell, RefCell};

    use gtk::glib;
    use gtk::glib::Properties;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    #[derive(Default, Properties)]
    #[properties(wrapper_type = super::Photo)]
    pub struct Photo {
        #[property(get, set)]
        name: RefCell<String>,
        /// Empty for a photo that isn't part of a trip.
        #[property(get, set)]
        trip: RefCell<String>,
        /// ISO 8601, so the string order is the date order.
        #[property(get, set)]
        taken: RefCell<String>,
        /// The year out of `taken`, as its own property so a `NumericSorter`
        /// and a header can read it with a plain property expression.
        #[property(get, set)]
        year: Cell<u32>,
        /// Bytes.
        #[property(get, set)]
        size: Cell<u64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Photo {
        const NAME: &'static str = "FieldGuidePhoto";
        type Type = super::Photo;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Photo {}
}

glib::wrapper! {
    pub struct Photo(ObjectSubclass<imp::Photo>);
}

impl Photo {
    pub fn new(name: &str, trip: &str, taken: &str, size: u64) -> Self {
        let year: u32 = taken[..4].parse().expect("taken starts with a year");
        glib::Object::builder()
            .property("name", name)
            .property("trip", trip)
            .property("taken", taken)
            .property("year", year)
            .property("size", size)
            .build()
    }
}
