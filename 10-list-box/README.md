# List Boxes

Companion code for Widgets #14, "The other kind of list", in [A Field Guide to GTK Widgets](https://fromthearchitect.dev/posts/gtk-widgets-field-guide/). The link goes here once the post is published.

The photo library again, this time as a sidebar and a preferences dialog,
both built from `GtkListBox`. The sidebar lists the library's places and
its trips under a "Trips" heading. The gear button opens a settings page of
`AdwActionRow`s and `AdwButtonRow`s, and those settings change the sidebar.

- **A list box is a container, not a view.** It holds real row widgets, one
  per row, all of them, all the time. That's the whole difference from
  `ListView`, and it's why it wins in some places and loses in others.
- **Where it wins: rows that are all different.** The preferences page has
  a switch, a folder button, a read-only value and two buttons. A list box
  just takes those rows in order. A `ListView` would need one factory that
  can draw every kind. Each group is a `GtkListBox` with the `boxed-list`
  style and no selection, built by hand so you can see what
  `AdwPreferencesGroup` would build for you.
- **`AdwActionRow`** is a title, a subtitle, and room for widgets at either
  end. Set `activatable-widget` and the whole row works that widget: click
  "Hide empty trips" anywhere, or focus it and press Space, and the switch
  flips. "Import folder" does the same with a button. "Photos in the
  library" has nothing to activate, and the `property` style shows it as a
  value.
- **`AdwButtonRow`** is a row that is a button. "Reset to defaults" puts
  the settings back. "Remove empty trips" has the `destructive-action`
  style and deletes trips with no photos from the store.
- **Where it also wins: a sidebar.** A short list that is all on screen
  anyway, with the `navigation-sidebar` style, keyboard focus that walks the
  rows, and a heading between rows from `set_header_func`.
- **`bind_model` makes a list box follow a model.** The sidebar is bound to
  a `GListStore` of places through the same `SortListModel` and
  `FilterListModel` a `ListView` would use. With a model bound, the list
  box's own `set_sort_func` and `set_filter_func` are unavailable: the model
  sorts and filters. `set_header_func` still works, and the "Trips" heading
  follows whichever trip sorts first. Add a trip that sorts before "Blue
  Mountains" and the heading moves to it.
- **Where it loses: long lists.** `bind_model` calls its closure for every
  item at once and keeps every row it made. Nothing is recycled. Run from a
  terminal and watch `row for …`: every place gets a row straight away,
  whether or not it's on screen. Turn "Hide empty trips" off again and
  "Snow" gets a brand new row. Eight places is nothing. A few thousand
  photos would be a few thousand widgets, which is the job `ListView` and
  its factory exist for.
- **New trip** (the + button) appends to the store, as Add photo did in the
  earlier examples. The sorter puts it among the trips and the sidebar
  selects it.
- Narrower than 500sp, the split view collapses to one page at a time, and
  picking a place moves on to it.

- `place.rs`: `Place`, one sidebar entry: title, icon, photo count, and
  whether it's a trip
- `library.rs`: the starting places, trips deliberately out of order
- `sidebar.rs`: the bound list box, its sorter and filter models, the row
  closure and the "Trips" header function
- `settings.rs`: the preferences page: boxed lists of action rows and
  button rows
- `window.rs`: the split view, the content pane, the settings wired to the
  sidebar, and the New trip and Preferences buttons
- `main.rs`: app bootstrap only

## Screenshots

The sidebar: the library's places, then the trips sorted by name under a
"Trips" heading, each with its photo count:

![The sidebar with All photos, Favourites and six trips under a Trips heading, Christmas selected](screenshots/sidebar.png)

The preferences dialog, open over the sidebar: two boxed lists of action
rows, then the button rows:

![The Preferences dialog over the main window, with Sidebar and Import groups and the Reset to defaults and Remove empty trips buttons](screenshots/preferences.png)

## Build and run

```bash
cargo run
```

## Series

This is part of [A Field Guide to GTK Widgets](https://fromthearchitect.dev/posts/gtk-widgets-field-guide/) on [fromthearchitect.dev](https://fromthearchitect.dev).
