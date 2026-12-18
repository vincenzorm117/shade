//! Compares `Rect` with what `CGRect` answered for the same rectangles.

use geometry::Rect;
use serde_json::Value;

fn rect(value: &Value) -> Rect {
    let n: Vec<f64> = value.as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
    Rect::new(n[0], n[1], n[2], n[3])
}

/// Field by field, as `==` on `Rect` is more lenient.
fn numbers(rect: Rect) -> [f64; 4] {
    [rect.origin.x, rect.origin.y, rect.size.width, rect.size.height]
}

#[test]
fn rects_behave_like_cgrect() {
    let cases: Value = serde_json::from_str(include_str!("fixtures/rects.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let (a, b) = (rect(&case["a"]), rect(&case["b"]));
        let edges: Vec<f64> = case["edges"].as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
        assert_eq!(
            vec![a.min_x(), a.mid_x(), a.max_x(), a.min_y(), a.mid_y(), a.max_y(), a.width(), a.height()],
            edges,
            "edges of {a:?}"
        );
        assert_eq!(a.contains(b), case["contains"].as_bool().unwrap(), "{a:?} contains {b:?}");
        assert_eq!(a == b, case["equal"].as_bool().unwrap(), "{a:?} == {b:?}");
        let expected = (!case["intersection"].is_null()).then(|| numbers(rect(&case["intersection"])));
        assert_eq!(a.intersection(b).map(numbers), expected, "{a:?} ∩ {b:?}");
    }
}
