//! Replays what scripted windows answered the Swift mover, and checks that this mover reads
//! and asks the same, in the same order.

use serde_json::Value;
use std::cell::RefCell;
use window_kit::{MovableWindow, Rect, window_mover};

fn rect(value: &Value) -> Rect {
    let n: Vec<f64> = value.as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
    Rect::new(n[0], n[1], n[2], n[3])
}

/// Answers each read with the next recorded frame.
struct Replay {
    reads: RefCell<std::vec::IntoIter<Option<Rect>>>,
    /// Reads and requests, as they happened.
    log: RefCell<Vec<String>>,
}

impl MovableWindow for Replay {
    fn frame(&self) -> Option<Rect> {
        let frame = self.reads.borrow_mut().next().expect("more reads than in Swift");
        self.log.borrow_mut().push("read".to_owned());
        frame
    }

    fn request_frame(&self, frame: Rect) {
        let numbers = [frame.origin.x, frame.origin.y, frame.size.width, frame.size.height];
        self.log.borrow_mut().push(format!("request {numbers:?}"));
    }
}

#[test]
fn windows_are_read_and_asked_as_in_swift() {
    let cases: Value = serde_json::from_str(include_str!("fixtures/mover.json")).unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 54);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let reads: Vec<Option<Rect>> =
            case["reads"].as_array().unwrap().iter().map(|read| (!read.is_null()).then(|| rect(read))).collect();
        let window = Replay { reads: RefCell::new(reads.into_iter()), log: RefCell::default() };
        window_mover::move_window(&window, rect(&case["target"]), rect(&case["bounds"]));

        let log = window.log.into_inner();
        assert_eq!(window.reads.into_inner().count(), 0, "fewer reads than in Swift: {name}");
        let requests: Vec<&String> = log.iter().filter(|entry| entry.starts_with("request")).collect();
        let expected: Vec<String> = case["requests"]
            .as_array()
            .unwrap()
            .iter()
            .map(|request| {
                let frame = rect(request);
                format!("request {:?}", [frame.origin.x, frame.origin.y, frame.size.width, frame.size.height])
            })
            .collect();
        assert_eq!(requests, expected.iter().collect::<Vec<_>>(), "{name}");
    }
}
