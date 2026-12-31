//! An independent set of live tabs per space, within a single window.
use std::time::Instant;

use super::{Browser, Placement, TabId, TabManager, session_of, reopen_tabs};
use super::tools::Space;
use crate::config::Session;

impl Browser {
    pub(super) fn space_name(&self, space: &Space) -> String {
        if space.name.is_empty() {
            crate::i18n::t(&self.config.language, "chrome.mainSpace")
        } else {
            space.name.clone()
        }
    }

    pub(super) fn save_spaces(&self, session: &mut Session) {
        if !self.is_normal() || !cfg!(windows) { return; }
        session.space_id = Some(self.space_id);
        session.spaces = self.spaces.iter().map(|(&id, tabs)| {
            let mut item = session_of(tabs, self.restarting, false);
            item.space_id = Some(id);
            item
        }).collect();
    }

    pub(super) fn restore_spaces(&mut self, session: &mut Session) {
        if !self.is_normal() || !cfg!(windows) { return; }
        let current = session.space_id.unwrap_or(0);
        let known = |id| self.config.tools.spaces.iter().any(|s| s.id == id);
        self.space_id = if known(current) { current } else { 0 };
        for saved in std::mem::take(&mut session.spaces) {
            let Some(id) = saved.space_id.filter(|id| *id != self.space_id && known(*id)) else {
                session.tabs.extend(saved.tabs.into_iter().map(|mut tab| { tab.group = None; tab }));
                continue;
            };
            let mut tabs = TabManager::new();
            tabs.follow_ids(&self.tabs);
            if let Some(active) = reopen_tabs(&mut tabs, &saved, Instant::now()) {
                tabs.activate(active, Instant::now());
            }
            self.tabs.follow_ids(&tabs);
            self.spaces.insert(id, tabs);
        }
    }

    pub(super) fn create_space(&mut self, name: &str, icon: &str) {
        let name = crate::workspaces::clean_name(name);
        if name.is_empty() || self.config.tools.spaces.len() >= 32
            || self.config.tools.spaces.iter().any(|s| self.space_name(s).eq_ignore_ascii_case(&name)) { return; }
        let mut next = self.config.clone();
        let Some(id) = next.tools.next_space.checked_add(1) else { return };
        next.tools.next_space = id;
        next.tools.spaces.push(Space { id, name, icon: icon.chars().take(16).collect(), visible: true });
        self.apply_config(next);
        self.switch_space(id);
    }

    pub(super) fn edit_space(&mut self, id: u64, name: &str, icon: &str) {
        self.edit_space_id = None;
        let name = crate::workspaces::clean_name(name);
        if name.is_empty() || self.config.tools.spaces.iter().any(|s| s.id != id && self.space_name(s).eq_ignore_ascii_case(&name)) { return; }
        let mut next = self.config.clone();
        let Some(space) = next.tools.spaces.iter_mut().find(|s| s.id == id) else { return };
        space.name = name;
        space.icon = icon.chars().take(16).collect();
        self.apply_config(next);
    }

    pub(super) fn switch_space(&mut self, id: u64) {
        if self.space_id == id || !self.is_normal() || !self.config.tools.spaces.iter().any(|s| s.id == id) { return; }
        self.hide_overlay();
        self.close_extension_popup(false);
        self.leave_page_full_screen(None);
        self.pending_sleep.clear();
        let mut next = self.spaces.remove(&id).unwrap_or_default();
        next.follow_ids(&self.tabs);
        for tab in self.tabs.tabs() {
            self.views.set_tab_visible(tab.id, false, false);
        }
        let previous = std::mem::replace(&mut self.tabs, next);
        self.spaces.insert(self.space_id, previous);
        self.space_id = id;
        self.edit_space_id = None;
        self.views.set_split(self.tabs.split_view());
        self.tools_drawer = None;
        if let Some(front) = self.tabs.active_id().or_else(|| self.tabs.tabs().first().map(|tab| tab.id)) {
            self.activate_tab(front);
        } else {
            self.open_new_tab(Placement::End);
        }
        self.relayout();
        self.mark_changed();
    }

    pub(super) fn move_to_space(&mut self, tab: TabId, space: u64) {
        if space == self.space_id || !self.is_normal() || self.tabs.get(tab).is_none()
            || !self.config.tools.spaces.iter().any(|s| s.id == space) { return; }
        if self.tabs.is_in_split(tab) { self.exit_split_view(); }
        if self.tabs.len() == 1 { self.open_new_tab(Placement::End); }
        if self.find.tab == Some(tab) { self.close_find(); }
        self.pending_sleep.remove(&tab);
        self.views.set_tab_visible(tab, false, false);
        let target = self.spaces.entry(space).or_default();
        if let Some(act) = self.tabs.transfer_to(tab, target, Instant::now()) {
            self.apply_activation(act);
        }
        self.mark_changed();
    }

    pub(super) fn remove_space(&mut self, id: u64) {
        if id == 0 || id == self.space_id || !self.is_normal() { return; }
        // Keep the tabs, including pinned tabs, in the main space.
        if let Some(mut old) = self.spaces.remove(&id) {
            let target = if self.space_id == 0 { &mut self.tabs } else { self.spaces.entry(0).or_default() };
            while let Some(tab) = old.tabs().first().map(|t| t.id) {
                old.transfer_to(tab, target, Instant::now());
            }
        }
        let mut next = self.config.clone();
        next.tools.spaces.retain(|s| s.id != id);
        self.apply_config(next);
        self.mark_changed();
    }
}
