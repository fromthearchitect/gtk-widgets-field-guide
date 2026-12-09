use gtk::gio;

use crate::place::Place;

/// The same fifteen photos as the section-headers example, seen as places
/// rather than rows: the whole library, the favourites, and one place per
/// trip. "Snow" is a trip that's planned but has no photos yet.
///
/// The trips are deliberately out of order. The sidebar sorts them.
pub fn starting_places() -> gio::ListStore {
    let store = gio::ListStore::new::<Place>();
    store.append(&Place::library(
        "All photos",
        "folder-pictures-symbolic",
        15,
    ));
    store.append(&Place::library("Favourites", "starred-symbolic", 4));
    for (trip, count) in [
        ("Tasmania", 3),
        ("Japan", 4),
        ("Snow", 0),
        ("Blue Mountains", 3),
        ("Christmas", 2),
        ("Garden", 2),
    ] {
        store.append(&Place::trip(trip, count));
    }
    store
}
