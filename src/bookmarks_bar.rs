//! What the bookmarks bar and the menus of its folders show, and in which order. Nothing here is
//! kept: a menu is made when somebody opens it.

use crate::storage::{Bookmark, BookmarkFolder};
use serde::{Deserialize, Serialize};

/// Stable identities let a drop survive intervening edits in another window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BarItem {
    Folder(i64),
    Bookmark(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BarTarget {
    Before(BarItem),
    After(BarItem),
    End,
    Into(i64),
}

#[derive(Debug, PartialEq)]
pub enum Entry<'a> {
    Folder(&'a BookmarkFolder),
    Bookmark(&'a Bookmark),
}

impl Entry<'_> {
    pub fn matches(&self, item: &BarItem) -> bool {
        match (self, item) {
            (Self::Folder(f), BarItem::Folder(id)) => f.id == *id,
            (Self::Bookmark(b), BarItem::Bookmark(url)) => b.url == *url,
            _ => false,
        }
    }

    pub fn parent(&self) -> Option<i64> {
        match self {
            Self::Folder(f) => f.parent_id,
            Self::Bookmark(b) => b.folder_id,
        }
    }

    pub fn bar_position(&self) -> Option<i64> {
        match self {
            Self::Folder(f) => f.bar_position,
            Self::Bookmark(b) => b.bar_position,
        }
    }
}

/// The default order is folders, then the bookmarks without one. The bar of another browser came
/// as a folder: what is in it is on the bar, and not the folder.
pub fn on_bar<'a>(folders: &'a [BookmarkFolder], bookmarks: &'a [Bookmark]) -> impl Iterator<Item = Entry<'a>> {
    let mut parents: Vec<_> = folders.iter().filter(|f| is_bar(f)).map(|f| Some(f.id)).collect();
    parents.push(None);
    ordered(entries(folders, bookmarks, parents))
}

fn ordered<'a>(entries: impl Iterator<Item = Entry<'a>>) -> std::vec::IntoIter<Entry<'a>> {
    let mut bar: Vec<_> = entries.collect();
    // Stable sorting preserves the original order of legacy and newly added entries.
    if bar.iter().any(|entry| entry.bar_position().is_some()) {
        bar.sort_by_key(|entry| entry.bar_position().unwrap_or(i64::MAX));
    }
    bar.into_iter()
}

/// What is right inside the folder `id`.
pub fn inside<'a>(folders: &'a [BookmarkFolder], bookmarks: &'a [Bookmark], id: i64) -> impl Iterator<Item = Entry<'a>> {
    ordered(entries(folders, bookmarks, vec![Some(id)]))
}

/// Each folder with the ones around it in its name ("Work / Rust"), in the order of the tree.
pub fn paths(folders: &[BookmarkFolder]) -> Vec<(i64, String)> {
    fn add(folders: &[BookmarkFolder], parent: Option<i64>, before: &str, out: &mut Vec<(i64, String)>) {
        for f in folders.iter().filter(|f| f.parent_id == parent) {
            let path = format!("{before}{}", f.name);
            out.push((f.id, path.clone()));
            add(folders, Some(f.id), &format!("{path} / "), out);
        }
    }
    let mut out = Vec::with_capacity(folders.len());
    add(folders, None, "", &mut out);
    out
}

pub(crate) fn is_bar(folder: &BookmarkFolder) -> bool {
    folder.is_toolbar && folder.imported && folder.parent_id.is_none()
}

fn entries<'a>(
    folders: &'a [BookmarkFolder],
    bookmarks: &'a [Bookmark],
    parents: Vec<Option<i64>>,
) -> impl Iterator<Item = Entry<'a>> {
    let inner = parents.clone();
    inner
        .into_iter()
        .flat_map(|parent| folders.iter().filter(move |f| f.parent_id == parent && !is_bar(f)))
        .map(Entry::Folder)
        .chain(bookmarks.iter().filter(move |b| parents.contains(&b.folder_id)).map(Entry::Bookmark))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: i64, name: &str, parent_id: Option<i64>, is_toolbar: bool, imported: bool) -> BookmarkFolder {
        BookmarkFolder { id, name: name.into(), parent_id, position: id, is_toolbar, imported, bar_position: None }
    }

    fn bookmark(title: &str, folder_id: Option<i64>) -> Bookmark {
        Bookmark { url: format!("https://{title}.test/"), title: title.into(), added_at: 0, favicon: None, folder_id, bar_position: None }
    }

    fn names<'a>(entries: impl Iterator<Item = Entry<'a>>) -> Vec<&'a str> {
        entries
            .map(|e| match e {
                Entry::Folder(f) => f.name.as_str(),
                Entry::Bookmark(b) => b.title.as_str(),
            })
            .collect()
    }

    #[test]
    fn every_bookmark_is_on_the_bar_or_in_a_folder_of_it() {
        let folders = [
            folder(1, "Bookmarks bar", None, true, true),
            folder(2, "Work", None, true, false),
            folder(3, "Other bookmarks", None, false, true),
            folder(4, "News", Some(1), false, true),
            folder(5, "Rust", Some(2), false, false),
        ];
        let bookmarks =
            [bookmark("loose", None), bookmark("imported", Some(1)), bookmark("crate", Some(5)), bookmark("job", Some(2))];
        assert_eq!(names(on_bar(&folders, &bookmarks)), ["News", "Work", "Other bookmarks", "loose", "imported"]);
        assert_eq!(names(inside(&folders, &bookmarks, 2)), ["Rust", "job"]);
        assert_eq!(names(inside(&folders, &bookmarks, 5)), ["crate"]);
        assert_eq!(names(inside(&folders, &bookmarks, 3)), [""; 0]);
        let paths: Vec<_> = paths(&folders).into_iter().map(|(_, path)| path).collect();
        assert_eq!(paths, ["Bookmarks bar", "Bookmarks bar / News", "Work", "Work / Rust", "Other bookmarks"]);
    }
}
