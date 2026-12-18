//! Compares the layout engine with what the Swift one answered for the same windows.

use geometry::Rect;
use serde_json::Value;
use shade_core::{WindowAction, layout_engine};

fn rect(value: &Value) -> Rect {
    let n: Vec<f64> = value.as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
    Rect::new(n[0], n[1], n[2], n[3])
}

/// Field by field, as `==` on `Rect` is more lenient.
fn numbers(rect: Rect) -> [f64; 4] {
    [rect.origin.x, rect.origin.y, rect.size.width, rect.size.height]
}

#[test]
fn every_action_gives_the_frame_swift_gave() {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/layout.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 1034);
    for case in cases {
        let (window, screen) = (rect(&case["window"]), rect(&case["screen"]));
        for (action, expected) in WindowAction::ALL.into_iter().zip(case["frames"].as_array().unwrap()) {
            let expected = (!expected.is_null()).then(|| numbers(rect(expected)));
            let frame = layout_engine::frame(action, window, screen).map(numbers);
            assert_eq!(frame, expected, "{action:?} of {window:?} on {screen:?}");
        }
    }
}
