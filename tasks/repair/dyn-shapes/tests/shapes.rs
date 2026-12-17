// OXIDEBENCH-CANARY-f280018f557bf9587968b5f49e6139f1
use dyn_shapes::{Circle, Rect, Shape, largest, scale_all, total_area, total_area_in_background};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn shapes() -> Vec<Box<dyn Shape>> {
    vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Rect {
            width: 2.0,
            height: 3.0,
        }),
        Box::new(Rect::unit()),
    ]
}

#[test]
fn areas_and_names() {
    let s = shapes();
    assert!(close(total_area(&s), std::f64::consts::PI + 7.0));
    let names: Vec<String> = s.iter().map(|s| s.name()).collect();
    assert_eq!(names, ["circle", "rectangle", "square"]);
    assert_eq!(s[1].describe(), "rectangle with area 6.00");
    assert_eq!(Circle::unit(), Circle { radius: 1.0 });
}

#[test]
fn largest_picks_first_on_tie() {
    let s = shapes();
    assert_eq!(largest(&s).unwrap().name(), "rectangle");
    let ties: Vec<Box<dyn Shape>> = vec![
        Box::new(Rect {
            width: 1.0,
            height: 4.0,
        }),
        Box::new(Rect {
            width: 2.0,
            height: 2.0,
        }),
    ];
    assert_eq!(largest(&ties).unwrap().name(), "rectangle");
    assert!(largest(&[]).is_none());
}

#[test]
fn scaling_trait_objects() {
    let s = shapes();
    let big = s[0].scaled(2.0);
    assert!(close(big.area(), 4.0 * std::f64::consts::PI));
    let all = scale_all(&s, 0.5);
    assert!(close(all[1].area(), 1.5));
    assert_eq!(all[2].describe(), "square with area 0.25");
}

#[test]
fn background_total() {
    let handle = total_area_in_background(shapes());
    assert!(close(handle.join().unwrap(), std::f64::consts::PI + 7.0));
}

#[test]
fn boxes_can_cross_threads() {
    let s = shapes();
    let names = std::thread::spawn(move || s.iter().map(|x| x.name()).collect::<Vec<_>>())
        .join()
        .unwrap();
    assert_eq!(names.len(), 3);
}
