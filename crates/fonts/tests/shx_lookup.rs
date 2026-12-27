//! How SHX fonts are found: drawing folders, the search path, the font map, an app's font
//! provider and FONTALT. Process-wide settings, so one test in its own binary. The fonts are
//! compiled here from shape source written for the test; nothing is read from a CAD install.

use std::sync::Arc;

use snipecad_fonts::shx::{self, FontProvider};
use snipecad_fonts::{TextFont, ttf};

const FONT: &str = "*0,4,lookup test\n6,2,0,0\n*65,4,UCA\n1,064,0\n";

struct Provider;

impl FontProvider for Provider {
    fn load(&self, file_name: &str) -> Option<Vec<u8>> {
        (file_name == "snipecad-provided.shx").then(|| shx::compile(FONT).ok()).flatten()
    }
}

#[test]
fn fonts_are_found_where_the_drawing_and_the_app_keep_them() {
    let bytes = shx::compile(FONT).unwrap();
    let dir = std::env::temp_dir().join(format!("snipecad-shx-lookup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("snipecad-beside.shx"), &bytes).unwrap();

    // Beside the drawing: found once the drawing's folder is known; a later change of folders
    // starts a new generation (viewers regenerate).
    assert!(shx::find("snipecad-beside.shx").is_none());
    let g = shx::generation();
    shx::add_drawing_dir(&dir);
    assert!(shx::generation() != g);
    assert_eq!(shx::drawing_dirs().first(), Some(&dir));
    assert!(shx::find("SNIPECAD-BESIDE").is_some_and(|f| f.has_shape(65)));
    assert!(TextFont::resolve("snipecad-beside.shx").is_shx());
    // A file whose name has another case than the drawing's (found on case-sensitive systems
    // too, by looking through the folder).
    std::fs::write(dir.join("SnipeCAD-Mixed.SHX"), &bytes).unwrap();
    assert!(shx::find("snipecad-mixed.shx").is_some());

    // The search path, and the font map renaming a font to one that is there.
    let other = dir.join("lib");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("snipecad-onpath.shx"), &bytes).unwrap();
    assert!(shx::find("snipecad-onpath.shx").is_none());
    shx::set_search_path(&other.to_string_lossy());
    assert!(shx::find("snipecad-onpath.shx").is_some());
    shx::set_font_map("snipecad-old.shx;snipecad-onpath.shx\nnonsense");
    assert_eq!(shx::font_map(), "snipecad-old.shx;snipecad-onpath.shx");
    assert!(shx::find("snipecad-old").is_some());
    shx::set_font_map("");

    // Aliases can find the reserved bundled shape, but mapping or registering the reserved
    // name itself cannot substitute a different font for it.
    let name = "cadcraft-soft-insulation-loop.shx";
    let embedded = shx::find(name).unwrap();
    shx::register(name, &bytes).unwrap();
    shx::set_font_map("cadcraft-insulation-alias.shx;cadcraft-soft-insulation-loop.shx\ncadcraft-soft-insulation-loop.shx;cadcraft-onpath.shx");
    assert!(Arc::ptr_eq(&embedded, &shx::find("CADCRAFT-INSULATION-ALIAS").unwrap()));
    assert!(Arc::ptr_eq(&embedded, &shx::find(name).unwrap()));
    shx::set_font_map("");
    shx::clear_registered();

    // An app's provider (the web build's file store).
    assert!(shx::find("snipecad-provided.shx").is_none());
    shx::set_provider(Some(Arc::new(Provider)));
    assert!(shx::find("snipecad-provided.shx").is_some());
    shx::set_provider(None);
    assert!(shx::find("snipecad-provided.shx").is_none());

    // FONTALT replaces a missing SHX font (and may name a big font after a comma).
    assert!(!TextFont::resolve("snipecad-missing.shx").is_shx());
    ttf::set_font_alt("snipecad-beside.shx");
    assert!(TextFont::resolve("snipecad-missing.shx").is_shx());
    assert!(!TextFont::resolve("").is_shx(), "the built-in font is not replaced");
    ttf::set_font_alt("");

    // Registered bytes (files opened alongside a drawing on the web) and clearing them.
    shx::register("snipecad-registered.shx", &bytes).unwrap();
    assert!(shx::find("snipecad-registered.shx").is_some());
    shx::clear_registered();
    assert!(shx::find("snipecad-registered.shx").is_none());

    shx::set_search_path("");
    assert_eq!(shx::search_path(), "");
    let _ = std::fs::remove_dir_all(&dir);
}
