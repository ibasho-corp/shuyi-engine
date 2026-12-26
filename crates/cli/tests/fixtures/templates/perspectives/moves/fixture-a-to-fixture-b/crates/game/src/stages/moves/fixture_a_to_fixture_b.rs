//! The fixture move from `fixture-a` to `fixture-b`: the flow leaves `a`
//! once Confirm was pressed in it.

use shuyi::prelude::*;

use crate::Data;
use crate::stages::fixture_a::Fixture;

/// Whether the flow leaves `a`: its screen counted a Confirm.
pub fn leaves(screen: &dyn Screen<Data>, _: &Ctx<Data>) -> bool {
    screen
        .as_any()
        .and_then(|any| any.downcast_ref::<Fixture>())
        .is_some_and(|a| a.confirmed > 0)
}
