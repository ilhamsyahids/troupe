//! `components/git/change-tree.ts`: the Changes list's tree view. A section's files are
//! grouped by folder, folders before files and each sorted by name, and a folder whose only
//! child is another folder shows as one row (`src/renderer`), as VS Code's compact folders.
//! A collapsed folder hides its rows; its own row stays.

/// Whether a Changes section lists its files flat or grouped by folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    #[default]
    List,
    Tree,
}

impl ViewMode {
    /// The stored value: `list` or `tree`.
    pub fn as_str(self) -> &'static str {
        match self {
            ViewMode::List => "list",
            ViewMode::Tree => "tree",
        }
    }

    /// A stored value; anything but `tree` reads as the list.
    pub fn parse(value: Option<&str>) -> ViewMode {
        if value == Some("tree") { ViewMode::Tree } else { ViewMode::List }
    }

    pub fn toggled(self) -> ViewMode {
        match self {
            ViewMode::List => ViewMode::Tree,
            ViewMode::Tree => ViewMode::List,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    /// `path` is the folder's repo-relative path; `name` its shown label, compacted.
    Dir { name: String, path: String, children: Vec<Node> },
    File { name: String, path: String },
}

impl Node {
    fn name(&self) -> &str {
        match self {
            Node::Dir { name, .. } | Node::File { name, .. } => name,
        }
    }
}

/// One shown row of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Folder {
        /// The folder's repo-relative path, the key of its collapsed state.
        path: String,
        /// The label: the folder's name, or a compacted chain (`src/renderer`).
        name: String,
        depth: usize,
        collapsed: bool,
        /// Every file under the folder, in tree order: what its actions act on.
        files: Vec<String>,
    },
    File {
        path: String,
        name: String,
        depth: usize,
    },
}

fn insert(children: &mut Vec<Node>, parent: &str, parts: &[&str], path: &str) {
    let [first, rest @ ..] = parts else { return };
    if rest.is_empty() {
        children.push(Node::File { name: (*first).to_owned(), path: path.to_owned() });
        return;
    }
    let dir_path = if parent.is_empty() { (*first).to_owned() } else { format!("{parent}/{first}") };
    let at = children.iter().position(|n| matches!(n, Node::Dir { path: p, .. } if *p == dir_path));
    let at = at.unwrap_or_else(|| {
        children.push(Node::Dir { name: (*first).to_owned(), path: dir_path.clone(), children: Vec::new() });
        children.len() - 1
    });
    if let Node::Dir { children, .. } = &mut children[at] {
        insert(children, &dir_path, rest, path);
    }
}

fn finish(nodes: &mut Vec<Node>) {
    for node in nodes.iter_mut() {
        if let Node::Dir { name, path, children } = node {
            // Compact a chain of single-folder folders into one row.
            while let [Node::Dir { .. }] = children.as_slice() {
                let Some(Node::Dir { name: child, path: child_path, children: grand }) = children.pop() else { break };
                *name = format!("{name}/{child}");
                *path = child_path;
                *children = grand;
            }
            finish(children);
        }
    }
    nodes.sort_by(|a, b| {
        let dir = |n: &Node| !matches!(n, Node::Dir { .. });
        dir(a).cmp(&dir(b)).then_with(|| a.name().to_lowercase().cmp(&b.name().to_lowercase())).then_with(|| a.name().cmp(b.name()))
    });
}

fn files_of(nodes: &[Node], out: &mut Vec<String>) {
    for node in nodes {
        match node {
            Node::Dir { children, .. } => files_of(children, out),
            Node::File { path, .. } => out.push(path.clone()),
        }
    }
}

fn flatten(nodes: &[Node], depth: usize, collapsed: &dyn Fn(&str) -> bool, out: &mut Vec<Row>) {
    for node in nodes {
        match node {
            Node::Dir { name, path, children } => {
                let shut = collapsed(path);
                let mut files = Vec::new();
                files_of(children, &mut files);
                out.push(Row::Folder { path: path.clone(), name: name.clone(), depth, collapsed: shut, files });
                if !shut {
                    flatten(children, depth + 1, collapsed, out);
                }
            }
            Node::File { name, path } => out.push(Row::File { path: path.clone(), name: name.clone(), depth }),
        }
    }
}

/// The shown rows of `paths` as a tree; `collapsed` says whether a folder (by its path) is shut.
pub fn rows<'a>(paths: impl IntoIterator<Item = &'a str>, collapsed: &dyn Fn(&str) -> bool) -> Vec<Row> {
    let mut nodes = Vec::new();
    for path in paths {
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        if parts.is_empty() {
            continue;
        }
        insert(&mut nodes, "", &parts, path);
    }
    finish(&mut nodes);
    let mut out = Vec::new();
    flatten(&nodes, 0, collapsed, &mut out);
    out
}

/// The files of `rows` in the order shown: a Shift-click range runs over these.
pub fn shown_files(rows: &[Row]) -> Vec<String> {
    rows.iter()
        .filter_map(|r| match r {
            Row::File { path, .. } => Some(path.clone()),
            Row::Folder { .. } => None,
        })
        .collect()
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
