//! The list's own errors, the load, its steps and the property over any
//! acyclic list. The reload's tests are in `reload_tests`.

use proptest::prelude::*;

use super::*;
use crate::bundle::Layer;
use crate::error::messages;

#[cfg(feature = "std")]
mod reload_tests;

/// A farm: its items, the shops that sell them, and the festivals held at
/// its shops on the days of its calendar. Each is a list of words.
#[derive(Debug, PartialEq)]
struct Items(Vec<String>);
#[derive(Debug, PartialEq)]
struct Shops(Vec<String>);
#[derive(Debug, PartialEq)]
struct Calendar(Vec<String>);
#[derive(Debug, PartialEq)]
struct Festivals(Vec<String>);

type Words = Result<Vec<String>, Vec<ContentError>>;

/// The words of `file`, each in `known` if it is given.
fn words(bundle: &Bundle, file: &str, known: Option<&[String]>) -> Words {
    let (shown, text) = bundle.source(file).map_err(|e| vec![e])?;
    let words: Vec<String> = text.split_whitespace().map(ToOwned::to_owned).collect();
    let unknown = |word: &&String| match known {
        Some(known) => !known.contains(word),
        None => word.contains('?'),
    };
    let errors: Vec<_> = words
        .iter()
        .filter(unknown)
        .map(|word| ContentError::new(&shown, format!("bad word {word}")))
        .collect();
    crate::error::all_ok(words, errors)
}

fn items(bundle: &Bundle) -> Result<Items, Vec<ContentError>> {
    words(bundle, "items", None).map(Items)
}

fn shops(bundle: &Bundle, items: &Items) -> Result<Shops, Vec<ContentError>> {
    words(bundle, "shops", Some(&items.0)).map(Shops)
}

fn calendar(bundle: &Bundle) -> Result<Calendar, Vec<ContentError>> {
    words(bundle, "calendar", None).map(Calendar)
}

fn festivals(
    bundle: &Bundle,
    shops: &Shops,
    calendar: &Calendar,
) -> Result<Festivals, Vec<ContentError>> {
    let known = [shops.0.as_slice(), calendar.0.as_slice()].concat();
    words(bundle, "festivals", Some(&known)).map(Festivals)
}

/// An item no shop sells is an error when it is `gold`, else a warning.
fn all_sold(items: &Items, shops: &Shops) -> Vec<ContentError> {
    let unsold = items.0.iter().filter(|item| !shops.0.contains(item));
    unsold
        .map(|item| {
            let error = ContentError::new("files/items", format!("{item} is never sold"));
            if item == "gold" {
                error
            } else {
                error.as_warning()
            }
        })
        .collect()
}

/// The farm's loader, its list written backwards.
fn farm() -> ContentLoader {
    ContentParts::new()
        .check(all_sold)
        .part(festivals)
        .part(calendar)
        .part(shops)
        .part(items)
        .build()
        .unwrap()
}

/// A bundle of the farm's `files`.
fn files(files: &[(&str, &str)]) -> Bundle {
    let files = files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()));
    Bundle::new(vec![
        Layer::owned("files".to_owned(), files.collect()).unwrap(),
    ])
}

const GOOD: [(&str, &str); 4] = [
    ("items", "egg fig"),
    ("shops", "egg fig"),
    ("calendar", "spring"),
    ("festivals", "egg spring"),
];

/// `GOOD` with `path` holding `text`.
fn good_but(path: &str, text: &str) -> Bundle {
    files(&GOOD.map(|(at, old)| (at, if at == path { text } else { old })))
}

/// What `plan` makes of `bundle` a step at a time, with each step's count.
fn stepped(
    plan: &ContentLoader,
    bundle: &Bundle,
) -> (Result<Loaded, LoadProblems>, Vec<(u32, u32)>) {
    let mut load = plan.start(bundle);
    let mut counts = Vec::new();
    for _ in 0..100 {
        match load.step() {
            ContentStep::Of { done, of } => counts.push((done, of)),
            ContentStep::Done(loaded) => return (loaded, counts),
        }
    }
    panic!("the load goes on: {load:?}");
}

#[test]
fn parts_load_after_those_they_read_whatever_the_list_s_order() {
    let loaded = farm().load(&files(&GOOD)).unwrap();
    assert_eq!(loaded.get::<Items>().0, ["egg", "fig"]);
    assert_eq!(loaded.get::<Shops>().0, ["egg", "fig"]);
    assert_eq!(loaded.get::<Festivals>().0, ["egg", "spring"]);
    assert_eq!(loaded.find::<String>(), None);
    assert_eq!(loaded.warnings().count(), 0);
}

