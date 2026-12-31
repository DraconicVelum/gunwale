//! Personal tools in the browser's own chrome. Only the chrome can invoke these actions.
use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use url::Url;
use super::{Browser, Placement};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tools {
    pub visible: bool,
    pub centered: bool,
    pub colored: bool,
    pub notifications: bool,
    pub pinned: bool,
    pub width: u32,
    pub enabled: Vec<String>,
    pub sites: BTreeMap<String, String>,
    pub board: Vec<(String, String)>,
    pub spaces: Vec<Space>,
    pub spaces_visible: bool,
    pub next_space: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Space {
    pub id: u64,
    pub name: String,
    pub icon: String,
    pub visible: bool,
}

impl Default for Tools {
    fn default() -> Self {
        Self {
            visible: true,
            centered: true,
            colored: true,
            notifications: true,
            pinned: false,
            width: 360,
            enabled: ["bookmarks", "history", "settings"]
                .into_iter().map(String::from).collect(),
            sites: BTreeMap::new(),
            board: Vec::new(),
            spaces: vec![Space { id: 0, name: String::new(), icon: "star".into(), visible: true }],
            next_space: 0,
            spaces_visible: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub enum ToolAction {
    Toggle { id: String },
    Show { visible: bool },
    Center { enabled: bool },
    Color { enabled: bool },
    Notifications { enabled: bool },
    Pin { enabled: bool },
    Resize { width: u32, #[serde(default)] preview: bool },
    Open { id: String },
    Drawer { id: String, edit: Option<i64> },
    Memory { on: bool },
    SleepTabs,
    SearchHistory { text: String },
    LibraryMenu { folder: Option<i64>, url: Option<String>, index: Option<usize>, x: f64, y: f64 },
    SaveFolder { id: i64, name: String, kind: String, address: Option<String> },
    RestoreTrash { id: i64, folder: bool },
    OpenEntry { url: String },
    ReopenEntry { index: usize, url: String },
    Download { id: String, command: String },
    Activate { id: u64 },
    CreateSpace { name: String, icon: String },
    EditSpace { id: u64, name: String, icon: String },
    ShowSpace { id: u64, visible: bool },
    ShowSpaces { visible: bool },
    RemoveSpace { id: u64 },
    SwitchSpace { id: u64 },
    SaveNotes { text: String },
    AddPin,
    RemovePin { index: usize },
    OpenPin { index: usize },
    AddSite { name: String, url: String },
    RemoveSite { name: String },
    Close,
    Reload,
    Visit,
    Extension { id: String },
}

pub fn origin(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.origin().ascii_serialization())
}

fn site_address(raw: &str) -> Option<String> {
    let url = Url::parse(raw.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty()
        || url.password().is_some() || crate::protocol::is_internal(url.as_str()) {
        return None;
    }
    Some(url.into())
}

const SITES: &[(&str, &str, &str)] = &[
    ("chatgpt", "ChatGPT", "https://chatgpt.com/"),
    ("gemini", "Gemini", "https://gemini.google.com/"),
    ("messenger", "Messenger", "https://www.messenger.com/"),
    ("whatsapp", "WhatsApp", "https://web.whatsapp.com/"),
    ("discord", "Discord", "https://discord.com/app"),
    ("telegram", "Telegram", "https://web.telegram.org/"),
    ("slack", "Slack", "https://slack.com/signin"),
    ("teams", "Teams", "https://teams.microsoft.com/"),
    ("instagram", "Instagram", "https://www.instagram.com/"),
    ("tiktok", "TikTok", "https://www.tiktok.com/"),
    ("x", "X", "https://x.com/"),
    ("bluesky", "Bluesky", "https://bsky.app/"),
    ("twitch", "Twitch", "https://www.twitch.tv/"),
    ("spotify", "Spotify", "https://open.spotify.com/"),
    ("music", "YouTube Music", "https://music.youtube.com/"),
    ("soundcloud", "SoundCloud", "https://soundcloud.com/"),
    ("deezer", "Deezer", "https://www.deezer.com/"),
    ("news", "Google News", "https://news.google.com/"),
];

impl Tools {
    fn site(&self, id: &str) -> Option<(String, String)> {
        if let Some(name) = id.strip_prefix("site:") {
            return Some((name.into(), site_address(self.sites.get(name)?)?));
        }
        let (_, title, address) = SITES.iter().find(|(key, _, _)| *key == id)?;
        Some((title.to_string(), address.to_string()))
    }

    fn toggle(&mut self, id: &str) {
        if let Some(index) = self.enabled.iter().position(|v| v == id) {
            self.enabled.remove(index);
        } else if self.enabled.len() < 128 && id.len() <= 160 {
            self.enabled.push(id.into());
        }
    }
}

impl Browser {
    fn search_sidebar_history(&mut self, text: String) {
        self.queries.retain(|_, target| *target != super::QueryTarget::SidebarHistory);
        self.query(super::QueryTarget::SidebarHistory, crate::storage::Query::History {
            text: text.chars().take(256).collect(), limit: 100, offset: 0,
        });
    }

    fn sidebar_library(&self) -> Value {
        match self.tools_drawer.as_deref() {
            Some("history") => json!({
                "entries": self.sidebar_history.iter().map(|e| json!({
                    "title":e.title, "url":e.url, "time":e.last_visit,
                    "icon":e.favicon.as_deref().map(crate::protocol::favicon_url)
                })).collect::<Vec<_>>(),
                "closed": self.tabs.closed_tabs().iter().rev().take(10).enumerate().map(|(index,t)| json!({
                    "index":index,
                    "title":t.title, "url":t.url
                })).collect::<Vec<_>>()
            }),
            Some("bookmarks") => json!({
                "folders": self.folders_with_colors(),
                "trash": self.sidebar_trash, "quick": self.config.quick_links,
                "entries": self.bookmarks.iter().map(|b| json!({
                    "title":b.title, "url":b.url, "folderId":b.folder_id, "icon":self.bookmark_icon(b)
                })).collect::<Vec<_>>()
            }),
            Some("downloads") => json!({"entries":self.download_items()}),
            Some("tabs") => json!({
                "entries": self.tabs.tabs().iter().map(|t| json!({
                    "id":t.id, "title":t.title, "url":t.url, "pinned":t.pinned,
                    "icon":t.favicon.as_deref().map(crate::protocol::favicon_url)
                })).collect::<Vec<_>>()
            }),
            _ => Value::Null,
        }
    }

    pub(super) fn tools_state(&self, url: &str) -> Value {
        if !self.is_normal() || !cfg!(windows) || !self.config.tools.visible {
            return Value::Null;
        }
        let tools = &self.config.tools;
        let site = if matches!(self.tools_drawer.as_deref(), Some("board")) {
            origin(url)
        } else { None };
        let workspaces = &tools.spaces;
        let extensions = if self.shows_extensions() && (matches!(self.tools_drawer.as_deref(), Some("setup" | "addons"))
            || tools.enabled.iter().any(|id| id.starts_with("ext:"))) {
            self.sidebar_extensions()
        } else {
            json!([])
        };
        let open = self.views.tool_site();
        json!({
            "visible": tools.visible, "centered": tools.centered, "colored": tools.colored,
            "notifications": tools.notifications, "pinned": tools.pinned, "enabled": tools.enabled,
            "sites": tools.sites.keys().collect::<Vec<_>>(),
            "services": if self.tools_drawer.as_deref() == Some("setup") {
                SITES.iter().map(|(id,name,_)| (id,name)).collect::<Vec<_>>()
            } else {
                SITES.iter().filter(|(id,_,_)| tools.enabled.iter().any(|key| key == id))
                    .map(|(id,name,_)| (id,name)).collect::<Vec<_>>()
            },
            "spacesVisible": tools.spaces_visible,
            "workspaces": workspaces.iter().map(|s| json!({
                "id": s.id, "name": self.space_name(s), "icon": s.icon, "visible": s.visible || s.id == self.space_id,
                "count": if s.id == self.space_id { self.tabs.len() } else { self.spaces.get(&s.id).map_or(0, |t| t.len()) },
            })).collect::<Vec<_>>(), "current": self.space_id, "edit": self.edit_space_id, "extensions": extensions,
            "site": site, "open": open,
            "panelWidth": self.layout().tool_width, "drawer": self.tools_drawer,
            "library": self.sidebar_library(),
            "badges": if tools.notifications { Some(&self.tool_badges) } else { None },
            "board": if self.tools_drawer.as_deref() == Some("board") { Some(&tools.board) } else { None },
            "notes": if self.tools_drawer.as_deref() == Some("notes") { Some(&self.notes_text) } else { None },
        })
    }

    pub(super) fn tool_action(&mut self, action: ToolAction) {
        if !self.is_normal() || !cfg!(windows) { return; }
        self.hide_overlay();
        if let ToolAction::Resize { width, preview: true } = action {
            self.preview_width = Some(width.clamp(240, 1500));
            self.relayout();
            self.chrome_dirty = true;
            return;
        }
        let mut next = self.config.clone();
        let tools = &mut next.tools;
        match action {
            ToolAction::Toggle { id } => tools.toggle(&id),
            ToolAction::Show { visible } => {
                if !visible { self.preview_width = None; }
                tools.visible = visible;
            }
            ToolAction::Center { enabled } => tools.centered = enabled,
            ToolAction::Color { enabled } => tools.colored = enabled,
            ToolAction::Notifications { enabled } => tools.notifications = enabled,
            ToolAction::Pin { enabled } => tools.pinned = enabled,
            ToolAction::Resize { width, .. } => {
                let width = width.clamp(240, 1500);
                self.preview_width = None;
                if tools.width == width {
                    self.relayout();
                    self.chrome_dirty = true;
                    return;
                }
                tools.width = width;
            }
            ToolAction::AddSite { name, url } => {
                let name = name.trim().chars().take(48).collect::<String>();
                if name.is_empty() || tools.sites.len() >= 48 { return; }
                let Some(url) = site_address(&url) else { return };
                tools.sites.insert(name.clone(), url);
                let id = format!("site:{name}");
                if !tools.enabled.contains(&id) { tools.toggle(&id); }
            }
            ToolAction::RemoveSite { name } => {
                tools.sites.remove(&name);
                tools.enabled.retain(|id| id != &format!("site:{name}"));
            }
            ToolAction::Memory { on } => next.performance.memory_saver = on,
            ToolAction::SleepTabs => { self.sleep_inactive_now(); return; }
            ToolAction::LibraryMenu { folder,url,index,x,y } => {
                if matches!(self.tools_drawer.as_deref(), Some("bookmarks" | "history")) {
                    self.library_menu(folder,url.as_deref(),index,x,y);
                }
                return;
            }
            ToolAction::RestoreTrash { id, folder } => {
                if self.tools_drawer.as_deref()==Some("bookmarks")
                    && self.sidebar_trash.iter().any(|e| e.id==id && e.folder==folder) {
                    self.storage.send(crate::storage::Job::RestoreTrash { id,folder });
                }
                return;
            }
            ToolAction::SaveFolder { id,name,kind,address } => {
                if self.tools_drawer.as_deref()!=Some("bookmarks") || name.trim().is_empty()
                    || (id > 0 && !self.bookmark_folders.iter().any(|f| f.id==id)) { return; }
                let parent = Some(id).filter(|id| *id>0);
                match kind.as_str() {
                    "libraryRename" if id>0 => self.rename_bookmark_folder(id,&name),
                    "libraryCreate" => self.create_bookmark_folder(&name,parent,id==0),
                    "librarySite" => {
                        if let Some(url) = address.as_deref().and_then(site_address) {
                            self.add_bookmark(&url,&name);
                            self.move_bookmark_to_folder(&url,parent);
                        }
                    }
                    _ => {}
                }
                return;
            }
            ToolAction::SearchHistory { text } => {
                if self.tools_drawer.as_deref() == Some("history") { self.search_sidebar_history(text); }
                return;
            }
            ToolAction::Activate { id } => {
                if self.tools_drawer.as_deref() == Some("tabs") { self.activate_tab(id); }
                return;
            }
            ToolAction::ReopenEntry { index, url } => {
                if self.tools_drawer.as_deref() == Some("history")
                    && self.tabs.closed_tabs().iter().rev().nth(index).is_some_and(|tab| tab.url == url)
                    && let Some(id) = self.tabs.reopen_closed_at(index, std::time::Instant::now())
                {
                    self.refresh_favicon(id);
                    self.activate_tab(id);
                }
                return;
            }
            ToolAction::Download { id, command } => {
                if self.tools_drawer.as_deref() == Some("downloads") {
                    match command.as_str() {
                        "open" => self.open_download(&id, false),
                        "reveal" => self.open_download(&id, true),
                        "pause" => self.pause_download(&id),
                        "resume" => self.resume_download(&id),
                        _ => {}
                    }
                }
                return;
            }
            ToolAction::OpenEntry { url } => {
                let allowed = match self.tools_drawer.as_deref() {
                    Some("history") => self.sidebar_history.iter().any(|e| e.url == url),
                    Some("bookmarks") => self.bookmark_urls.contains(&url) || self.config.quick_links.iter().any(|link| link.url==url),
                    _ => false,
                };
                if allowed && crate::navigation::normalize_url(&url).is_some() {
                    self.open_tab(&url, Placement::AfterActive);
                }
                return;
            }
            ToolAction::SaveNotes { text } => { self.save_notes(&text); return; }
            ToolAction::AddPin => {
                if let Some(tab) = self.tabs.active()
                    && let Some(url) = site_address(&tab.url)
                    && !tools.board.iter().any(|(_, address)| address == &url)
                    && tools.board.len() < 250 {
                    tools.board.push((tab.title.chars().take(120).collect(), url));
                }
            }
            ToolAction::RemovePin { index } => {
                if index < tools.board.len() { tools.board.remove(index); }
            }
            ToolAction::OpenPin { index } => {
                if let Some(url) = tools.board.get(index).and_then(|(_, url)| site_address(url)) {
                    self.open_tab(&url, Placement::End);
                }
                return;
            }
            ToolAction::SwitchSpace { id } => { self.switch_space(id); return; }
            ToolAction::CreateSpace { name, icon } => { self.create_space(&name, &icon); return; }
            ToolAction::EditSpace { id, name, icon } => { self.edit_space(id, &name, &icon); return; }
            ToolAction::ShowSpaces { visible } => tools.spaces_visible = visible,
            ToolAction::ShowSpace { id, visible } => {
                if id == self.space_id { return; }
                if let Some(space) = tools.spaces.iter_mut().find(|space| space.id == id) { space.visible = visible; }
            }
            ToolAction::RemoveSpace { id } => { self.edit_space_id = None; self.remove_space(id); return; }
            ToolAction::Drawer { id, edit } => {
                self.edit_space_id = if id == "setup" { edit } else { None };
                if !matches!(id.as_str(), "setup" | "addons" | "player" | "notes" | "board" | "history" | "bookmarks" | "tabs" | "downloads") {
                    return;
                }
                self.views.close_tool_site();
                self.tools_drawer = (edit.is_some() || self.tools_drawer.as_ref() != Some(&id)).then_some(id);
                self.sidebar_history.clear();
                self.sidebar_trash.clear();
                if self.tools_drawer.as_deref() == Some("history") { self.search_sidebar_history(String::new()); }
                if self.tools_drawer.as_deref() == Some("bookmarks") {
                    self.query(super::QueryTarget::SidebarTrash, crate::storage::Query::BookmarkTrash);
                }
                if self.tools_drawer.as_deref() == Some("downloads") {
                    self.query(super::QueryTarget::DownloadsPopover, crate::storage::Query::Downloads {
                        limit: super::pages::DOWNLOADS_PAGE,
                    });
                }
                if self.tools_drawer.as_deref() == Some("notes") && self.notes_text.is_empty() {
                    self.notes_text = std::fs::read_to_string(self.paths.notes_file()).unwrap_or_default();
                }
                self.relayout();
                self.chrome_dirty = true;
                return;
            }
            ToolAction::Open { id } => {
                self.sidebar_history.clear();
                self.sidebar_trash.clear();
                self.edit_space_id = None;
                self.tools_drawer = None;
                if self.views.tool_site().is_some_and(|(key, _)| key == id) {
                    self.views.close_tool_site();
                } else if let Some((title, url)) = tools.site(&id) {
                    let url = self.preprocess_navigation_url(&url).0;
                    if let Err(e) = self.views.open_tool_site(id, title, &url, &self.config.privacy) {
                        tracing::warn!("sidebar: {e}");
                        self.open_tab(&url, Placement::End);
                    }
                }
                self.relayout();
                self.chrome_dirty = true;
                return;
            }
            ToolAction::Close => {
                self.sidebar_history.clear();
                self.sidebar_trash.clear();
                self.edit_space_id = None;
                self.tools_drawer = None;
                self.views.close_tool_site();
                self.relayout();
                self.chrome_dirty = true;
                return;
            }
            ToolAction::Reload => { self.views.reload_tool_site(); return; }
            ToolAction::Extension { id } => {
                self.run_extension(&id, Some((380.0, 100.0)));
                return;
            }
            ToolAction::Visit => {
                if let Some(address) = self.views.tool_address() {
                    self.open_tab(&address, Placement::End);
                }
                return;
            }
        }
        self.apply_config(next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_shortcuts_are_independent() {
        let mut tools = Tools::default();
        tools.toggle("music");
        assert!(tools.enabled.iter().any(|key| key == "music"));
        assert!(!tools.enabled.iter().any(|key| key == "spotify"));
        assert_ne!(tools.site("music"), tools.site("spotify"));
    }

    #[test]
    fn custom_sites_need_a_web_address_without_credentials() {
        assert!(site_address("https://example.org/").is_some());
        assert!(site_address("file:///example").is_none());
        assert!(site_address("https://user@example.org/").is_none());
    }
}
