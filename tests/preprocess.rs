//! Runs the real binary on what mdBook sends a preprocessor on standard input.

use std::{
    io::Write,
    process::{Command, Stdio},
};

use serde_json::{from_slice, json, Value};

const BIN: &str = env!("CARGO_BIN_EXE_mdbook-header-footer");

fn chapter(name: &str, path: Option<&str>, content: &str, sub_items: Vec<Value>) -> Value {
    json!({"Chapter": {
        "name": name,
        "content": content,
        "number": null,
        "sub_items": sub_items,
        "path": path,
        "source_path": path,
        "parent_names": [],
    }})
}

/// Feed `[context, book]` to the preprocessor and return the book it writes.
fn preprocess(preprocessor_config: Value, book: &Value) -> Value {
    let context = json!({
        "root": ".",
        "config": {"book": {"title": "Test"}, "preprocessor": preprocessor_config},
        "renderer": "html",
        "mdbook_version": "0.5.4",
    });
    let mut child = Command::new(BIN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to start the preprocessor.");
    child
        .stdin
        .take()
        .expect("Stdin is piped.")
        .write_all(json!([context, book]).to_string().as_bytes())
        .expect("Failed to write to the preprocessor.");
    let output = child
        .wait_with_output()
        .expect("Failed to wait for the preprocessor.");
    assert!(output.status.success(), "{}", output.status);
    from_slice(&output.stdout).expect("The preprocessor did not write JSON.")
}

#[test]
fn matches_source_when_index_preprocessor_renames_readme() {
    let config = json!({"header-footer": {
        "headers": [{"regex": "^notes/README[.]md$", "padding": "Notes\n"}],
        "footers": []
    }});
    let mut item = chapter("Notes", Some("notes/index.md"), "Body", vec![]);
    item["Chapter"]["source_path"] = json!("notes/README.md");
    let output = preprocess(config, &json!({"items": [item]}));
    assert_eq!(output["items"][0]["Chapter"]["content"], "Notes\nBody");
}

#[test]
fn pads_matching_chapters_at_every_depth() {
    let config = json!({"header-footer": {
        "headers": [
            {"padding": "All\n"},
            {"regex": "^notes/", "padding": "Notes\n"},
        ],
        "footers": [
            {"regex": "deep\\.md$", "padding": "\nDeep"},
            {"regex": "^notes/", "padding": "\nEnd of notes"},
        ],
    }});
    let book = |intro, index, a, deep, appendix| {
        let deep = chapter("Deep", Some("notes/sub/deep.md"), deep, vec![]);
        let a = chapter("A", Some("notes/a.md"), a, vec![deep]);
        let appendix = chapter("Appendix", Some("appendix.md"), appendix, vec![]);
        json!({"items": [
            chapter("Intro", Some("intro.md"), intro, vec![]),
            {"PartTitle": "Notes"},
            chapter("Index", Some("notes/index.md"), index, vec![a]),
            "Separator",
            chapter("Draft", None, "", vec![appendix]),
        ]})
    };
    let input = book("# Intro", "# Index", "# A", "# Deep", "# Appendix");
    let expected = book(
        "All\n# Intro",
        "All\nNotes\n# Index\nEnd of notes",
        "All\nNotes\n# A\nEnd of notes",
        "All\nNotes\n# Deep\nDeep\nEnd of notes",
        "All\n# Appendix",
    );
    assert_eq!(preprocess(config, &input), expected);
}

#[test]
fn supports_renderer_and_keeps_book_without_config() {
    let status = Command::new(BIN)
        .args(["supports", "html"])
        .status()
        .expect("Failed to start the preprocessor.");
    assert!(status.success(), "{status}");
    let book = json!({"items": [chapter("Intro", Some("intro.md"), "# Intro", vec![])]});
    assert_eq!(preprocess(json!({}), &book), book);
}
