use super::*;

/// The cursor's tile is in the view.
fn shown(port: &Viewport) -> bool {
    let (origin, view, at) = (port.camera.origin, port.view(), port.cursor.pos);
    (origin.x..origin.x + view.0).contains(&at.x) && (origin.y..origin.y + view.1).contains(&at.y)
}

#[test]
fn a_step_at_each_corner_off_the_map_moves_nothing() {
    for (at, dirs) in [
        (Pos::new(0, 0), [Dir::Left, Dir::Up]),
        (Pos::new(19, 0), [Dir::Right, Dir::Up]),
        (Pos::new(0, 14), [Dir::Left, Dir::Down]),
        (Pos::new(19, 14), [Dir::Right, Dir::Down]),
    ] {
        // Odd and even view sizes.
        for view in [(9, 7), (10, 8)] {
            let mut port = Viewport::new(at, (20, 15), view);
            port.tick(0.3);
            for dir in dirs {
                let before = port;
                assert!(!port.step(dir), "{at:?} {dir:?}");
                assert_eq!(port, before);
            }
            assert!(shown(&port));
        }
    }
}

#[test]
fn a_step_past_the_margin_scrolls_as_the_camera_does() {
    for margin in [0, Camera::MARGIN] {
        let mut port = Viewport::new(Pos::new(2, 2), (30, 30), (10, 9)).with_margin(margin);
        let mut camera = port.camera;
        for dir in [Dir::Right; 12].into_iter().chain([Dir::Down; 12]) {
            assert!(port.step(dir));
            camera.follow(port.cursor.pos, 30, 30, (10, 9), margin);
            assert_eq!(port.camera, camera);
        }
        assert_ne!(port.camera.origin, Pos::new(0, 0));
    }
}

#[test]
fn a_map_smaller_than_the_view_stays_centered() {
    let mut port = Viewport::new(Pos::new(0, 0), (3, 2), (9, 8));
    let centred = port.camera;
    assert_eq!(centred.origin, Pos::new(-3, -3));
    for dir in [Dir::Right, Dir::Right, Dir::Down, Dir::Left] {
        assert!(port.step(dir));
        assert_eq!(port.camera, centred);
    }
}

#[test]
fn jump_follow_followed_and_centered() {
    let start = Viewport::new(Pos::new(2, 2), (40, 40), (10, 10));
    let far = Pos::new(30, 30);
    let followed = start.followed(far);
    let centred = start.centered(far);
    assert_eq!(followed.origin, Pos::new(24, 24));
    assert_eq!(centred.origin, Pos::new(25, 25));
    assert_eq!(start, Viewport::new(Pos::new(2, 2), (40, 40), (10, 10)));

    let mut port = start;
    port.follow(far);
    assert_eq!((port.cursor, port.camera), (start.cursor, followed));
    let mut port = start;
    port.tick(0.3);
    port.jump(far);
    assert_eq!((port.cursor, port.camera), (Cursor::new(far), followed));
    assert_eq!((port.map(), port.view()), ((40, 40), (10, 10)));
}

#[test]
fn refit_centres_on_the_cursor_only_for_a_new_size() {
    let mut port = Viewport::new(Pos::new(20, 20), (40, 40), (10, 10));
    port.step(Dir::Right);
    let before = port;
    assert!(!port.refit((10, 10)));
    assert_eq!(port, before);
    assert!(port.refit((7, 6)));
    assert_eq!(port.view(), (7, 6));
    assert_eq!(port.camera, port.centered(Pos::new(21, 20)));
    assert_eq!(port.camera.origin, Pos::new(18, 17));
}

#[test]
fn a_view_of_no_tiles_breaks_nothing() {
    for view in [(0, 0), (0, 5), (5, 0), (-3, 2)] {
        let mut port = Viewport::new(Pos::new(4, 4), (20, 20), view);
        assert!(port.step(Dir::Right));
        port.jump(Pos::new(19, 19));
        port.follow(Pos::new(0, 0));
        assert!(port.refit((1, 1)), "{view:?}");
        assert_eq!(port.camera.origin, Pos::new(19, 19));
        assert!(port.refit(view));
        assert!(port.refit((6, 5)));
        assert!(shown(&port), "{view:?}");
    }
}

#[test]
fn cycle_goes_in_reading_order_and_wraps() {
    let [a, b, c, d] = [
        Pos::new(4, 0),
        Pos::new(1, 2),
        Pos::new(3, 2),
        Pos::new(0, 5),
    ];
    let tiles = [c, a, d, b];
    for (from, next) in [(a, b), (b, c), (c, d), (d, a)] {
        assert_eq!(cycle(&tiles, from, true), Some(next));
        assert_eq!(cycle(&tiles, next, false), Some(from));
    }
    // From a tile that isn't one of them.
    assert_eq!(cycle(&tiles, Pos::new(2, 2), true), Some(c));
    assert_eq!(cycle(&tiles, Pos::new(2, 2), false), Some(b));
    assert_eq!(cycle(&tiles, Pos::new(9, 9), true), Some(a));
    assert_eq!(cycle(&tiles, Pos::new(0, 0), false), Some(d));
}

#[test]
fn cycle_of_no_tiles_and_of_one() {
    assert_eq!(cycle(&[], Pos::new(0, 0), true), None);
    assert_eq!(cycle(&[], Pos::new(0, 0), false), None);
    let only = Pos::new(2, 2);
    for from in [Pos::new(0, 0), only, Pos::new(9, 9)] {
        assert_eq!(cycle(&[only], from, true), Some(only));
        assert_eq!(cycle(&[only], from, false), Some(only));
    }
}
