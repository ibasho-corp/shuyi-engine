//! The world's dump: its whole state as RON text, read back by
//! [`World::load`], and hashed by [`World::hash`] (ADR-0189 §3).
//!
//! ```ron
//! (
//!     slots: [
//!         (generation: 0, live: true),
//!         (generation: 1, live: false),
//!     ],
//!     free: [
//!         1,
//!     ],
//!     tick: 3,
//!     last_runs: {
//!         "count": 2,
//!     },
//!     resources: {
//!         "arrivals": (1),
//!     },
//!     entities: {
//!         0: {"pos": (x: 1, y: 2)},
//!     },
//!     columns: {
//!         "pos": [(id: 0, added: 1, changed: 2)],
//!     },
//! )
//! ```
//!
//! Two levels are written a line an item; deeper values are written on
//! their item's line, so each entity is one line.
//!
//! - `slots`: the allocator, one per index ever handed out, in index
//!   order: its generation and whether an entity holds it. A world with a
//!   slot held for a deferred spawn (inside a schedule's commands) isn't
//!   dumped: the spawn's bundle is in no dump.
//! - `free`: the free stack, the next to reuse last.
//! - `tick`, `last_runs`: the change tick, and each system's last run by
//!   its name.
//! - `resources`: each registered resource that holds a value, by its
//!   name, in name order.
//! - `entities`: each live entity by id (the `u64` an [`Entity`] saves
//!   as), in index order, with its parts by name in name order. A
//!   part's value sits under its name: `/entities/12/pos/x` as a JSON
//!   Pointer.
//! - `columns`: each registered component's dense order, its entities by
//!   id with their `added` and `changed` ticks, so a loaded world visits,
//!   spawns and hashes as the saved one would.
//!
//! A value is written through its own serde derive, so a part reads as its
//! type does in any RON file. Names go in name order, so the order types
//! are registered in changes no dump and no hash.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use core::ops::Range;

use serde::de::IgnoredAny;
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use shuyi_assets::ron_text::{self, Delim, Node};
use shuyi_core::StateHash;

use crate::column::{AnyColumn, Place};
use crate::entity::{Entities, Entity};
use crate::value::{Value, ValueError};
use crate::world::World;

/// Why [`World::dump`] or [`World::hash`] failed: a value's own
/// `Serialize` refused, or RON couldn't write it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DumpError {
    /// The value's JSON Pointer in the dump (`/entities/12/pos`), or `""`
    /// for the whole text.
    pub at: String,
    /// What was wrong.
    pub message: String,
}

impl fmt::Display for DumpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the world can't be dumped at `{}`: {}",
            self.at, self.message
        )
    }
}

impl core::error::Error for DumpError {}

/// Why [`World::load`] refused a dump. Each names where, as a JSON Pointer
/// into the dump (`/free/2`, `/entities/12/pos`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadError {
    /// The text isn't a dump: not RON, a field missing or of the wrong
    /// shape, a name listed twice, or a value that doesn't read as its type.
    #[non_exhaustive]
    Shape {
        /// Where.
        at: String,
        /// What is wrong.
        message: String,
    },
    /// A name no component or resource type is registered under.
    #[non_exhaustive]
    Unregistered {
        /// Where.
        at: String,
        /// The name.
        name: String,
    },
    /// The allocator, the entities and the columns' orders disagree: a
    /// free index out of range, listed twice or live, a dead slot neither
    /// free nor retired, a part on a dead entity, or a column order that
    /// lists an entity without the part, or misses one.
    #[non_exhaustive]
    Broken {
        /// Where.
        at: String,
        /// What is wrong.
        message: String,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape { at, message } | Self::Broken { at, message } => {
                write!(f, "the dump is refused at `{at}`: {message}")
            }
            Self::Unregistered { at, name } => write!(
                f,
                "the dump is refused at `{at}`: no type is registered under `{name}`"
            ),
        }
    }
}

impl core::error::Error for LoadError {}

/// One slot of the allocator, as the dump writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SlotForm {
    generation: u32,
    live: bool,
}

/// One place of a column's dense order, as the dump writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceForm {
    id: Entity,
    added: u32,
    changed: u32,
}

/// Pairs written as a map, in their order.
struct Entries<K, V>(Vec<(K, V)>);

