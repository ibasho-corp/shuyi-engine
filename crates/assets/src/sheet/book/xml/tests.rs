use super::*;

/// The local names `each` gives of `text`, reading nothing of any.
fn names(text: &str, through: &[&str]) -> Result<Vec<String>, Refused> {
    let mut out = Vec::new();
    Xml::new(text).each(through, |_, e| {
        out.push(e.local_name().as_ref().to_owned());
        Ok(())
    })?;
    Ok(out)
}

/// The text of the first element of `text`.
fn first(text: &str) -> Result<String, Refused> {
    let mut out = String::new();
    Xml::new(text).each(&[], |xml, _| {
        out = xml.text()?;
        Ok(())
    })?;
    Ok(out)
}

#[test]
fn each_gives_the_children_and_skips_what_is_left_of_one() {
    let text = "\u{feff}<?xml version=\"1.0\"?><a><b><c/></b><!-- d --><x:e/><f><g/><h/></f></a>";
    assert_eq!(names(text, &[]), Ok(vec!["a".to_owned()]));
    let got = names(text, &["a", "f"]).map(|names| names.join(" "));
    assert_eq!(got, Ok("b e g h".to_owned()));
}

#[test]
fn each_ends_with_the_element_it_is_in() {
    let mut seen = Vec::new();
    let read = Xml::new("<a><b><c/><d/></b><e/></a>").each(&["a"], |xml, outer| {
        let outer = outer.local_name().as_ref().to_owned();
        xml.each(&[], |_, e| {
            seen.push(format!("{outer}{}", e.local_name().as_ref()));
            Ok(())
        })
    });
    assert_eq!((read, seen.join(" ")), (Ok(()), "bc bd".to_owned()));
}

#[test]
fn an_elements_text_is_its_own_with_xmls_entities_and_no_other() {
    let text = "<a>1 &lt;&amp;&gt;&quot;&apos;&#65;&#x42;<b>no</b><![CDATA[<c>]]></a>";
    assert_eq!(first(text), Ok("1 <&>\"'AB<c>".to_owned()));
    assert_eq!(
        first("<a>&nbsp;</a>"),
        Err(bad("it names an entity `nbsp`"))
    );
    for text in ["<a>&#0;</a>", "<a>&#x110000;</a>", "<a>& </a>"] {
        assert!(matches!(first(text), Err(Refused::Bad(_))), "{text}");
    }
}

#[test]
fn xml_that_is_not_whole_or_has_a_document_type_is_refused() {
    assert_eq!(names("<a>", &[]), Err(bad("an element of it is left open")));
    for text in ["<a><b></a>", "</a>", "<a", "<a></a></a>"] {
        let got = names(text, &[]);
        assert!(matches!(got, Err(Refused::Bad(_))), "{text}: {got:?}");
    }
    let text = r#"<!DOCTYPE a [<!ENTITY b "c">]><a>&b;</a>"#;
    assert_eq!(names(text, &[]), Err(bad("it has a document type")));
}

#[test]
fn elements_nest_up_to_a_limit() {
    let nested = |n: usize| "<a>".repeat(n) + &"</a>".repeat(n);
    assert_eq!(names(&nested(DEPTH_MAX), &["a"]), Ok(Vec::new()));
    assert_eq!(
        names(&nested(DEPTH_MAX + 1), &[]),
        Err(Refused::TooBig("the workbook's XML is nested too deep"))
    );
}

#[test]
fn an_attribute_is_found_by_its_name_or_under_any_prefix() {
    let element = BytesStart::from_content(r#"a bid="1" r:id="2" id="A&amp;B" c="&d;""#, 1);
    let get = |name| attribute(&element, name);
    assert_eq!(get("id"), Ok(Some("A&B".to_owned())));
    assert_eq!(get(":id"), Ok(Some("2".to_owned())));
    assert_eq!(get("i"), Ok(None));
    assert!(matches!(get("c"), Err(Refused::Bad(_))));
}
