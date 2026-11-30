use std::sync::atomic::AtomicBool;

use pagemd_json::*;

const SAMPLE: &str = r#"{"meta":{"version":2,"tags":["a","b"]},"first name":"Ada","orders":[{"id":"o1","total":9.5,"gift":false,"coupon":null},{"id":"o\u0032","total":-1e3,"gift":true,"coupon":{}}],"empty":[]}"#;

#[test]
fn indexes_values_in_document_order() {
    let doc = Document::parse(SAMPLE).unwrap();
    assert_eq!(doc.kind(0), Kind::Object);
    assert_eq!(doc.len(0), 4);
    let keys: Vec<_> = doc
        .children(0)
        .map(|id| doc.key(id).unwrap().into_owned())
        .collect();
    assert_eq!(keys, ["meta", "first name", "orders", "empty"]);
    let orders = doc.resolve("$.orders").unwrap();
    assert_eq!(doc.kind(orders), Kind::Array);
    assert_eq!(doc.len(orders), 2);
    let second = doc.resolve("$.orders[1].id").unwrap();
    assert_eq!(doc.raw(second), r#""o\u0032""#);
    assert_eq!(doc.string(second).unwrap(), "o2");
    assert_eq!(doc.raw(doc.resolve("$.orders[1].total").unwrap()), "-1e3");
    assert_eq!(doc.path(second), "$.orders[1].id");
    let name = doc.resolve(r#"$["first name"]"#).unwrap();
    assert_eq!(doc.path(name), r#"$["first name"]"#);
    assert_eq!(doc.depth(second), 3);
    assert!(doc.contains(orders, second));
    assert!(!doc.contains(name, second));
    assert_eq!(doc.resolve("$.missing"), None);
    assert_eq!(doc.resolve("$.orders[9]"), None);
}

#[test]
fn reports_invalid_json_with_its_position() {
    for (source, message, line, column) in [
        ("{\"a\": 1,\n  }", "Expected a string key", 2, 3),
        ("[1, 2", "Unexpected end of input", 1, 6),
        ("[01]", "Expected ',' or ']'", 1, 3),
        ("{\"a\" 1}", "Expected ':'", 1, 6),
        ("\"bad \\x\"", "Invalid escape", 1, 7),
        ("[1] 2", "Unexpected text after the JSON value", 1, 5),
        ("", "Unexpected end of input", 1, 1),
    ] {
        match Document::parse(source) {
            Err(Error::Invalid {
                message: m,
                line: l,
                column: c,
                ..
            }) => assert_eq!(
                (m.as_str(), l, c),
                (message, line, column),
                "{source}"
            ),
            other => panic!("{source}: {:?}", other.map(|_| ())),
        }
    }
    assert!(matches!(
        Document::from_bytes(vec![b'"', 0xff, b'"']),
        Err(Error::NotUtf8 { offset: 1 })
    ));
}

#[test]
fn accepts_scalars_bom_and_deep_nesting_without_recursion() {
    let doc = Document::parse("\u{feff} 42 ").unwrap();
    assert_eq!(doc.kind(0), Kind::Number);
    assert_eq!(doc.raw(0), "42");
    let deep = "[".repeat(200_000) + &"]".repeat(200_000);
    let doc = Document::parse(deep).unwrap();
    assert_eq!(doc.node_count(), 200_000);
    assert_eq!(doc.depth(199_999), 199_999);
}

#[test]
fn progress_can_cancel_indexing() {
    let big = format!("[{}0]", "0,".repeat(5_000_000));
    let mut calls = 0;
    let result = Document::parse_with_progress(big, |_| {
        calls += 1;
        false
    });
    assert_eq!(result.err(), Some(Error::Cancelled));
    assert_eq!(calls, 1);
}

#[test]
fn groups_keep_every_level_short() {
    assert_eq!(group_size(100), None);
    assert_eq!(group_size(101), Some(100));
    assert_eq!(group_size(2_480), Some(100));
    assert_eq!(group_size(10_000), Some(100));
    assert_eq!(group_size(10_001), Some(1_000));
    assert_eq!(group_size(3_000_000), Some(100_000));
}

fn big_array(len: usize) -> Document {
    let items: Vec<String> =
        (0..len).map(|i| format!(r#"{{"id":{i}}}"#)).collect();
    Document::parse(format!(r#"{{"items":[{}]}}"#, items.join(","))).unwrap()
}

#[test]
fn outline_groups_large_arrays_and_reveals_nested_values() {
    let doc = big_array(12_345);
    let mut outline = Outline::new(&doc);
    assert_eq!(outline.rows().len(), 2);
    let items = doc.resolve("$.items").unwrap();
    outline.toggle(&doc, Entry::Node(items));
    // 12,345 items → 13 ranges of 1,000.
    assert_eq!(outline.rows().len(), 2 + 13);
    assert_eq!(
        outline.rows()[2].entry,
        Entry::Range {
            parent: items,
            start: 0,
            end: 1_000
        }
    );
    let last = outline.rows().last().unwrap();
    assert_eq!(
        last.entry,
        Entry::Range {
            parent: items,
            start: 12_000,
            end: 12_345
        }
    );

    let target = doc.resolve("$.items[12344].id").unwrap();
    let row = outline.reveal(&doc, target).unwrap();
    assert_eq!(outline.rows()[row].entry, Entry::Node(target));
    assert_eq!(outline.rows()[row].label, Label::Key);
    assert!(outline.is_expanded(Entry::Range {
        parent: items,
        start: 12_300,
        end: 12_345
    }));
    let parent_row = outline.rows()[row - 1];
    assert_eq!(parent_row.label, Label::Index(12_344));
    assert!(outline.rows().len() < 200);

    outline.collapse_all(&doc);
    assert_eq!(outline.rows().len(), 2);
    let paths = vec!["$.items".to_owned()];
    outline.restore(&doc, &paths);
    assert_eq!(outline.rows().len(), 15);
}

#[test]
fn outline_root_and_expand_level_are_bounded() {
    let doc = big_array(250);
    let mut outline = Outline::new(&doc);
    outline.expand_level(&doc);
    // `items` expands into three ranges.
    assert_eq!(outline.rows().len(), 2 + 3);
    outline.expand_level(&doc);
    assert_eq!(outline.rows().len(), 2 + 3 + 250);
    let first = doc.resolve("$.items[0]").unwrap();
    outline.set_root(&doc, first);
    assert_eq!(outline.rows().len(), 2);
    assert_eq!(outline.rows()[0].label, Label::Root);
    // A value outside the focused root resets the root.
    let other = doc.resolve("$.items[200].id").unwrap();
    assert!(outline.reveal(&doc, other).is_some());
    assert_eq!(outline.root(), 0);
}

#[test]
fn summaries_badges_and_previews() {
    let doc = Document::parse(SAMPLE).unwrap();
    let meta = doc.resolve("$.meta").unwrap();
    assert_eq!(summary(&doc, meta, 60), "{ version, tags }");
    assert_eq!(summary(&doc, 0, 16), "{ meta, … }");
    let orders = doc.resolve("$.orders").unwrap();
    assert_eq!(summary(&doc, orders, 60), "[ {…}, {…} ]");
    assert_eq!(summary(&doc, doc.resolve("$.empty").unwrap(), 60), "[]");
    assert_eq!(badge(&doc, meta), "2 keys");
    assert_eq!(badge(&doc, orders), "2");
    let pretty_meta = pretty(&doc, meta, 100);
    assert_eq!(
        pretty_meta.text,
        "{\n  \"version\": 2,\n  \"tags\": [\n    \"a\",\n    \"b\"\n  ]\n}"
    );
    assert!(!pretty_meta.truncated);
    let short = pretty(&doc, meta, 3);
    assert!(short.truncated);
    assert!(short.text.ends_with('…'));
    assert_eq!(count(2_480), "2,480");
    assert_eq!(count(999), "999");
    assert_eq!(compact_count(3_100_000), "3.1M");
    assert_eq!(bytes(193_150_000), "184.2 MB");
}

#[test]
fn search_matches_keys_values_and_paths() {
    let doc = Document::parse(SAMPLE).unwrap();
    let cancel = AtomicBool::new(false);
    let ids = search(&doc, "ID", 100, &cancel);
    let paths: Vec<_> = ids.iter().map(|id| doc.path(*id)).collect();
    assert_eq!(paths, ["$.orders[0].id", "$.orders[1].id"]);
    let ids = search(&doc, "true", 100, &cancel);
    assert_eq!(doc.path(ids[0]), "$.orders[1].gift");
    let ids = search(&doc, "$.orders[1].coupon", 100, &cancel);
    assert_eq!(ids, vec![doc.resolve("$.orders[1].coupon").unwrap()]);
    assert_eq!(search(&doc, "o", 2, &cancel).len(), 2);
    assert_eq!(match_ranges("Order id", "ID"), vec![6..8]);
}

#[test]
fn html_page_embeds_the_exact_text() {
    let doc =
        Document::parse(r#"{"html":"</textarea><script>x</script> &amp;"}"#)
            .unwrap();
    let page = render_page("a<b>.json", &doc);
    assert!(page.contains("<title>a&lt;b&gt;.json</title>"));
    assert!(page.contains(
        "\n{\"html\":\"&lt;/textarea>&lt;script>x&lt;/script> &amp;amp;\"}</textarea>"
    ));
    assert!(!page.contains("</textarea><script>x"));
    assert!(page.contains("window.PagemdJson"));
    let fragment = render_html("data.json", &doc);
    assert!(fragment.starts_with("<style>"));
    assert!(!fragment.contains(" page\""));
}
