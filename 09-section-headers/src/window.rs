use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;

use crate::columns;
use crate::headers;
use crate::library::starting_library;
use crate::photo::Photo;
use crate::rows;

fn property(name: &str) -> gtk::PropertyExpression {
    gtk::PropertyExpression::new(Photo::static_type(), gtk::Expression::NONE, name)
}

pub fn build(app: &adw::Application) {
    let store = starting_library();

    let column_view = gtk::ColumnView::new(None::<gtk::SelectionModel>);
    column_view.append_column(&columns::name());
    column_view.append_column(&columns::trip());
    column_view.append_column(&columns::taken());
    column_view.append_column(&columns::size());

    // Within a section: whatever column the table is sorted by, then the date
    // taken. With no column clicked the view's sorter calls everything equal
    // and the date decides.
    let sorter = gtk::MultiSorter::new();
    sorter.append(column_view.sorter().unwrap());
    sorter.append(gtk::StringSorter::new(Some(property("taken"))));

    // Two section sorters, one per grouping. A section sorter does two jobs.
    // The sort model sorts by it *before* the ordinary sorter, so equal items
    // end up next to each other; and two neighbours are in the same section
    // exactly when it calls them equal. The ordinary sorter only ever
    // reorders inside a section: click a column in the table and the photos
    // re-sort, but no photo leaves its year.
    let by_year = gtk::NumericSorter::builder()
        .expression(property("year"))
        .sort_order(gtk::SortType::Descending)
        .build();
    let by_trip = gtk::MultiSorter::new();
    by_trip.append(by_year.clone());
    by_trip.append(gtk::StringSorter::new(Some(property("trip"))));

    let sort_model = gtk::SortListModel::new(Some(store.clone()), Some(sorter));
    sort_model.set_section_sorter(Some(&by_year));

    // The filter sits above the sort model and passes its sections through:
    // FilterListModel, the selection models, FlattenListModel and a few more
    // implement GtkSectionModel by asking the model under them. Filter out
    // every photo in a section and its header goes with it.
    let filter = gtk::CustomFilter::new(|_| true);
    let filter_model = gtk::FilterListModel::new(Some(sort_model.clone()), Some(filter.clone()));
    let selection = gtk::NoSelection::new(Some(filter_model));

    column_view.set_model(Some(&selection));
    column_view.set_header_factory(Some(&headers::year()));

    let list_view = gtk::ListView::builder()
        .model(&selection)
        .factory(&rows::factory())
        .header_factory(&headers::year())
        .build();

    let status = gtk::Label::builder().xalign(0.0).hexpand(true).build();
    let grouped = Rc::new(Cell::new(true));
    let update_status = {
        let (status, grouped) = (status.clone(), grouped.clone());
        Rc::new(move |model: &gtk::NoSelection| {
            let photos = model.n_items();
            status.set_label(&if grouped.get() {
                match count_sections(model) {
                    1 => format!("{photos} photos in 1 section"),
                    n => format!("{photos} photos in {n} sections"),
                }
            } else {
                format!("{photos} photos")
            });
        })
    };
    update_status(&selection);

    let update = update_status.clone();
    selection.connect_items_changed(move |model, _, _, _| update(model));
    let update = update_status.clone();
    selection.connect_sections_changed(move |model, _, _| update(model));

    // Grouping by trip swaps the section sorter and the header factories.
    // Both views get their own factory: the header widgets are per view.
    //
    // "None" takes the header factories away rather than the section sorter.
    // A section model with no section sorter doesn't have zero sections, it
    // has one, from the first item to the last, and a view with a header
    // factory would put one header on top of the whole list.
    let grouping = gtk::DropDown::from_strings(&["By year", "By trip", "Ungrouped"]);
    let (model, list, table, update) = (
        sort_model.clone(),
        list_view.clone(),
        column_view.clone(),
        update_status.clone(),
    );
    let shown = selection.clone();
    grouping.connect_selected_notify(move |grouping| {
        let factory: fn() -> gtk::SignalListItemFactory = match grouping.selected() {
            0 => {
                model.set_section_sorter(Some(&by_year));
                headers::year
            }
            1 => {
                model.set_section_sorter(Some(&by_trip));
                headers::trip
            }
            _ => {
                model.set_section_sorter(None::<&gtk::Sorter>);
                list.set_header_factory(None::<&gtk::ListItemFactory>);
                table.set_header_factory(None::<&gtk::ListItemFactory>);
                grouped.set(false);
                update(&shown);
                return;
            }
        };
        list.set_header_factory(Some(&factory()));
        table.set_header_factory(Some(&factory()));
        grouped.set(true);
        update(&shown);
    });

    let search = gtk::SearchEntry::builder()
        .placeholder_text("Name or trip")
        .build();
    let entry = search.downgrade();
    filter.set_filter_func(move |item| {
        let Some(entry) = entry.upgrade() else {
            return true;
        };
        let text = entry.text().to_lowercase();
        let photo = item.downcast_ref::<Photo>().unwrap();
        photo.name().to_lowercase().contains(&text) || photo.trip().to_lowercase().contains(&text)
    });
    search.connect_search_changed(move |_| filter.changed(gtk::FilterChange::Different));

    // Appended to the end of the store, which is in no order at all. The
    // sort model puts it in the section it belongs to, creating the section
    // if there wasn't one ("Inbox" grouped by trip), and the header above it
    // counts one more photo.
    let add = gtk::Button::with_label("Add photo");
    let added = Cell::new(0);
    add.connect_clicked(move |_| {
        added.set(added.get() + 1);
        let today = glib::DateTime::now_local()
            .and_then(|now| now.format("%F"))
            .map(|date| date.to_string())
            .unwrap_or_else(|_| "2026-12-08".to_string());
        let photo = Photo::new(
            &format!("NEW_{:04}.jpg", added.get()),
            "Inbox",
            &today,
            3_000_000,
        );
        println!("adding {} taken {}", photo.name(), photo.taken());
        store.append(&photo);
    });

    let stack = adw::ViewStack::new();
    stack.add_titled_with_icon(
        &scrolled(&list_view),
        Some("list"),
        "List",
        "view-list-bullet-symbolic",
    );
    stack.add_titled_with_icon(
        &scrolled(&column_view),
        Some("table"),
        "Table",
        "view-list-symbolic",
    );

    let bar = gtk::Box::builder()
        .spacing(6)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(12)
        .margin_end(12)
        .build();
    bar.append(&status);
    bar.append(&search);
    bar.append(&add);

    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.append(&stack);
    page.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    page.append(&bar);

    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(
        &adw::ViewSwitcher::builder()
            .stack(&stack)
            .policy(adw::ViewSwitcherPolicy::Wide)
            .build(),
    ));
    header.pack_end(&grouping);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&page));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Section Headers")
        .default_width(720)
        .default_height(560)
        .content(&toolbar_view)
        .build();

    window.present();
}

fn scrolled(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(child)
        .vexpand(true)
        .build()
}

/// Walks the model the way a view does: ask for the section at a position,
/// jump to its end, ask again. `section()` returns `[start, end)`.
fn count_sections(model: &(impl IsA<gtk::SectionModel> + IsA<gtk::gio::ListModel>)) -> u32 {
    let n_items = model.n_items();
    let mut position = 0;
    let mut sections = 0;
    while position < n_items {
        let (_, end) = model.section(position);
        sections += 1;
        position = end;
    }
    sections
}
