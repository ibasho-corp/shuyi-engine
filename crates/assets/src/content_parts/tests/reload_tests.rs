//! The reload: what a changed file runs again, what a failed one keeps, and
//! a file that appears.

use alloc::borrow::Cow;
use std::sync::Mutex;

use super::*;
use crate::hot::Reload;

/// The farm's loader, each function noting its name in `calls`.
fn counted(calls: &Arc<Mutex<Vec<&'static str>>>) -> ContentLoader {
    let note = |name: &'static str| {
        let calls = Arc::clone(calls);
        move || calls.lock().unwrap().push(name)
    };
    let (on_items, on_shops, on_calendar, on_festivals, on_check) = (
        note("items"),
        note("shops"),
        note("calendar"),
        note("festivals"),
        note("all_sold"),
    );
    ContentParts::new()
        .part(move |bundle: &Bundle| {
            on_items();
            items(bundle)
        })
        .part(move |bundle: &Bundle, items: &Items| {
            on_shops();
            shops(bundle, items)
        })
        .part(move |bundle: &Bundle| {
            on_calendar();
            calendar(bundle)
        })
        .part(move |bundle: &Bundle, shops: &Shops, calendar: &Calendar| {
            on_festivals();
            festivals(bundle, shops, calendar)
        })
        .check(move |items: &Items, shops: &Shops| {
            on_check();
            all_sold(items, shops)
        })
        .build()
        .unwrap()
}

/// Writes `text` at `path`, and gives the path as a list of changed files.
fn write(bundle: &Bundle, path: &str, text: &str) -> [String; 1] {
    assert!(bundle.replace(path, text.as_bytes().to_vec()));
    [path.to_owned()]
}

#[test]
fn a_reload_says_whether_it_changed_something_or_failed() {
    let bundle = files(&GOOD);
    let mut loaded = farm().load(&bundle).unwrap();
    let mut told = |changed: &[String]| Reload::from(&loaded.reload(&bundle, changed));

    assert_eq!(told(&["elsewhere".to_owned()]), Reload::Unchanged);
    assert_eq!(told(&write(&bundle, "shops", "fig egg")), Reload::Reloaded);
    let Reload::Failed(errors) = told(&write(&bundle, "shops", "fog")) else {
        panic!("a shop sells no item of that name");
    };
    assert_eq!(messages(&errors), ["files/shops: bad word fog"]);
}

#[test]
fn a_changed_file_runs_its_part_and_what_depends_on_it_alone() {
    let calls = Arc::default();
    let bundle = files(&GOOD);
    let mut loaded = counted(&calls).load(&bundle).unwrap();
    let ran = || core::mem::take(&mut *calls.lock().unwrap());
    assert_eq!(ran().len(), 5);
    let old_items = loaded.get::<Items>();
    let old_shops = loaded.get::<Shops>();

    let changed = write(&bundle, "shops", "fig egg");
    let new = loaded.reload(&bundle, &changed).unwrap();
    assert_eq!(ran(), ["shops", "festivals", "all_sold"]);
    assert!(new.has::<Shops>() && new.has::<Festivals>());
    assert!(!new.has::<Items>() && !new.is_empty());
    let names: Vec<_> = new.names().collect();
    assert_eq!(names, [type_name::<Shops>(), type_name::<Festivals>()]);
    assert_eq!(loaded.get::<Shops>().0, ["fig", "egg"]);
    // What the game holds is as it was, and what didn't run is the same.
    assert_eq!(old_shops.0, ["egg", "fig"]);
    assert!(Arc::ptr_eq(&old_items, &loaded.get::<Items>()));

    let changed = write(&bundle, "calendar", "spring fall");
    loaded.reload(&bundle, &changed).unwrap();
    assert_eq!(ran(), ["calendar", "festivals"]);

    let other = ["elsewhere".to_owned()];
    assert!(loaded.reload(&bundle, &other).unwrap().is_empty());
    assert_eq!(ran(), [] as [&str; 0]);
}

#[test]
fn a_failed_reload_keeps_every_value_and_the_next_reads_what_it_missed() {
    let calls = Arc::default();
    let bundle = files(&GOOD);
    let mut loaded = counted(&calls).load(&bundle).unwrap();
    write(&bundle, "items", "egg fig nut");
    write(&bundle, "shops", "egg fig nut oops");
    let both = ["items".to_owned(), "shops".to_owned()];
    let problems = loaded.reload(&bundle, &both).unwrap_err();
    assert_eq!(messages(&problems.errors), ["files/shops: bad word oops"]);
    assert_eq!(problems.skipped.len(), 2);
    assert_eq!(loaded.get::<Items>().0, ["egg", "fig"]);
    assert_eq!(loaded.get::<Shops>().0, ["egg", "fig"]);

    // No change reads nothing, broken or not.
    calls.lock().unwrap().clear();
    assert!(loaded.reload(&bundle, &[]).unwrap().is_empty());
    assert_eq!(*calls.lock().unwrap(), [] as [&str; 0]);

    // The shops alone are mended: the items they now name are read too.
    let changed = write(&bundle, "shops", "egg fig nut");
    let new = loaded.reload(&bundle, &changed).unwrap();
    assert!(new.has::<Items>());
    assert_eq!(loaded.get::<Items>().0, ["egg", "fig", "nut"]);
    assert_eq!(loaded.get::<Shops>().0, ["egg", "fig", "nut"]);

    // And once good, nothing is missed any more.
    calls.lock().unwrap().clear();
    let other = ["elsewhere".to_owned()];
    assert!(loaded.reload(&bundle, &other).unwrap().is_empty());
    assert_eq!(*calls.lock().unwrap(), [] as [&str; 0]);
}

