# Section Headers

Companion code for Widgets #35, "Lists with headings", in [A Field Guide to GTK Widgets](https://fromthearchitect.dev/posts/gtk-widgets-field-guide/). The link goes here once the post is published.

The photo library from the trees example, flattened: one `GListStore` of
photos, no folders, and headings in the list instead: every 2025 photo under
a "2025" header in one scrolling list. A `ListView` and a `ColumnView`
share the same model stack and both draw the headers.

- **Sections come from the model, headers from the view.** `SortListModel`
  takes a second sorter, the section sorter. It sorts by that first, so
  photos from the same year end up next to each other, and two neighbours
  are in the same section exactly when it calls them equal. The view takes
  a second factory, `header-factory`, and asks it for a header at the start
  of every section.
- **A header has no item of its own.** The header factory is handed a
  `ListHeader`, whose `item` is the first photo of the section. The title
  comes from whatever every photo in the section shares, the same thing the
  section sorter compares. `n-items` is the section's size and changes
  under a bound header.
- **The ordinary sorter stays inside a section.** Click a column in the
  table and the photos re-sort within their year; none of them moves to
  another one.
- **Sections pass through.** The filter and the selection model sit above
  the sort model and implement `GtkSectionModel` by asking it. Search for
  "japan" and the other years' headers go with their photos; the 2025 header
  counts four.
- **Grouping by trip** swaps the section sorter for one that compares year,
  then trip, and swaps both views' header factories.
- **Ungrouped** removes the header factories, not just the section sorter.
  A section model with no section sorter has one section covering the whole
  list, not none, so a view that still had a header factory would put a
  single header on top.
- **Add photo** appends to the end of the store, which is in import order.
  The sort model puts the photo in its section, and creates the section if
  there wasn't one: grouped by trip, the first add makes an "Inbox"
  section.
- The status bar counts sections the way a view finds them: `section(pos)`
  returns `[start, end)`, then ask again at `end`.

- `photo.rs`: `Photo`, with the year as its own property for the sorter and
  the header to read
- `library.rs`: the starting photos, in import order
- `headers.rs`: the two header factories, by year and by trip
- `rows.rs`: the `ListView` row factory
- `columns.rs`: the table's Name, Trip, Taken and Size columns
- `window.rs`: the model stack, the section sorters, both views, grouping,
  search and the Add button
- `main.rs`: app bootstrap only

## Screenshots

The list, grouped by year:

![The list grouped by year, with 2026 and 2025 headers and their photo counts](screenshots/list-by-year.png)

The table, sorted by Size. The photos re-sort inside each year, and no photo
leaves its section:

![The table sorted by Size, smallest first within each year](screenshots/table-by-size.png)

The table, sorted by Name, Z to A. The IMG files come before the DSCF files,
still within each year:

![The table sorted by Name descending, within each year](screenshots/table-by-name-desc.png)

Grouped by trip, after one Add photo. The new photo makes an "Inbox, 2026"
section:

![The list grouped by trip, with a new Inbox, 2026 section holding one photo](screenshots/trip-after-add.png)

## Build and run

```bash
cargo run
```

## Series

This is part of [A Field Guide to GTK Widgets](https://fromthearchitect.dev/posts/gtk-widgets-field-guide/) on [fromthearchitect.dev](https://fromthearchitect.dev).
