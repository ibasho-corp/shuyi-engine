//! The steps of the fixture move from `fixture-a` to `fixture-b`: Confirm
//! in `a`.

use game::Data;
use game::stages::Action;
use shuyi::prelude::test::Harness;

/// Crosses the move from `a`, which is open.
pub fn cross(h: &mut Harness<Data>) {
    h.act(Action::Confirm);
}
