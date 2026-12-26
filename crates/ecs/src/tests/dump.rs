//! The world's dump, its load, its hash and `World: Clone` (ticket 2179).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use proptest::prelude::*;

use serde::{Deserialize, Serialize};

use super::{A, B, C, Seen, schedule, seen, touch, watch, world};
use shuyi_core::state_hash;

use crate::value::to_value;
use crate::{DumpError, Entity, LoadError, Schedule, World};

/// A small world: `alpha` on 0, `alpha` and `gamma` on 1, `beta` on 2;
/// one run of `watch` and `touch` (which spawns `alpha` on 3); then 1
/// despawned and `gamma` given to 0.
fn small() -> World {
    let mut world = world();
    let e0 = world.spawn((A(0),));
    let e1 = world.spawn((A(1), C(5)));
    world.spawn((B,));
    let mut schedule = schedule(Schedule::builder().add("watch", watch).add("touch", touch));
    schedule.run(&mut world);
    world.despawn(e1);
    world.insert(e0, C(6));
    world
}

fn dump(world: &World) -> String {
    world.dump().unwrap_or_else(|e| panic!("{e}"))
}

fn loaded(text: &str) -> World {
    let mut world = world();
    world.load(text).unwrap_or_else(|e| panic!("{e}"));
    world
}

/// The error a load of `small`'s dump, with `from` replaced by `to`,
/// gives, leaving the world it loads into as it was.
fn refusal(from: &str, to: &str) -> LoadError {
    let text = dump(&small());
    assert!(text.contains(from), "{from} isn't in {text}");
    let mut world = world();
    world.spawn((A(42),));
    let before = dump(&world);
    let Err(e) = world.load(&text.replacen(from, to, 1)) else {
        panic!("{from} → {to} loads");
    };
    assert_eq!(dump(&world), before);
    e
}

fn broken(at: &str, message: &str) -> LoadError {
    LoadError::Broken {
        at: at.into(),
        message: message.into(),
    }
}

fn shape(at: &str, message: &str) -> LoadError {
    LoadError::Shape {
        at: at.into(),
        message: message.into(),
    }
}

/// `small`'s dump.
const SMALL: &str = r#"(
    slots: [
        (generation: 0, live: true),
        (generation: 1, live: false),
        (generation: 0, live: true),
        (generation: 0, live: true),
    ],
    free: [
        1,
    ],
    tick: 4,
    last_runs: {
        "touch": 3,
        "watch": 1,
    },
    resources: {
        "seen": ([0, 1, 99, 0, 1, 100]),
    },
    entities: {
        0: {"alpha": (0), "gamma": (6)},
        2: {"beta": ()},
        3: {"alpha": (7)},
    },
    columns: {
        "alpha": [(id: 0, added: 0, changed: 0), (id: 3, added: 4, changed: 4)],
        "beta": [(id: 2, added: 0, changed: 0)],
        "gamma": [(id: 0, added: 4, changed: 4)],
    },
)
"#;

#[test]
fn a_dump_writes_the_allocator_the_ticks_the_resources_and_the_entities_parts() {
    let text = dump(&small());
    assert_eq!(text, SMALL, "{text}");
}

#[test]
fn a_world_hashes_as_pinned_on_every_target() {
    // CI's wasm job runs this too: the same world hashes alike on wasm32.
    let hash = small().hash().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(hash.to_string(), "dbc2513b388d62ce");
}

#[test]
fn a_loaded_world_visits_spawns_and_hashes_as_the_saved_one() {
    let mut saved = small();
    let mut back = loaded(&dump(&saved));
    assert_eq!(dump(&back), dump(&saved));
    assert_eq!(back.hash(), saved.hash());
    let order = |world: &World| {
        let mut order = Vec::new();
        world
            .query::<(Entity, &A), ()>()
            .for_each(|(entity, a)| order.push((entity, a.0)));
        order
    };
    assert_eq!(order(&back), order(&saved));
    assert_eq!(back.spawn((A(9),)), saved.spawn((A(9),)));
    assert_eq!(back.spawn(()), saved.spawn(()));
    assert_eq!(back.hash(), saved.hash());
}

