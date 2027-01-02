//! A build in one language (`shuyi bake --lang`): a game loaded from its
//! pack starts in that language and offers only what shipped.

use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::keymap::UiAction;
use shuyi_assets::lang::{LangCode, LangPack, folders_off_chain, pack_files};
use shuyi_assets::pack::{Bake, Pack};
use shuyi_ui::basic::{BasicData, LANG_DIR};
use shuyi_ui::frame::ConsoleSpec;
use shuyi_ui::storage::MemoryStorage;
use shuyi_ui::{Ctx, GameData as _};

include!("../../src/basic/template_files.rs");

const JA: &[u8] = br#"(name: "Nihongo", made_by: Machine)"#;
const FR: &[u8] = br#"(name: "Francais", made_by: Machine)"#;

static PACKS: &[(&str, &[u8])] = &[
    ("lang/fr/lang.ron", FR),
    ("lang/fr/ui.ron", b"[]"),
    ("lang/ja/lang.ron", JA),
    ("lang/ja/ui.ron", b"[]"),
];

type Data = BasicData<UiAction>;

fn code(tag: &str) -> LangCode {
    LangCode::new(tag).unwrap_or_else(|| panic!("{tag}"))
}

fn load(bundle: Bundle) -> Data {
    let loaded = Data::load(bundle, ConsoleSpec::text(48, 24), |_| Ok(()));
    loaded.unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn a_game_on_its_one_language_pack_starts_in_it_and_offers_what_shipped() {
    let sources = || {
        Bundle::new(vec![
            Layer::table("files", GOOD),
            Layer::table("files", PACKS),
        ])
    };
    let whole = load(sources());
    assert_eq!(
        whole.first_language(),
        shuyi_ui::settings::FirstLanguage::System
    );
    let japanese = code("ja");
    let without = folders_off_chain(LANG_DIR, whole.lang(), &japanese);
    assert_eq!(without, ["lang/fr"]);
    let reduced = sources().without(without);
    let formats = Data::formats();
    let bake = pack_files(&sources(), LANG_DIR)
        .into_iter()
        .fold(Data::bake("one 1"), Bake::asset::<LangPack>);
    let mut baked_formats = Data::formats();
    bake.register(&mut baked_formats).unwrap();
    let baked = bake
        .bake_for_language(&formats, &reduced, None, &japanese)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pack = Pack::open(baked.bytes.leak(), "one 1").unwrap();
    assert_eq!(pack.info().lang_code(), Some(japanese.clone()));
    assert_eq!(pack.info().content, reduced.fingerprint());
    assert_ne!(pack.info().content, sources().fingerprint());
    let packed = Bundle::new(vec![pack.into_layer("pack")]);
    // What the pack holds reads as its sources.
    assert_eq!(bake.check(&baked_formats, &reduced, &packed), []);
    assert!(!packed.has("lang/fr/lang.ron"));
    assert_eq!(packed.language(), Some(japanese.clone()));
    let ctx = Ctx::new(load(packed)).unwrap_or_else(|e| panic!("{e:?}"));
    // The start picks the language as it reads the stored settings.
    let ctx = ctx.with_storage(Box::new(MemoryStorage::new()));
    assert_eq!(ctx.lang, japanese);
    let offered: Vec<LangCode> = ctx.languages_offered().into_iter().map(|l| l.0).collect();
    assert_eq!(offered, [code("en"), japanese]);
}