impl<K: Serialize, V: Serialize> Serialize for Entries<K, V> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        self.0
            .iter()
            .try_for_each(|(k, v)| map.serialize_entry(k, v))?;
        map.end()
    }
}

/// The dump's serde form: what [`World::dump`] writes and [`World::hash`]
/// hashes.
#[derive(Serialize)]
struct Form<'w> {
    slots: Vec<SlotForm>,
    free: &'w [u32],
    tick: u32,
    last_runs: &'w BTreeMap<String, u32>,
    resources: Entries<&'static str, Value>,
    entities: Entries<Entity, Entries<&'static str, Value>>,
    columns: Entries<&'static str, Vec<PlaceForm>>,
}

/// The dump's fields read whole by the load; the others are read piece by
/// piece, by their spans.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dump {
    slots: Vec<SlotForm>,
    free: Vec<u32>,
    tick: u32,
    last_runs: BTreeMap<String, u32>,
    #[serde(rename = "resources")]
    _resources: IgnoredAny,
    #[serde(rename = "entities")]
    _entities: IgnoredAny,
    #[serde(rename = "columns")]
    _columns: IgnoredAny,
}

/// Where one part goes: its column, its place in the column's order with
/// its ticks, its pointer and its text's span.
type Planned = (usize, Place, String, Range<usize>);

/// `segment` escaped for a JSON Pointer: `~` as `~0`, `/` as `~1`.
fn escape(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
}

fn failed(at: String) -> impl FnOnce(ValueError) -> DumpError {
    move |e| DumpError {
        at,
        message: e.to_string(),
    }
}

impl World {
    /// The world's state as RON text, its lines ended by `\n` on every
    /// system: the allocator, the change ticks, the resources and the
    /// entities with their parts, each part by the name its type is
    /// registered under (the crate's README shows the layout).
    /// [`World::load`] reads it back.
    ///
    /// ```
    /// use serde::{Deserialize, Serialize};
    /// use shuyi_ecs::World;
    ///
    /// #[derive(Clone, Serialize, Deserialize)]
    /// struct Pos {
    ///     x: i32,
    /// }
    ///
    /// let mut world = World::new();
    /// world.register::<Pos>("pos");
    /// world.spawn((Pos { x: 3 },));
    /// let text = world.dump()?;
    /// assert!(text.contains("0: {\"pos\": (x: 3)},\n"));
    ///
    /// let mut back = World::new();
    /// back.register::<Pos>("pos");
    /// back.load(&text)?;
    /// assert_eq!(back.dump()?, text);
    /// assert_eq!(back.hash()?, world.hash()?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// When a value's own `Serialize` refuses, or RON can't write it; or
    /// inside a schedule's commands, while a deferred spawn waits.
    ///
    /// # Panics
    ///
    /// When a query of `&mut T` or a [`ResMut`](crate::ResMut) is held.
    pub fn dump(&self) -> Result<String, DumpError> {
        let config = shuyi_assets::ron::pretty_config().depth_limit(2);
        let text = shuyi_assets::ron::to_string_pretty(&self.form()?, config);
        text.map(|text| text + "\n").map_err(|e| DumpError {
            at: String::new(),
            message: e.to_string(),
        })
    }

    /// The hash of the world's state: `shuyi_core::state_hash` of its
    /// dump's serde form, so every registered component and resource is
    /// in it, with its change ticks. Two worlds that dump alike hash alike.
    ///
    /// # Errors
    ///
    /// When a value's own `Serialize` refuses; or inside a schedule's
    /// commands, while a deferred spawn waits.
    ///
    /// # Panics
    ///
    /// When a query of `&mut T` or a [`ResMut`](crate::ResMut) is held.
    pub fn hash(&self) -> Result<StateHash, DumpError> {
        shuyi_core::state_hash(&self.form()?).map_err(|e| DumpError {
            at: String::new(),
            message: e.0,
        })
    }