#[test]
fn a_write_after_its_reader_saved_before_the_readers_next_run_is_changed_after_a_load() {
    let mut saved = world();
    saved.spawn((A(0),));
    saved.spawn((A(1),));
    let mut schedule = schedule(Schedule::builder().add("watch", watch).add("touch", touch));
    schedule.run(&mut saved);
    saved.resource_mut::<Seen>().0.clear();
    // `touch` wrote the 1 after `watch` ran: new to `watch` on its next run.
    let mut back = loaded(&dump(&saved));
    schedule.run(&mut saved);
    schedule.run(&mut back);
    assert_eq!(seen(&back), seen(&saved));
    assert_eq!(seen(&back)[..3], [7, 99, 1]);
}

#[test]
fn a_broken_allocator_is_refused() {
    let free = "free: [\n        1,\n    ],";
    let cases = [
        (
            "1,\n    ],",
            "1,\n        9,\n    ],",
            "/free/1",
            "slot 9 is past the last of 4",
        ),
        (
            "1,\n    ],",
            "1,\n        1,\n    ],",
            "/free/1",
            "slot 1 is listed twice",
        ),
        (
            "1,\n    ],",
            "1,\n        0,\n    ],",
            "/free/1",
            "slot 0 is live",
        ),
    ];
    for (from, to, at, message) in cases {
        let from = &free.replace("1,\n    ],", from);
        let to = &free.replace("1,\n    ],", to);
        assert_eq!(refusal(from, to), broken(at, message));
    }
    let message = "the slot is dead, but neither free nor retired at the last generation";
    assert_eq!(refusal(free, "free: [],"), broken("/slots/1", message));
}

#[test]
fn a_part_or_an_order_that_disagrees_with_the_allocator_is_refused() {
    let at = "entities: {";
    let dead = refusal(at, "entities: {\n        1: {\"beta\": ()},");
    assert_eq!(
        dead,
        broken("/entities/1", "#1.0 is listed, but it isn't live")
    );
    let stale = refusal(at, "entities: {\n        4294967297: {},");
    let message = "#1.1 is listed, but it isn't live";
    assert_eq!(stale, broken("/entities/4294967297", message));

    let message = "it lists #0.0, which holds no such part, or is listed before";
    let extra = "\"beta\": [(id: 0, added: 0, changed: 0), ";
    assert_eq!(
        refusal("\"beta\": [", extra),
        broken("/columns/beta/0", message)
    );
    let twice = "\"alpha\": [(id: 0, added: 0, changed: 0), ";
    assert_eq!(
        refusal("\"alpha\": [", twice),
        broken("/columns/alpha/1", message)
    );

    let missed = refusal("\"beta\": [(id: 2, added: 0, changed: 0)]", "\"beta\": []");
    let message = "the part is in no column's order";
    assert_eq!(missed, broken("/entities/2/beta", message));
}

#[test]
fn a_name_no_type_is_registered_under_is_refused_by_name() {
    let unregistered = |at: &str, name: &str| LoadError::Unregistered {
        at: at.into(),
        name: name.into(),
    };
    let part = refusal("\"beta\": ()", "\"delta\": ()");
    assert_eq!(part, unregistered("/entities/2/delta", "delta"));
    let resource = refusal("\"seen\":", "\"heard\":");
    assert_eq!(resource, unregistered("/resources/heard", "heard"));
    let column = refusal("\"beta\": [", "\"delta\": [");
    assert_eq!(column, unregistered("/columns/delta", "delta"));
    assert_eq!(
        part.to_string(),
        "the dump is refused at `/entities/2/delta`: no type is registered under `delta`"
    );
}

