use gtk::gio;

use crate::photo::Photo;

/// Trip, name, date taken, size in kB. The same library as the trees
/// example, flattened: the folders are gone, and the year and trip are now
/// things a photo knows about itself.
///
/// Deliberately in import order, not date order. Sections are runs of
/// neighbouring items, so a list has to be sorted by whatever it's grouped
/// by before headers mean anything. Here the sort model does that.
const PHOTOS: &[(&str, &str, &str, u64)] = &[
    ("Japan", "DSCF0412.RAF", "2025-04-02", 24_000),
    ("Japan", "DSCF0413.jpg", "2025-04-02", 12_400),
    ("Tasmania", "DSCF0102.RAF", "2024-03-09", 24_100),
    ("Tasmania", "DSCF0103.jpg", "2024-03-09", 9_800),
    ("Blue Mountains", "DSCF0702.RAF", "2026-06-13", 23_000),
    ("Japan", "DSCF0588.jpg", "2025-04-09", 9_100),
    ("Tasmania", "DSCF0141.jpg", "2024-03-12", 10_600),
    ("Blue Mountains", "DSCF0815.jpg", "2026-06-14", 10_200),
    ("Christmas", "IMG_1532.HEIC", "2024-12-25", 2_100),
    ("Japan", "IMG_0911.HEIC", "2025-04-10", 1_800),
    ("", "IMG_0934.HEIC", "2025-04-21", 2_100),
    ("Christmas", "IMG_1540.HEIC", "2024-12-25", 1_900),
    ("Garden", "IMG_2041.jpg", "2025-10-18", 3_200),
    ("Blue Mountains", "IMG_2290.jpg", "2026-06-14", 4_600),
    ("Garden", "IMG_2077.jpg", "2025-11-01", 2_900),
];

/// One flat `GListStore`. Everything else, the sorting, the grouping and the
/// headers, sits in the models and views above it.
pub fn starting_library() -> gio::ListStore {
    let store = gio::ListStore::new::<Photo>();
    for (trip, name, taken, kb) in PHOTOS {
        store.append(&Photo::new(name, trip, taken, kb * 1_000));
    }
    store
}