    fn form(&self) -> Result<Form<'_>, DumpError> {
        if let Some(index) = self.entities.held() {
            return Err(DumpError {
                at: format!("/slots/{index}"),
                message: "the slot is held for a deferred spawn that hasn't run: dump between \
                          a schedule's runs, not inside its commands"
                    .into(),
            });
        }
        // By name, not by registration order, so two worlds that register
        // the same types in another order dump and hash alike.
        let mut by_name: Vec<_> = self.resources.iter().collect();
        by_name.sort_by_key(|resource| resource.name);
        let mut resources = Vec::new();
        for resource in by_name {
            let at = format!("/resources/{}", escape(resource.name));
            if let Some(value) = resource.slot.save() {
                resources.push((resource.name, value.map_err(failed(at))?));
            }
        }
        let mut columns: Vec<_> = self.columns.iter().collect();
        columns.sort_by_key(|registered| registered.name);
        let mut entities = Vec::new();
        for entity in self.entities.live() {
            let mut parts = Vec::new();
            for registered in &columns {
                if let Some(value) = registered.column.save(entity) {
                    let at = format!("/entities/{}/{}", entity.to_bits(), escape(registered.name));
                    parts.push((registered.name, value.map_err(failed(at))?));
                }
            }
            entities.push((entity, Entries(parts)));
        }
        let columns = columns.into_iter().map(|registered| {
            let order = registered.column.order().into_iter();
            let order = order.map(|(id, added, changed)| PlaceForm { id, added, changed });
            (registered.name, order.collect())
        });
        Ok(Form {
            slots: self
                .entities
                .slots()
                .map(|(generation, live)| SlotForm { generation, live })
                .collect(),
            free: self.entities.free_stack(),
            tick: self.tick,
            last_runs: &self.last_runs,
            resources: Entries(resources),
            entities: Entries(entities),
            columns: Entries(columns.collect()),
        })
    }

    /// Reads `text`, a [`World::dump`], into this world, whose component
    /// and resource types are registered under the names the dump gives
    /// them. Its entities, resources' values and change ticks become the
    /// dump's; on an error the world is left as it was.
    ///
    /// The dump is checked as it is read: the allocator (each free index
    /// below the slots' count, listed once and not live; every dead slot
    /// free, or retired at the last generation), each part on a live
    /// entity, and each column's order listing exactly the entities with
    /// that part. So a loaded world never holds two entities on one id.
    /// A text nested deeper than RON's limit of 128 is refused before it is
    /// read further.
    ///
    /// An [`Entity`] kept from before the load names the dump's entity at
    /// its id, if one is live there: a load is a jump to the dump's state,
    /// its allocator included, so a host drops or maps the ids it held.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] naming where the dump is wrong, and how.
    pub fn load(&mut self, text: &str) -> Result<(), LoadError> {
        // RON's own read first: it refuses a value nested past its limit of
        // 128, so the span parser after it, which has no limit, never meets
        // one deep enough to run out of stack.
        let head: Dump = read(text, "")?;
        let root = ron_text::parse(text).map_err(|e| shape("", &e.to_string()))?;
        let entities = Entities::from_parts(
            head.slots.iter().map(|slot| (slot.generation, slot.live)),
            head.free,
        )
        .map_err(|(at, message)| LoadError::Broken { at, message })?;
        let plan = self.plan_columns(text, &root, &entities)?;
        let resources = self.load_resources(text, &root)?;
        let columns = self.load_columns(text, plan)?;
        // Every part swapped in first, the old values dropped last: a value
        // whose drop panics leaves the world loaded whole, never half.
        self.entities = entities;
        let old_columns: Vec<_> = (self.columns.iter_mut().zip(columns))
            .map(|(registered, column)| core::mem::replace(&mut registered.column, column))
            .collect();
        let old_resources: Vec<_> = (self.resources.iter_mut().zip(resources))
            .map(|(resource, slot)| core::mem::replace(&mut resource.slot, slot))
            .collect();
        self.tick = head.tick;
        self.last_runs = head.last_runs;
        drop(old_columns);
        drop(old_resources);
        Ok(())
    }

    fn load_resources(
        &self,
        text: &str,
        root: &Node,
    ) -> Result<Vec<Box<dyn crate::resource::AnyResource>>, LoadError> {
        let mut slots: Vec<_> = self.resources.iter().map(|r| r.slot.empty()).collect();
        let names: Vec<_> = self.resources.iter().map(|r| r.name).collect();
        for (place, at, node) in entries(text, root.field("resources"), "/resources", &names)? {
            let value = &text[node.span()];
            slots[place] = self.resources[place]
                .slot
                .load(value)
                .map_err(|message| shape(&at, &message))?;
        }
        Ok(slots)
    }

    /// Where each part goes: its column, its place in the column's order
    /// with its ticks, its pointer and its text's span, in the orders'
    /// order. Every check of the entities and the orders is here, so no
    /// value is built from a dump that is refused for its shape.
    fn plan_columns(
        &self,
        text: &str,
        root: &Node,
        entities: &Entities,
    ) -> Result<Vec<Planned>, LoadError> {
        let names: Vec<_> = self
            .columns
            .iter()
            .map(|registered| registered.name)
            .collect();
        // Each part's text, by its column and its entity.
        let mut parts = BTreeMap::new();
        let mut ids = BTreeSet::new();
        for item in map(root.field("entities"), "/entities")? {
            let key = item.key().map_or("", |key| &text[key]);
            let at = format!("/entities/{}", escape(key));
            let entity = Entity::from_bits(read(key, &at)?);
            if !entities.is_live(entity) {
                let message = format!("{entity:?} is listed, but it isn't live");
                return Err(LoadError::Broken { at, message });
            }
            if !ids.insert(entity) {
                return Err(shape(&at, "the entity is listed twice"));
            }
            for (column, at, node) in entries(text, Some(item.value()), &at, &names)? {
                parts.insert((column, entity), (at, node.span()));
            }
        }
        let mut plan = Vec::new();
        for (column, at, node) in entries(text, root.field("columns"), "/columns", &names)? {
            let order: Vec<PlaceForm> = read(&text[node.span()], &at)?;
            for (n, place) in order.into_iter().enumerate() {
                let Some((part, span)) = parts.remove(&(column, place.id)) else {
                    let message = format!(
                        "it lists {:?}, which holds no such part, or is listed before",
                        place.id
                    );
                    return Err(LoadError::Broken {
                        at: format!("{at}/{n}"),
                        message,
                    });
                };
                plan.push((column, (place.id, place.added, place.changed), part, span));
            }
        }
        if let Some((part, _)) = parts.into_values().next() {
            let message = "the part is in no column's order";
            return Err(LoadError::Broken {
                at: part,
                message: message.into(),
            });
        }
        Ok(plan)
    }

    /// The columns `plan` fills, each value read as its type.
    fn load_columns(
        &self,
        text: &str,
        plan: Vec<Planned>,
    ) -> Result<Vec<Box<dyn AnyColumn>>, LoadError> {
        let mut columns: Vec<_> = self.columns.iter().map(|r| r.column.empty()).collect();
        for (column, place, part, span) in plan {
            columns[column]
                .load(place, &text[span])
                .map_err(|message| shape(&part, &message))?;
        }
        Ok(columns)
    }
}