#[test]
fn a_text_that_isnt_a_dump_is_refused() {
    let missing = refusal("(\n    slots", "(\n    slot");
    assert_eq!(
        missing.to_string(),
        "the dump is refused at ``: 2:9: Unexpected field named `slot` in `Dump`, expected one of `slots`, `free`, `tick`, `last_runs`, `resources`, `entities`, or `columns` instead"
    );
    let wrong = refusal("\"beta\": ()", "\"beta\": 5");
    assert_eq!(
        wrong.to_string(),
        "the dump is refused at `/entities/2/beta`: Expected opening `(` for struct `B`"
    );
    let twice = refusal("\"beta\": ()", "\"beta\": (), \"beta\": ()");
    assert_eq!(twice, shape("/entities/2/beta", "the name is listed twice"));
    let list = refusal("2: {\"beta\": ()}", "2: [()]");
    assert_eq!(list, shape("/entities/2", "expected a map `{ }`"));
    let unread = refusal("columns: {", "columns: [");
    assert_eq!(
        unread.to_string(),
        "the dump is refused at ``: 25:16: Expected comma"
    );
    let LoadError::Shape { at, .. } = refusal("(", "[") else {
        panic!("a text that isn't RON is a shape");
    };
    assert_eq!(at, "");
    let broken = broken("/free/0", "slot 9 is live");
    assert_eq!(
        broken.to_string(),
        "the dump is refused at `/free/0`: slot 9 is live"
    );
}

#[test]
fn a_text_nested_past_rons_limit_is_refused_before_the_span_parser_reads_it() {
    // Deep enough to run the span parser, which has no limit, out of stack.
    let deep = "[".repeat(100_000);
    let mut world = world();
    let Err(LoadError::Shape { at, .. }) = world.load(&deep) else {
        panic!("a text nested past the limit loads");
    };
    assert_eq!(at, "");
}

/// A component of floats.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Floats(f32, f64);

fn floats(value: Floats) -> World {
    let mut world = world();
    world.register::<Floats>("floats");
    world.spawn((value,));
    world
}

#[test]
fn every_nan_dumps_and_hashes_as_the_one_ron_reads_back() {
    let odd = floats(Floats(
        f32::from_bits(0x7fc0_0001),
        f64::from_bits(0x7ff8_0000_0000_0001),
    ));
    let plain = floats(Floats(f32::NAN, f64::NAN));
    assert_eq!(dump(&odd), dump(&plain));
    assert_eq!(odd.hash(), plain.hash());
    let mut back = floats(Floats(0.0, 0.0));
    back.load(&dump(&odd)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back.hash(), odd.hash());
    let finite = floats(Floats(1.5, -0.25));
    assert_ne!(finite.hash(), plain.hash());
}

/// A component whose field's name is no ASCII one: `ron` writes it
/// plainly (ticket 3821).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Uni {
    café: u8,
}

/// A component that holds a map.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bag {
    items: alloc::collections::BTreeMap<u8, u8>,
}

/// A dump is the engine's own text, so a load doesn't look for a key
/// written twice in its values, as `parse_ron` does: here the last stands.
#[test]
fn a_load_doesnt_look_for_repeated_keys_in_a_component() {
    let mut saved = world();
    saved.register::<Bag>("bag");
    let items = [(1, 5), (2, 6)].into();
    let entity = saved.spawn((Bag { items },));
    let text = dump(&saved);
    assert!(text.contains("{1: 5, 2: 6}"), "{text}");
    let mut back = world();
    back.register::<Bag>("bag");
    back.load(&text.replace("{1: 5, 2: 6}", "{1: 5, 1: 6}"))
        .unwrap_or_else(|e| panic!("{e}"));
    let bag = back.get::<Bag>(entity).unwrap();
    assert_eq!(bag.items.get(&1), Some(&6));
}