#[test]
#[should_panic(expected = "the list has no part")]
fn a_type_the_list_lacks_is_no_part() {
    let _ = farm().load(&files(&GOOD)).unwrap().get::<u8>();
}

#[test]
fn a_broken_file_gives_its_own_problems_and_skips_what_reads_it() {
    let problems = farm().load(&good_but("items", "egg f?g ?")).unwrap_err();
    assert_eq!(
        messages(&problems.errors),
        ["files/items: bad word f?g", "files/items: bad word ?"]
    );
    // In the list's order: the check is named by its function.
    let name = |what: &str| format!("{}::{what}", module_path!());
    assert_eq!(
        problems.skipped,
        [name("all_sold"), name("Festivals"), name("Shops")]
    );
    let shown = problems.to_string();
    assert!(
        shown.starts_with("2 content errors:\n  files/items: bad word f?g\n"),
        "{shown}"
    );
    assert!(shown.contains("\nnot checked yet: "), "{shown}");
    assert_eq!(Vec::from(problems.clone()), problems.errors);
}

#[test]
fn files_broken_apart_are_told_together_in_the_list_s_order() {
    let broken = files(&[("items", "?"), ("calendar", "??")]);
    let problems = farm().load(&broken).unwrap_err();
    assert_eq!(
        messages(&problems.errors),
        ["files/calendar: bad word ??", "files/items: bad word ?"]
    );
}

#[test]
fn a_check_s_error_fails_the_load_and_its_warning_does_not() {
    let loaded = farm().load(&good_but("items", "egg fig hay")).unwrap();
    let warnings: Vec<_> = loaded.warnings().cloned().collect();
    assert_eq!(messages(&warnings), ["files/items: hay is never sold"]);

    let problems = farm().load(&good_but("items", "egg fig gold")).unwrap_err();
    assert_eq!(
        messages(&problems.errors),
        ["files/items: gold is never sold"]
    );
    assert_eq!(problems.skipped, [] as [&str; 0]);
    let shown = problems.to_string();
    assert_eq!(shown, "1 content error:\n  files/items: gold is never sold");
}

#[test]
fn an_error_two_parts_give_is_told_once_and_none_is_never_silence() {
    let twice = ContentParts::new()
        .part(items)
        .part(|bundle: &Bundle| items(bundle).map(|items| Shops(items.0)))
        .part(|_: &Bundle| Err::<Calendar, _>(Vec::new()))
        .build()
        .unwrap();
    let problems = twice.load(&files(&[("items", "?")])).unwrap_err();
    let calendar = type_name::<Calendar>();
    assert_eq!(
        messages(&problems.errors),
        [
            "files/items: bad word ?".to_owned(),
            format!("{calendar}: didn't load, and gave no problem"),
        ]
    );
}

#[test]
fn two_parts_of_one_type_are_refused_naming_both() {
    let other = |_: &Bundle| Ok::<_, Vec<ContentError>>(Items(Vec::new()));
    let bad = ContentParts::new().part(items).part(other).build();
    let Err(BadParts::Double {
        part,
        first,
        second,
    }) = bad
    else {
        panic!("{bad:?}");
    };
    assert_eq!(part, type_name::<Items>());
    assert!(first.ends_with("tests::items"), "{first}");
    assert!(second.contains("closure"), "{second}");
}

#[test]
fn a_part_nothing_makes_is_refused_naming_its_reader() {
    let bad = ContentParts::new().part(items).check(all_sold).build();
    let bad = bad.unwrap_err();
    let missing = BadParts::Missing {
        part: type_name::<Shops>(),
        reader: concat!(module_path!(), "::all_sold"),
    };
    assert_eq!(bad, missing);
    let errors = Vec::<ContentError>::from(bad);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("which no part makes"));
}

#[test]
fn a_circle_is_refused_naming_its_parts_alone() {
    // The check and the festivals read their way into the circle, and
    // aren't of it.
    let bad = ContentParts::new()
        .check(|_: &Festivals| Vec::new())
        .part(festivals)
        .part(shops)
        .part(calendar)
        .part(|_: &Bundle, _: &Shops| Ok::<_, Vec<ContentError>>(Items(Vec::new())))
        .build()
        .unwrap_err();
    let parts = vec![type_name::<Shops>(), type_name::<Items>()];
    assert_eq!(bad, BadParts::Circle { parts });
    assert!(bad.to_string().contains("Shops, which reads "), "{bad}");

    let itself = ContentParts::new()
        .part(|_: &Bundle, _: &Items| Ok::<_, Vec<ContentError>>(Items(Vec::new())))
        .build()
        .unwrap_err();
    let parts = vec![type_name::<Items>()];
    assert_eq!(itself, BadParts::Circle { parts });
}

