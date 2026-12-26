//! (e) One entity model or several. Three stores hold things: 2139's
//! `Arena<T>`, `shuyi-ecs`'s `World` (2107) and the RTS module's columns
//! (2705, ADR-0015 §3: rows that move on a removal, a generational id
//! mapped to its row). They can share one id *type* for nothing: all three
//! here use the same `Id` (slot and generation). Listing their things is
//! the question:
//!
//! - way 1, one listing trait ([`Listed`]): each store says its things,
//!   and a tool ([`tree`]) lists any of them. One impl per store.
//! - way 2, the tools read the dump ([`outline`]): any `Serialize` state,
//!   whatever its stores, through the text every tool already reads
//!   (`state_hash`, saves through `SaveFormat`, the contract's `scene`).
//!   No line per store.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::registry::Registry;
use super::scenes_shared::{SceneStore, Scened};
use super::stand_in::{Arena, Id, World, from_u64, to_u64};

/// The RTS module's table, cut down: one column per field, dense; a
/// removal swaps the last row into the hole (ADR-0015 §3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Columns {
    /// Each row's position.
    pub pos: Vec<(i32, i32)>,
    /// Each row's health.
    pub health: Vec<u32>,
    /// Each row's id.
    pub ids: Vec<Id>,
    /// Each id's row.
    rows: Arena<usize>,
}

impl Columns {
    /// A new unit in the last row.
    pub fn spawn(&mut self, pos: (i32, i32), health: u32) -> Id {
        let id = self.rows.insert(self.ids.len());
        self.pos.push(pos);
        self.health.push(health);
        self.ids.push(id);
        id
    }

    /// Removes a unit; the last row takes its place.
    pub fn despawn(&mut self, id: Id) -> bool {
        let Some(row) = self.rows.remove(id) else {
            return false;
        };
        self.pos.swap_remove(row);
        self.health.swap_remove(row);
        self.ids.swap_remove(row);
        if let Some(&moved) = self.ids.get(row)
            && let Some(at) = self.rows.get_mut(moved)
        {
            *at = row;
        }
        true
    }
}

/// Way 1: a store that lists its things for the tools.
pub trait Listed {
    /// Each thing's id and a line about it, in id order.
    fn listed(&self) -> Vec<(u64, String)>;
}

impl<T: Serialize> Listed for Arena<T> {
    fn listed(&self) -> Vec<(u64, String)> {
        self.iter()
            .map(|(id, value)| (to_u64(id), crate::to_ron(value)))
            .collect()
    }
}

impl Listed for Scened<'_> {
    fn listed(&self) -> Vec<(u64, String)> {
        let line = |id| {
            self.write(id)
                .map(|parts| format!("{parts:?}"))
                .unwrap_or_default()
        };
        self.ids().into_iter().map(|id| (id, line(id))).collect()
    }
}

impl Listed for Columns {
    fn listed(&self) -> Vec<(u64, String)> {
        let mut rows: Vec<(u64, String)> = (0..self.ids.len())
            .map(|row| {
                (
                    to_u64(self.ids[row]),
                    format!("pos {:?}, health {}", self.pos[row], self.health[row]),
                )
            })
            .collect();
        rows.sort_by_key(|(id, _)| from_u64(*id));
        rows
    }
}

/// Way 1's tool: the editor's tree (2507) over any stores.
pub fn tree(stores: &[(&str, &dyn Listed)]) -> Vec<String> {
    let mut lines = Vec::new();
    for (name, store) in stores {
        lines.push((*name).to_owned());
        lines.extend(
            store
                .listed()
                .into_iter()
                .map(|(id, line)| format!("  {id}: {line}")),
        );
    }
    lines
}

/// Way 2's tool: the tree read from the dump, whatever the stores: each
/// field and list of the state, indented, with a list's length.
pub fn outline<T: Serialize>(state: &T) -> Vec<String> {
    let value: ron::Value = ron::from_str(&crate::to_ron(state)).unwrap_or(ron::Value::Unit);
    let mut lines = Vec::new();
    walk(&value, 0, &mut lines);
    lines
}

/// One value of the dump, and what it holds.
fn walk(value: &ron::Value, depth: usize, lines: &mut Vec<String>) {
    match value {
        ron::Value::Map(map) => {
            for (key, inner) in map.iter() {
                let mut line = " ".repeat(depth * 2);
                let _ = write!(line, "{}", crate::to_ron(key));
                if let ron::Value::Seq(items) = inner {
                    let _ = write!(line, " ({} items)", items.len());
                }
                lines.push(line);
                walk(inner, depth + 1, lines);
            }
        }
        ron::Value::Seq(items) => items.iter().for_each(|item| walk(item, depth, lines)),
        ron::Value::Option(Some(inner)) => walk(inner, depth, lines),
        _ => {}
    }
}

/// A world of all three, for the tests and for way 2: one `Serialize`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mixed {
    /// Things in an arena.
    pub doors: Arena<(i32, i32)>,
    /// Units in columns.
    pub units: Columns,
}

/// Lists a `World`'s entities through its registry (way 1 needs one).
pub fn world_tree(world: &mut World, registry: &Registry) -> Vec<String> {
    let scened = Scened { world, registry };
    tree(&[("world", &scened)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketches::scenes_ecs_only::tests as ecs;

    fn mixed() -> Mixed {
        let mut mixed = Mixed::default();
        mixed.doors.insert((1, 1));
        let a = mixed.units.spawn((0, 0), 5);
        mixed.units.spawn((1, 0), 6);
        mixed.units.spawn((2, 0), 7);
        mixed.units.despawn(a);
        mixed.units.spawn((3, 0), 8);
        mixed
    }

    #[test]
    fn the_listing_trait_lists_every_store_in_id_order() {
        let mixed = mixed();
        let lines = tree(&[("doors", &mixed.doors), ("units", &mixed.units)]);
        assert_eq!(lines[0], "doors");
        assert_eq!(lines[2], "units");
        // The reused slot 0 (generation 1) lists first, though its row is last.
        assert!(
            lines[3].starts_with(&format!("  {}: pos (3, 0)", 1_u64 << 32)),
            "{lines:?}"
        );
        let mut world = ecs::level();
        assert_eq!(world_tree(&mut world, &ecs::registry()).len(), 3);
    }

    #[test]
    fn the_dump_outlines_any_state_the_same_every_time() {
        let lines = outline(&mixed());
        assert!(
            lines.iter().any(|line| line.contains("\"units\"")),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|line| line.contains("\"ids\" (3 items)")),
            "{lines:?}"
        );
        assert_eq!(crate::raw(&outline(&mixed())), crate::raw(&lines));
    }
}
