//! A message of each number style in each of two languages, read from
//! files as a game's are.

use shuyi_assets::dialogue::{DialogueLimits, NoTokens};
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::{Lang, LangCode, LangFile, PackRules, from_files};
use shuyi_assets::message::{Arg, Message};

macro_rules! file {
    ($path:literal) => {
        LangFile::new(
            $path,
            Some(include_str!(concat!("../fixtures/lang/", $path))),
        )
    };
}

fn lang() -> Lang {
    let files = [
        file!("en/ui.ron"),
        file!("fr/lang.ron"),
        file!("fr/ui.ron"),
        file!("fr/numbers.ron"),
    ];
    let rules = PackRules::new(
        |_, _| None,
        &NoTokens,
        DialogueLimits::new(usize::MAX, 1),
        &CellWidths::NARROW,
    );
    from_files(&files, None, str::to_owned, &rules).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn a_message_of_each_style_in_each_language() {
    let lang = lang();
    let value = |name: &str| match name {
        "n" => Some(Arg::Int(1_234_567)),
        "price" => Some(Arg::Scaled {
            raw: 1_250,
            digits: 2,
        }),
        "chance" => Some(Arg::Scaled {
            raw: 625,
            digits: 1,
        }),
        "t" => Some(Arg::Int(3_900)),
        _ => None,
    };
    let golden = [
        ("gold.short", "1.2M gold", "1,2~M or"),
        ("gold.whole", "1,234,567 gold", "1~234~567 or"),
        ("price", "12.50 each", "12,50 pièce"),
        ("gain", "+1,234,567 gold", "+1~234~567 or"),
        ("chance", "62.5% chance", "62,5~% de chance"),
        ("left", "1h 05m left", "1~h 05~min restantes"),
        ("plain", "1234567 gold", "1234567 or"),
    ];
    for (key, english, french) in golden {
        for (tag, want) in [("en", english), ("fr", french)] {
            let code = LangCode::new(tag).unwrap();
            let (text, of) = lang.text_in(&code, key);
            assert_eq!(of, tag, "{key}");
            let message = Message::parse(text).unwrap();
            let shown = message.format_by(of, lang.numbers_in(of), value);
            assert_eq!(shown.replace('\u{a0}', "~"), want, "{key}");
        }
    }
}
