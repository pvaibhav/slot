use slot_gfx::BACKDROP;
use slot_ui::{edge, housing, opening};

#[test]
fn every_chrome_band_is_visible_against_its_neighbour() {
    let d = |a: [f32; 4], b: [f32; 4]| -> f32 {
        (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>() * 255.0
    };
    assert!(
        d(housing(), BACKDROP) > 60.0,
        "the housing vanishes into the backdrop"
    );
    assert!(
        d(opening(), housing()) > 40.0,
        "the opening vanishes into the housing"
    );
    assert!(
        d(edge(), opening()) > 60.0,
        "the lip vanishes into the opening"
    );
}
