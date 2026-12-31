//! Menus for the bookmark tree and the history sidebar. Only stored addresses
//! and existing folders can be used as destinations.
use super::{Browser, Placement, UserEvent, is_web};
use crate::storage::Job;
use serde_json::{Value, json};

impl Browser {
    fn library_row(&self, label: &str, action: &str, url: Option<&str>, folder: Option<i64>) -> Value {
        json!({"label":crate::i18n::t(&self.config.language, label), "action":action,
            "url":url, "value":folder.map(|id| id.to_string())})
    }

    fn library_urls(&self, folder: Option<i64>, url: Option<&str>) -> Vec<String> {
        if let Some(url) = url {
            if is_web(url)
                && (self.bookmark_urls.contains(url)
                    || self.sidebar_history.iter().any(|e| e.url == url)
                    || self.config.quick_links.iter().any(|e| e.url == url))
            {
                return vec![url.to_owned()];
            }
            return Vec::new();
        }
        let Some(id) = folder else { return Vec::new() };
        if id == -2 {
            return self.config.quick_links.iter().filter(|q| is_web(&q.url)).map(|q| q.url.clone()).collect();
        }
        let mut ids = std::collections::BTreeSet::new();
        if id > 0 {
            ids.insert(id);
        }
        for f in &self.bookmark_folders {
            let other = f.imported && !f.is_toolbar;
            if f.parent_id.is_none() && ((id == 0 && !other) || (id == -1 && other)) {
                ids.insert(f.id);
            }
        }
        let mut pending = ids.iter().copied().collect::<Vec<_>>();
        while let Some(parent) = pending.pop() {
            for f in &self.bookmark_folders {
                if f.parent_id == Some(parent) && ids.insert(f.id) {
                    pending.push(f.id);
                }
            }
        }
        self.bookmarks
            .iter()
            .filter(|b| is_web(&b.url) && b.folder_id.map_or(id == 0, |f| ids.contains(&f)))
            .map(|b| b.url.clone())
            .collect()
    }

    pub(super) fn library_menu(
        &mut self,
        folder: Option<i64>,
        url: Option<&str>,
        index: Option<usize>,
        x: f64,
        y: f64,
    ) {
        if !self.is_normal() {
            return;
        }
        let history = folder.is_none() && self.tools_drawer.as_deref() == Some("history");
        let row = |label, action| self.library_row(label, action, url, folder);
        let sep = json!({"type":"separator"});
        if let Some(index) = index {
            if !history || self.tabs.closed_tabs().iter().rev().nth(index).is_none_or(|t| Some(t.url.as_str()) != url) {
                return;
            }
            let mut restore = row("contextMenu.reopenClosedTab", "libraryRestore");
            let mut discard = row("contextMenu.discardClosed", "libraryDiscard");
            restore["value"] = json!(index.to_string());
            discard["value"] = json!(index.to_string());
            self.show_context_menu(x, y, json!([restore, sep, discard]));
            return;
        }
        let mut items = Vec::new();
        let is_folder = folder.is_some();
        let mut editing = Vec::new();
        if let Some(id) = folder {
            if id < -2 || (id > 0 && !self.bookmark_folders.iter().any(|f| f.id == id)) {
                return;
            }
            if id > 0 {
                editing.push(row("bookmarks.renameFolder", "libraryRename"));
            }
            if id != -2 {
                editing.push(row("bookmarks.newFolder", "libraryCreate"));
                if id > 0 {
                    editing.push(row("contextMenu.trash", "libraryTrash"));
                    editing.push(self.folder_palette(id));
                }
                editing.push(sep.clone());
                editing.push(row("contextMenu.sortNames", "librarySort"));
                editing.push(sep.clone());
            }
        } else if let Some(url) = url {
            if history && !self.sidebar_history.iter().any(|e| e.url == url) {
                return;
            }
            if !history && self.bookmark_urls.contains(url) {
                editing.push(row("overlay.bookmarkEdit", "editBookmark"));
                editing.push(row("contextMenu.trash", "libraryTrash"));
                editing.push(sep.clone());
            } else if !history && !self.config.quick_links.iter().any(|e| e.url == url) {
                return;
            }
        } else {
            return;
        }
        let available = !self.library_urls(folder, url).is_empty();
        let mut open = vec![
            row(if is_folder { "contextMenu.openAllTabs" } else { "contextMenu.openLinkNewTab" }, "libraryTabs"),
            row(if is_folder { "contextMenu.openAllWindow" } else { "contextMenu.openWindow" }, "libraryWindow"),
            row(if is_folder { "contextMenu.openAllPrivate" } else { "contextMenu.openLinkPrivate" }, "libraryPrivate"),
        ];
        if cfg!(windows) {
            let targets = self
                .config
                .tools
                .spaces
                .iter()
                .map(|space| {
                    let mut item = row("contextMenu.moveToSpace", "librarySpace");
                    item["label"] = json!(self.space_name(space));
                    item["value"] = json!(format!("{}:{}", space.id, folder.unwrap_or(-3)));
                    item
                })
                .collect::<Vec<_>>();
            open.push(json!({"label":crate::i18n::t(&self.config.language,if is_folder {
                "contextMenu.openAllSpace"
            } else {"contextMenu.openSpace"}), "submenu":targets}));
        }
        for item in &mut open {
            item["disabled"] = json!(!available);
        }
        if history {
            open.push(sep.clone());
            open.push(row("contextMenu.copyLink", "copyLink"));
            let mut save = row("contextMenu.saveLink", "savePageAs");
            save["disabled"] = json!(!available);
            open.push(save);
            let mut bookmark = row("contextMenu.bookmarkTab", "libraryAdd");
            bookmark["disabled"] = json!(!available || url.is_some_and(|u| self.bookmark_urls.contains(u)));
            open.push(bookmark);
        }
        if is_folder && self.tools_drawer.as_deref() != Some("bookmarks") {
            items.extend(open);
            items.push(sep.clone());
            items.extend(editing);
            items.push(row("contextMenu.addSite", "librarySite"));
            items.push(row("contextMenu.manageBookmarks", "manageBookmarks"));
            items.push(row("contextMenu.hideBar", "libraryHideBar"));
        } else {
            items.extend(editing);
            items.extend(open);
        }
        if !history && let Some(url) = url.filter(|u| self.bookmark_urls.contains(*u)) {
            self.overlay.bar_bookmark = Some((url.to_owned(), x, y));
        }
        self.show_context_menu(x, y, json!(items));
    }