#[test]
fn a_list_its_loader_and_its_load_print_what_they_hold() {
    let list = ContentParts::new().part(items).check(all_sold);
    let printed = format!("{list:?}");
    assert!(printed.starts_with("ContentParts(["), "{printed}");
    assert!(printed.contains("Items\", \""), "{printed}");
    assert!(printed.ends_with("::all_sold\"])"), "{printed}");

    let plan = farm();
    let printed = format!("{plan:?}");
    assert!(printed.starts_with("ContentLoader(["), "{printed}");
    assert!(printed.contains("Festivals\""), "{printed}");

    let bundle = files(&GOOD);
    let mut load = plan.start(&bundle);
    load.step();
    assert_eq!(format!("{load:?}"), "ContentLoad { done: 1, of: 5, .. }");

    let printed = format!("{:?}", load.finish().unwrap());
    assert!(printed.starts_with("Loaded(["), "{printed}");
    assert!(printed.contains("Festivals\""), "{printed}");
}

#[test]
fn steps_give_what_the_load_gives_a_part_a_step() {
    let (loaded, counts) = stepped(&farm(), &files(&GOOD));
    assert_eq!(loaded.unwrap().get::<Festivals>().0, ["egg", "spring"]);
    assert_eq!(counts, [(1, 5), (2, 5), (3, 5), (4, 5)]);

    let broken = good_but("items", "?");
    let (stepped, counts) = stepped(&farm(), &broken);
    assert_eq!(stepped.unwrap_err(), farm().load(&broken).unwrap_err());
    // Those skipped are counted.
    assert_eq!(counts.len(), 4);
}

#[test]
fn an_empty_list_is_loaded_and_a_load_that_is_over_says_so_again() {
    let empty = ContentParts::new().build().unwrap();
    let mut load = empty.start(&files(&[]));
    for _ in 0..2 {
        assert!(matches!(load.step(), ContentStep::Done(Ok(_))));
    }
}

/// The shops in steps: a word a step, then the check against the items.
fn shops_in_steps(bundle: &Bundle, items: &Items) -> impl FnMut() -> PartStep<Shops> + use<> {
    let read = words(bundle, "shops", Some(&items.0));
    let mut left = read.as_ref().map_or(0, Vec::len);
    move || {
        if left > 0 {
            left -= 1;
            return PartStep::More;
        }
        PartStep::Done(read.clone().map(Shops))
    }
}

#[test]
fn a_part_in_steps_is_one_part_of_the_count() {
    let plan = ContentParts::new()
        .part(items)
        .part_in_steps(shops_in_steps)
        .check(all_sold)
        .build()
        .unwrap();
    let (loaded, counts) = stepped(&plan, &files(&GOOD));
    assert_eq!(loaded.unwrap().get::<Shops>().0, ["egg", "fig"]);
    assert_eq!(counts, [(1, 3), (1, 3), (1, 3), (2, 3)]);
    let broken = good_but("shops", "nut");
    let (stepped, _) = stepped(&plan, &broken);
    let problems = stepped.unwrap_err();
    assert_eq!(messages(&problems.errors), ["files/shops: bad word nut"]);
    assert_eq!(problems, plan.load(&broken).unwrap_err());
}

#[test]
fn a_part_and_a_check_read_up_to_eight_parts() {
    struct N<const I: u32>(u32);
    fn n<const I: u32>(bundle: &Bundle) -> Result<N<I>, Vec<ContentError>> {
        let bad = bundle
            .source("bad")
            .map(|(file, _)| ContentError::new(file, "bad"));
        bad.map_or(Ok(N(1 << I)), |bad| Err(vec![bad]))
    }
    let sum = |_: &Bundle,
               a: &N<0>,
               b: &N<1>,
               c: &N<2>,
               d: &N<3>,
               e: &N<4>,
               f: &N<5>,
               g: &N<6>,
               h: &N<7>| {
        Ok::<u32, Vec<ContentError>>(a.0 + b.0 + c.0 + d.0 + e.0 + f.0 + g.0 + h.0)
    };
    let check = |a: &N<0>, _: &N<1>, _: &N<2>, _: &N<3>, _: &N<4>, _: &N<5>, _: &N<6>, h: &N<7>| {
        vec![ContentError::new("sum", format!("{} {}", a.0, h.0)).as_warning()]
    };
    let parts = ContentParts::new().check(check).part(sum);
    let parts = parts.part(n::<0>).part(n::<1>).part(n::<2>).part(n::<3>);
    let parts = parts.part(n::<4>).part(n::<5>).part(n::<6>).part(n::<7>);
    let loaded = parts.build().unwrap().load(&files(&[])).unwrap();
    assert_eq!(*loaded.get::<u32>(), 255);
    let warnings: Vec<_> = loaded.warnings().cloned().collect();
    assert_eq!(messages(&warnings), ["sum: 1 128"]);
}