#[test]
fn a_component_with_a_unicode_field_dumps_and_loads_back() {
    let mut world = world();
    world.register::<Uni>("uni");
    world.spawn((Uni { café: 1 },));
    let text = dump(&world);
    assert!(text.contains("(café: 1)"), "{text}");
    let mut back = super::world();
    back.register::<Uni>("uni");
    back.load(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(dump(&back), text);
    assert_eq!(back.hash(), world.hash());
}

#[test]
fn a_value_nested_past_rons_limit_inside_a_dump_is_refused_by_its_limit() {
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let error = refusal(
        "\"seen\": ([0, 1, 99, 0, 1, 100])",
        &format!("\"seen\": {deep}"),
    );
    let LoadError::Shape { at, message } = error else {
        panic!("a value nested past the limit is a shape");
    };
    assert_eq!(at, "");
    assert!(message.contains("recursion limit"), "{message}");
}

#[test]
fn a_world_inside_its_commands_while_a_spawn_waits_is_not_dumped() {
    let mut world = world();
    world.spawn((A(0),));
    let dump_then_spawn = |mut commands: crate::Commands| {
        commands.add(|world: &mut World| {
            let Err(e) = world.dump() else {
                panic!("a world with a held slot dumps");
            };
            assert_eq!(e.at, "/slots/1");
            assert_eq!(world.hash().err(), Some(e));
            world.resource_mut::<Seen>().0.push(1);
        });
        commands.spawn((A(5),));
    };
    let mut schedule = schedule(Schedule::builder().add("dump", dump_then_spawn));
    schedule.run(&mut world);
    assert_eq!(seen(&world), [1]);
    assert!(world.dump().is_ok());
}

#[test]
fn the_order_types_are_registered_in_changes_no_dump_and_no_hash() {
    let mut other = World::new();
    other
        .register_resource::<Seen>("seen")
        .register::<C>("gamma")
        .register::<B>("beta")
        .register::<A>("alpha");
    let saved = small();
    other.load(&dump(&saved)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(dump(&other), dump(&saved));
    assert_eq!(other.hash(), saved.hash());
}

#[test]
fn a_slot_retired_at_the_last_generation_loads_off_the_free_stack() {
    let mut world = world();
    let kept = world.spawn((A(1),));
    let gone = world.spawn((A(2),));
    world.despawn(gone);
    world.entities.set_generation(gone.index(), u32::MAX);
    let last = world.spawn((A(3),));
    assert_eq!(last.generation(), u32::MAX);
    world.despawn(last);
    let text = dump(&world);
    assert!(
        text.contains("(generation: 4294967295, live: false)"),
        "{text}"
    );
    assert!(text.contains("free: [],"), "{text}");
    let mut back = loaded(&text);
    assert_eq!(dump(&back), text);
    // The next spawn takes a new slot, in both.
    assert_eq!(back.spawn(()), world.spawn(()));
    assert!(back.is_live(kept));
}

/// A component whose `Serialize` refuses.
#[derive(Debug, Clone, Deserialize)]
struct Refuses;

impl Serialize for Refuses {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("it refuses"))
    }
}

#[test]
fn a_value_that_refuses_to_serialize_fails_the_dump_and_the_hash_naming_it() {
    let mut world = world();
    world
        .register::<Refuses>("no/way")
        .register_resource::<Refuses>("nope");
    world.spawn((A(0), Refuses));
    let error = |at: &str| DumpError {
        at: at.into(),
        message: "it refuses".into(),
    };
    assert_eq!(world.dump(), Err(error("/entities/0/no~1way")));
    assert_eq!(world.hash(), Err(error("/entities/0/no~1way")));
    world.insert_resource(Refuses);
    assert_eq!(world.hash(), Err(error("/resources/nope")));
    assert_eq!(
        error("/resources/nope").to_string(),
        "the world can't be dumped at `/resources/nope`: it refuses"
    );
}

/// Every kind of value serde has, but the 128-bit integers.
#[derive(Serialize)]
struct Every {
    flags: (bool, char, String, Option<u8>, Option<i8>, ()),
    signed: (i8, i16, i32, i64),
    unsigned: (u8, u16, u32, u64),
    floats: (f32, f64),
    #[serde(serialize_with = "bytes")]
    bytes: Vec<u8>,
    unit: Unit,
    newtype: Newtype,
    tuple: Pair,
    kinds: Vec<Kind>,
    map: alloc::collections::BTreeMap<String, Pair>,
    #[serde(skip)]
    skipped: u8,
}

#[derive(Serialize)]
struct Unit;
#[derive(Serialize)]
struct Newtype(i32);
#[derive(Serialize)]
struct Pair(u8, i8);
#[derive(Serialize)]
enum Kind {
    Plain,
    Wrapped(u16),
    Two(u8, u8),
    Named { at: i16 },
}

/// `Vec<u8>` as serde's bytes.
fn bytes<S: serde::Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_bytes(v)
}