    pub(super) fn library_action(&mut self, action: &str, value: Option<&str>, url: Option<&str>) {
        if !self.is_normal() {
            return;
        }
        let id = value.and_then(|v| v.parse::<i64>().ok());
        match action {
            "libraryHideBar" => {
                let mut next = self.config.clone();
                next.appearance.bookmarks_bar_mode = crate::config::BookmarksBarMode::Never;
                self.apply_config(next);
            }
            "libraryTrash" => {
                if let Some(id) = id.filter(|id| self.bookmark_folders.iter().any(|f| f.id == *id)) {
                    self.storage.send(Job::TrashFolder { id });
                } else if let Some(url) = url.filter(|u| self.bookmark_urls.contains(*u)) {
                    self.storage.send(Job::TrashBookmark { url: url.into() });
                }
            }
            "librarySort" => self.storage.send(Job::SortBookmarks { parent: id.filter(|id| *id > 0) }),
            "libraryRename" | "libraryCreate" | "librarySite" => {
                let Some(id) = id else { return };
                if !self.config.tools.visible {
                    self.open_internal(crate::protocol::InternalPage::Bookmarks);
                    return;
                }
                if self.tools_drawer.as_deref() != Some("bookmarks") {
                    self.tool_action(super::tools::ToolAction::Drawer { id: "bookmarks".into(), edit: None });
                    self.flush();
                }
                self.views.eval_chrome(&format!("window.mbTools.editFolder({id},{});", json!(action)));
            }
            "libraryRestore" | "libraryDiscard" => {
                if let Some(index) = value.and_then(|v| v.parse::<usize>().ok())
                    && self.tabs.closed_tabs().iter().rev().nth(index).is_some_and(|t| Some(t.url.as_str()) == url)
                {
                    if action == "libraryDiscard" {
                        self.tabs.discard_closed_at(index);
                    } else if let Some(tab) = self.tabs.reopen_closed_at(index, std::time::Instant::now()) {
                        self.refresh_favicon(tab);
                        self.activate_tab(tab);
                    }
                    self.chrome_dirty = true;
                }
            }
            "libraryAdd" => {
                if let Some(entry) = self.sidebar_history.iter().find(|e| Some(e.url.as_str()) == url && is_web(&e.url))
                {
                    let (url, title) = (entry.url.clone(), entry.title.clone());
                    self.add_bookmark(&url, &title);
                }
            }
            "libraryTabs" | "libraryWindow" | "libraryPrivate" | "librarySpace" => {
                let mut folder = id;
                if action == "librarySpace" {
                    let Some((space, f)) = value.and_then(|v| v.split_once(':')) else { return };
                    let Ok(space) = space.parse::<u64>() else { return };
                    if !self.config.tools.spaces.iter().any(|s| s.id == space) {
                        return;
                    }
                    folder = f.parse().ok();
                    let urls = self.library_urls(folder, url);
                    if urls.is_empty() {
                        return;
                    }
                    self.switch_space(space);
                    self.open_library_tabs(urls);
                    return;
                }
                let urls = self.library_urls(folder, url);
                if urls.is_empty() {
                    return;
                }
                match action {
                    "libraryPrivate" => {
                        let _ = self.proxy.send_event(UserEvent::OpenPrivateWindow { urls });
                    }
                    "libraryWindow" => {
                        let session = crate::config::Session {
                            restart: true,
                            tabs: urls
                                .into_iter()
                                .map(|url| crate::config::SessionTab { url, ..Default::default() })
                                .collect(),
                            ..Default::default()
                        };
                        self.open_windows(vec![session]);
                    }
                    _ => self.open_library_tabs(urls),
                }
            }
            _ => {}
        }
    }

    fn open_library_tabs(&mut self, urls: Vec<String>) {
        let mut first = None;
        for url in urls {
            let id = self.add_tab(&url, Placement::End);
            first.get_or_insert(id);
        }
        if let Some(id) = first {
            self.activate_tab(id);
            self.mark_changed();
        }
    }
}
