use super::tagtheme::{CANONICAL, DISTINCT_OKLAB, oklab_distance, tag_theme};

#[test]
fn tag_colours_are_fixed_across_palettes_and_grounds() {
    let expected = [
        "#db2929", "#de882c", "#f4da2f", "#6dca81", "#4f6cbd", "#aa79e2", "#707070",
    ];
    assert_eq!(CANONICAL, expected);

    let theme = tag_theme();
    let expected = expected.map(str::to_owned);
    assert_eq!(theme.colors, expected);
    assert_eq!(theme.menu_colors, expected);
    assert!(!theme.fallback, "fixed swatches do not use digit fallback");
}

#[test]
fn fixed_tag_colours_remain_visibly_distinct() {
    for first in 0..CANONICAL.len() {
        for second in first + 1..CANONICAL.len() {
            let apart = oklab_distance(CANONICAL[first], CANONICAL[second]);
            assert!(
                apart >= DISTINCT_OKLAB,
                "{} and {} sit only {apart} apart",
                CANONICAL[first],
                CANONICAL[second]
            );
        }
    }
}