#[test]
fn a_reload_s_problems_are_those_of_what_ran_again() {
    let bundle = good_but("items", "egg fig hay");
    let mut loaded = farm().load(&bundle).unwrap();
    assert_eq!(loaded.warnings().count(), 1);
    let changed = write(&bundle, "calendar", "spr?ng");
    let problems = loaded.reload(&bundle, &changed).unwrap_err();
    // Not the old warning about the hay.
    assert_eq!(
        messages(&problems.errors),
        ["files/calendar: bad word spr?ng"]
    );
    assert_eq!(loaded.warnings().count(), 1);
    let changed = write(&bundle, "items", "egg fig");
    write(&bundle, "calendar", "spring");
    loaded.reload(&bundle, &changed).unwrap();
    assert_eq!(loaded.warnings().count(), 0);
}

#[test]
fn a_missing_file_that_appears_runs_its_part_again() {
    /// The farm's weather, if it has any.
    struct Weather(Option<String>);
    let weather = |bundle: &Bundle| {
        let text = bundle.file("weather").map(Cow::into_owned);
        Ok::<_, Vec<ContentError>>(Weather(text))
    };
    let parts = ContentParts::new().part(weather).part(items);
    let bundle = files(&GOOD);
    let mut loaded = parts.build().unwrap().load(&bundle).unwrap();
    assert_eq!(loaded.get::<Weather>().0, None);
    let changed = write(&bundle, "weather", "rain");
    let new = loaded.reload(&bundle, &changed).unwrap();
    assert!(new.has::<Weather>() && !new.has::<Items>());
    assert_eq!(loaded.get::<Weather>().0.as_deref(), Some("rain"));
}

#[test]
fn a_part_in_steps_reads_again_what_any_of_its_steps_read() {
    /// Two files, each read by a step of its own.
    struct Two(String);
    fn two(bundle: &Bundle) -> impl FnMut() -> PartStep<Two> + use<> {
        let bundle = bundle.clone();
        let mut text = String::new();
        move || {
            let first = text.is_empty();
            let file = if first { "items" } else { "shops" };
            text += &bundle.file(file).unwrap_or_default();
            if first {
                return PartStep::More;
            }
            PartStep::Done(Ok(Two(core::mem::take(&mut text))))
        }
    }
    let plan = ContentParts::new().part_in_steps(two).build().unwrap();
    for (path, both) in [("items", "newegg fig"), ("shops", "egg fignew")] {
        let bundle = files(&GOOD);
        let mut loaded = plan.load(&bundle).unwrap();
        let changed = write(&bundle, path, "new");
        assert!(loaded.reload(&bundle, &changed).unwrap().has::<Two>());
        assert_eq!(loaded.get::<Two>().0, both);
    }
}

/// A folder of maps: each one's name and text.
struct Maps(Vec<(String, String)>);

fn maps(bundle: &Bundle) -> Result<Maps, Vec<ContentError>> {
    let maps = bundle.load_each("maps", "map", |file| {
        Ok::<_, Vec<ContentError>>(file.text.to_owned())
    })?;
    Ok(Maps(maps.into_iter().collect()))
}

#[test]
fn a_map_added_to_the_folder_a_part_listed_runs_it_again() {
    let bundle = files(&[("maps/a.map", "#"), ("items", "egg")]);
    let parts = ContentParts::new().part(maps).part(items);
    let mut loaded = parts.build().unwrap().load(&bundle).unwrap();
    for elsewhere in ["b.map", "mapsake/b.map", "maps/old/b.map"] {
        let changed = write(&bundle, elsewhere, "##");
        let new = loaded.reload(&bundle, &changed).unwrap();
        assert!(new.is_empty(), "{elsewhere}");
    }
    let changed = write(&bundle, "maps/b.map", "##");
    let new = loaded.reload(&bundle, &changed).unwrap();
    assert!(new.has::<Maps>() && !new.has::<Items>());
    let maps = loaded.get::<Maps>();
    let maps: Vec<_> = maps
        .0
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    assert_eq!(maps, [("a", "#"), ("b", "##")]);
}

#[test]
fn a_file_a_part_only_asked_about_runs_it_again_when_it_appears() {
    /// Whether the farm has a well.
    struct Well(bool);
    let well = |bundle: &Bundle| Ok::<_, Vec<ContentError>>(Well(bundle.has("well")));
    let bundle = files(&GOOD);
    let parts = ContentParts::new().part(well).build().unwrap();
    let mut loaded = parts.load(&bundle).unwrap();
    assert!(!loaded.get::<Well>().0);
    let changed = write(&bundle, "well", "");
    assert!(loaded.reload(&bundle, &changed).unwrap().has::<Well>());
    assert!(loaded.get::<Well>().0);
}
