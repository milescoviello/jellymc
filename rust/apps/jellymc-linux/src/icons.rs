use std::fs;
use std::path::Path;

use gtk4 as gtk;

const SVGS: [(&str, &str); 2] = [
    (
        "jellymc-filter-symbolic",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <path fill="#2e3436" d="M1.5 2h13a.5.5 0 0 1 .38.82L10 8.6V13a.5.5 0 0 1-.28.45l-3 1.5A.5.5 0 0 1 6 14.5V8.6L1.12 2.82A.5.5 0 0 1 1.5 2z"/>
</svg>"##,
    ),
    (
        "jellymc-chapters-symbolic",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <path fill="#2e3436" d="M1 2h2v2H1zm4 0h10v2H5zM1 7h2v2H1zm4 0h7v2H5zm-4 5h2v2H1zm4 0h9v2H5z"/>
</svg>"##,
    ),
];

pub fn install(cache: &Path) {
    let base = cache.join("icons");
    let folder = base.join("hicolor/scalable/actions");
    let _ = fs::create_dir_all(&folder);
    for (name, svg) in SVGS {
        let file = folder.join(format!("{name}.svg"));
        if fs::read_to_string(&file).ok().as_deref() != Some(svg) {
            let _ = fs::write(&file, svg);
        }
    }
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::IconTheme::for_display(&display).add_search_path(&base);
    }
}