fn every() -> Every {
    Every {
        flags: (true, 'x', "a \"b\"".into(), None, Some(-3), ()),
        signed: (-1, -300, -70_000, i64::MIN),
        unsigned: (1, 300, 70_000, u64::MAX),
        floats: (1.5, -0.25),
        bytes: alloc::vec![0, 255],
        unit: Unit,
        newtype: Newtype(-9),
        tuple: Pair(2, -2),
        kinds: alloc::vec![
            Kind::Plain,
            Kind::Wrapped(7),
            Kind::Two(1, 2),
            Kind::Named { at: -5 }
        ],
        map: [("k".into(), Pair(4, 5))].into(),
        skipped: 0,
    }
}

/// `value`'s RON.
fn ron<T: Serialize + ?Sized>(value: &T) -> String {
    let config = shuyi_assets::ron::pretty_config();
    shuyi_assets::ron::to_string_pretty(value, config).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_values_serde_form_writes_and_hashes_as_the_value_itself() {
    let value = every();
    assert_eq!(value.skipped, 0);
    let form = to_value(&value).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ron(&form), ron(&value));
    assert_eq!(state_hash(&form), state_hash(&value));
    let wide = (i128::MIN, u128::MAX);
    let form = to_value(&wide).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(state_hash(&form), state_hash(&wide));
}

// Random worlds.

/// One thing done to a world.
#[derive(Debug, Clone)]
enum Op {
    Spawn(u32),
    Despawn(u16),
    InsertC(u16, u32),
    RemoveA(u16),
    Write(u16),
    Run,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        any::<u32>().prop_map(Op::Spawn),
        any::<u16>().prop_map(Op::Despawn),
        (any::<u16>(), any::<u32>()).prop_map(|(n, c)| Op::InsertC(n, c)),
        any::<u16>().prop_map(Op::RemoveA),
        any::<u16>().prop_map(Op::Write),
        Just(Op::Run),
    ]
}

/// `ops` done to `world`, the `n`th entity of an op the `n`th live one
/// (wrapping).
fn apply(world: &mut World, schedule: &mut Schedule, ops: &[Op]) {
    let nth = |world: &World, n: u16| {
        let live: Vec<Entity> = world.entities().collect();
        (!live.is_empty()).then(|| live[usize::from(n) % live.len()])
    };
    for op in ops {
        match *op {
            Op::Spawn(a) => {
                world.spawn((A(a),));
            }
            Op::Despawn(n) => {
                nth(world, n).map(|it| world.despawn(it));
            }
            Op::InsertC(n, c) => {
                nth(world, n).map(|it| world.insert(it, C(c)));
            }
            Op::RemoveA(n) => {
                nth(world, n).map(|it| world.remove::<A>(it));
            }
            Op::Write(n) => {
                if let Some(mut a) = nth(world, n).and_then(|it| world.get_mut::<A>(it)) {
                    a.0 = a.0.wrapping_add(1);
                }
            }
            Op::Run => schedule.run(world),
        }
    }
}

fn watched() -> Schedule {
    schedule(Schedule::builder().add("watch", watch).add("touch", touch))
}

proptest! {
    #[test]
    fn a_dump_loads_back_to_an_equal_world_that_goes_on_alike(
        ops in prop::collection::vec(op(), 0..60),
        more in prop::collection::vec(op(), 0..20),
    ) {
        let mut saved = world();
        apply(&mut saved, &mut watched(), &ops);
        let mut back = loaded(&dump(&saved));
        prop_assert_eq!(dump(&back), dump(&saved));
        prop_assert_eq!(back.hash(), saved.hash());
        apply(&mut saved, &mut watched(), &more);
        apply(&mut back, &mut watched(), &more);
        prop_assert_eq!(dump(&back), dump(&saved));
    }

    #[test]
    fn two_runs_of_one_list_hash_alike(ops in prop::collection::vec(op(), 0..60)) {
        let [mut first, mut second] = [world(), world()];
        apply(&mut first, &mut watched(), &ops);
        apply(&mut second, &mut watched(), &ops);
        prop_assert_eq!(first.hash(), second.hash());
    }

    #[test]
    fn a_clone_of_a_random_world_dumps_as_it(ops in prop::collection::vec(op(), 0..60)) {
        let mut world = world();
        apply(&mut world, &mut watched(), &ops);
        prop_assert_eq!(dump(&world.clone()), dump(&world));
    }
}
