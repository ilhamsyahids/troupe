use super::*;

fn open(_: &str) -> bool {
    false
}

fn labels(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .map(|r| match r {
            Row::Folder { name, depth, collapsed, .. } => format!("{}{}{}/", "  ".repeat(*depth), if *collapsed { "+" } else { "" }, name),
            Row::File { name, depth, .. } => format!("{}{}", "  ".repeat(*depth), name),
        })
        .collect()
}

#[test]
fn folders_come_before_files_and_sort_by_name() {
    let rows = rows(["b.txt", "src/z.rs", "A.md", "src/a.rs", "docs/x.md"], &open);
    assert_eq!(labels(&rows), ["docs/", "  x.md", "src/", "  a.rs", "  z.rs", "A.md", "b.txt"]);
}

#[test]
fn a_chain_of_single_folders_shows_as_one_row() {
    let rows = rows(["src/renderer/components/a.tsx", "src/renderer/components/b.tsx", "src/main.rs"], &open);
    assert_eq!(labels(&rows), ["src/", "  renderer/components/", "    a.tsx", "    b.tsx", "  main.rs"]);
    let Row::Folder { path, .. } = &rows[1] else { panic!("a folder row") };
    assert_eq!(path, "src/renderer/components", "the compacted row keys by its deepest folder");
}

#[test]
fn a_collapsed_folder_hides_its_rows_and_still_knows_its_files() {
    let rows = rows(["src/a.rs", "src/b/c.rs", "top.rs"], &|p: &str| p == "src");
    assert_eq!(labels(&rows), ["+src/", "top.rs"]);
    let Row::Folder { files, .. } = &rows[0] else { panic!("a folder row") };
    assert_eq!(files, &["src/b/c.rs".to_owned(), "src/a.rs".to_owned()]);
}

#[test]
fn shown_files_skip_folders_and_hidden_rows() {
    let shown = shown_files(&rows(["src/a.rs", "lib/b.rs", "c.rs"], &|p: &str| p == "lib"));
    assert_eq!(shown, ["src/a.rs", "c.rs"]);
}

#[test]
fn the_view_mode_reads_only_tree_as_tree() {
    assert_eq!(ViewMode::parse(Some("tree")), ViewMode::Tree);
    assert_eq!(ViewMode::parse(Some("list")), ViewMode::List);
    assert_eq!(ViewMode::parse(None), ViewMode::List);
    assert_eq!(ViewMode::List.toggled().as_str(), "tree");
}