fn shape(at: &str, message: &str) -> LoadError {
    LoadError::Shape {
        at: at.into(),
        message: message.into(),
    }
}

/// `text` read as RON of type `T`; a [`LoadError::Shape`] at `at` if it
/// doesn't read.
fn read<T: serde::de::DeserializeOwned>(text: &str, at: &str) -> Result<T, LoadError> {
    shuyi_assets::ron::parse_ron_value(at, text).map_err(|e| {
        let line = e.line.map_or(String::new(), |line| format!("{line}:"));
        let column = e
            .column
            .map_or(String::new(), |column| format!("{column}: "));
        shape(at, &format!("{line}{column}{}", e.message))
    })
}

/// The entries of `node`, a map at `at`.
fn map<'n>(node: Option<&'n Node>, at: &str) -> Result<&'n [ron_text::Item], LoadError> {
    match node {
        Some(node) if node.delim() == Some(Delim::Brace) => Ok(node.items()),
        _ => Err(shape(at, "expected a map `{ }`")),
    }
}

/// The entries of `node`, a map at `at` keyed by a string each: each one's
/// place among `names`, its pointer and its value. A key that is no string,
/// that `names` lacks or that comes twice is an error.
fn entries<'n>(
    text: &str,
    node: Option<&'n Node>,
    at: &str,
    names: &[&'static str],
) -> Result<Vec<(usize, String, &'n Node)>, LoadError> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for item in map(node, at)? {
        let key = item.key().map_or("", |key| &text[key]);
        let name: String = read(key, &format!("{at}/{}", escape(key)))?;
        let here = format!("{at}/{}", escape(&name));
        let Some(place) = names.iter().position(|&known| known == name) else {
            return Err(LoadError::Unregistered { at: here, name });
        };
        if !seen.insert(place) {
            return Err(shape(&here, "the name is listed twice"));
        }
        found.push((place, here, item.value()));
    }
    Ok(found)
}
