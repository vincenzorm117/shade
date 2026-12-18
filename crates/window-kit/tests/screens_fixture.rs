//! Compares `ScreenGeometry` with what the Swift one answered for the same displays.

use serde_json::Value;
use window_kit::{Rect, ScreenGeometry, ScreenInfo};

fn rect(value: &Value) -> Rect {
    let n: Vec<f64> = value.as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
    Rect::new(n[0], n[1], n[2], n[3])
}

fn screen(value: &Value) -> ScreenInfo {
    ScreenInfo { frame: rect(&value["frame"]), visible_frame: rect(&value["visibleFrame"]) }
}

/// Field by field, as `==` on `Rect` is more lenient.
fn numbers(rect: Rect) -> [f64; 4] {
    [rect.origin.x, rect.origin.y, rect.size.width, rect.size.height]
}

#[test]
fn arrangements_answer_as_in_swift() {
    let arrangements: Value = serde_json::from_str(include_str!("fixtures/screens.json")).unwrap();
    let arrangements = arrangements.as_array().unwrap();
    assert_eq!(arrangements.len(), 6);
    for arrangement in arrangements {
        let geometry = ScreenGeometry::new(arrangement["input"].as_array().unwrap().iter().map(screen));
        let index = |found: Option<ScreenInfo>| match found {
            Some(found) => Value::from(geometry.screens().iter().position(|screen| *screen == found).unwrap()),
            None => Value::Null,
        };

        let expected: Vec<ScreenInfo> = arrangement["screens"].as_array().unwrap().iter().map(screen).collect();
        assert_eq!(geometry.screens(), expected);

        for case in arrangement["rects"].as_array().unwrap() {
            let rect = rect(&case["rect"]);
            assert_eq!(numbers(geometry.flipped(rect)), numbers(self::rect(&case["flipped"])), "flipped {rect:?}");
            assert_eq!(index(geometry.screen_containing(rect)), case["containing"], "screen containing {rect:?}");
        }
        for case in arrangement["after"].as_array().unwrap() {
            let from = screen(&case["screen"]);
            for (offset, expected) in (-4..=4).zip(case["offsets"].as_array().unwrap()) {
                assert_eq!(index(geometry.screen_after(from, offset)), *expected, "{offset} after {from:?}");
            }
        }
    }
}