/// How many parts the property's lists have.
const PARTS: usize = 6;

/// The value of part `I` of a list the property makes.
struct Made<const I: usize>(u64);

/// The value of part `at`, if it was made.
fn made(values: &Values, at: usize) -> Option<u64> {
    match at {
        0 => values.get::<Made<0>>().map(|made| made.0),
        1 => values.get::<Made<1>>().map(|made| made.0),
        2 => values.get::<Made<2>>().map(|made| made.0),
        3 => values.get::<Made<3>>().map(|made| made.0),
        4 => values.get::<Made<4>>().map(|made| made.0),
        _ => values.get::<Made<5>>().map(|made| made.0),
    }
}

/// Part `I`, which reads the parts `reads` and has an error if it is
/// `broken`. Its value tells theirs, in order.
fn node<const I: usize>(reads: Vec<usize>, broken: bool) -> Node {
    let keys = [
        PartType::of::<Made<0>>(),
        PartType::of::<Made<1>>(),
        PartType::of::<Made<2>>(),
        PartType::of::<Made<3>>(),
        PartType::of::<Made<4>>(),
        PartType::of::<Made<5>>(),
    ];
    Node {
        name: keys[I].name,
        function: keys[I].name,
        makes: Some(keys[I]),
        reads: reads.iter().map(|&at| keys[at]).collect(),
        begin: Box::new(move |_, values| {
            let mut value = I as u64 + 1;
            for &at in &reads {
                value = value.wrapping_mul(31).wrapping_add(made(values, at)?);
            }
            let result = if broken {
                Err(vec![ContentError::new(I.to_string(), "broken")])
            } else {
                Ok(Made::<I>(value))
            };
            Some(Begun::Over(part_answer("made", result)))
        }),
    }
}

/// What part `at` is worth, worked out from what it reads: `None` when it
/// or one of those is broken.
fn worth(at: usize, reads: &[Vec<usize>], broken: &[bool]) -> Option<u64> {
    let mut value = at as u64 + 1;
    for &read in &reads[at] {
        value = value
            .wrapping_mul(31)
            .wrapping_add(worth(read, reads, broken)?);
    }
    (!broken[at]).then_some(value)
}

proptest! {
    /// In any list with no circle each part runs after those it reads, and
    /// the order of the calls changes neither the values nor the problems.
    #[test]
    fn any_order_of_the_calls_gives_the_same_load(
        edges in prop::collection::vec(any::<bool>(), PARTS * PARTS),
        broken in prop::collection::vec(prop::bool::weighted(0.2), PARTS),
        calls in Just((0..PARTS).collect::<Vec<_>>()).prop_shuffle(),
    ) {
        // A part reads only parts of lower numbers: no circle.
        let reads: Vec<Vec<usize>> = (0..PARTS)
            .map(|at| (0..at).filter(|read| edges[at * PARTS + read]).collect())
            .collect();
        let nodes = calls.iter().map(|&at| {
            let (reads, broken) = (reads[at].clone(), broken[at]);
            match at {
                0 => node::<0>(reads, broken),
                1 => node::<1>(reads, broken),
                2 => node::<2>(reads, broken),
                3 => node::<3>(reads, broken),
                4 => node::<4>(reads, broken),
                _ => node::<5>(reads, broken),
            }
        });
        let plan = ContentParts { nodes: nodes.collect() }.build().unwrap();
        let worths: Vec<_> = (0..PARTS).map(|at| worth(at, &reads, &broken)).collect();
        let bundle = files(&[]);
        let (stepped, _) = stepped(&plan, &bundle);
        match plan.load(&bundle) {
            Ok(loaded) => {
                for (at, worth) in worths.iter().enumerate() {
                    prop_assert_eq!(made(&loaded.values, at), *worth);
                    prop_assert!(worth.is_some());
                }
                prop_assert!(stepped.is_ok());
            }
            Err(problems) => {
                let ran = |at: &usize| reads[*at].iter().all(|&read| worths[read].is_some());
                let (ran, skipped): (Vec<usize>, Vec<usize>) = calls.iter().partition(|at| ran(at));
                let errors: Vec<_> = ran
                    .iter()
                    .filter(|&&at| broken[at])
                    .map(|at| format!("{at}: broken"))
                    .collect();
                prop_assert!(!errors.is_empty());
                prop_assert_eq!(messages(&problems.errors), errors);
                prop_assert_eq!(problems.skipped.len(), skipped.len());
                prop_assert_eq!(stepped.unwrap_err(), problems);
            }
        }
    }
}
