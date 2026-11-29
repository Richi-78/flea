use super::Theme;
use gpui::{Hsla, Rgba};

const FIXED_TAGS: [&str; 7] = [
    "#db2929", "#de882c", "#f4da2f", "#6dca81", "#4f6cbd", "#aa79e2", "#707070",
];

// Every frozen stock palette plus the two fixture themes, so no installed theme changes the inputs.
fn palettes() -> Vec<(String, String)> {
    let doc = flea::jsondoc::parse(include_str!(
        "../../../../tests/fixtures/theme-palettes.json"
    ))
    .expect("frozen palettes");
    let mut out: Vec<(String, String)> = doc
        .get("palettes")
        .and_then(|p| p.as_object())
        .expect("palettes object")
        .iter()
        .map(|(name, text)| {
            (
                name.clone(),
                text.as_str().expect("palette text").to_owned(),
            )
        })
        .collect();
    assert!(out.len() >= 23, "stock palette coverage shrank");
    out.push((
        "sunset".into(),
        include_str!("../../../../tests/fixtures/sunset/colors.toml").into(),
    ));
    out.push((
        "cool-dawn".into(),
        include_str!("../../../../tests/fixtures/cool-dawn/colors.toml").into(),
    ));
    out
}

fn rgb(color: Hsla) -> [f64; 3] {
    let c: Rgba = color.into();
    [c.r, c.g, c.b].map(|v| f64::from((v.clamp(0., 1.) * 255.).round()) / 255.)
}

fn hex(color: Hsla) -> String {
    flea::ui_logic_rail_places::tagtheme::hex_of(rgb(color))
}

#[test]
fn every_theme_uses_the_same_fixed_tag_colours_in_listings_and_menus() {
    for (name, text) in palettes() {
        let theme = Theme::from_text(&text);
        for (at, expected) in FIXED_TAGS.iter().enumerate() {
            assert_eq!(
                hex(theme.tag_listing_inks[at]),
                *expected,
                "{name} listing tag {at}"
            );
            assert_eq!(
                hex(theme.tag_menu_inks[at]),
                *expected,
                "{name} menu tag {at}"
            );
        }
    }
}
