use crate::scan::Entry;
use crate::treemap::{self, Rect};
use std::fs;

pub struct App {
    pub root: Entry,
    pub path: Vec<usize>,
    pub cursor: usize,
    pub rects: Vec<Rect>,
    pub confirm_delete: bool,
    pub message: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new(root: Entry) -> Self {
        App {
            root,
            path: Vec::new(),
            cursor: 0,
            rects: Vec::new(),
            confirm_delete: false,
            message: None,
            should_quit: false,
        }
    }

    pub fn current(&self) -> &Entry {
        node(&self.root, &self.path)
    }

    pub fn current_mut(&mut self) -> &mut Entry {
        node_mut(&mut self.root, &self.path)
    }

    pub fn selected(&self) -> Option<&Entry> {
        self.rects
            .get(self.cursor)
            .and_then(|r| self.current().children.get(r.index))
    }

    pub fn refresh_layout(&mut self, w: f64, h: f64) {
        self.rects = treemap::layout(&self.current().children, 0.0, 0.0, w, h);
        if self.cursor >= self.rects.len() {
            self.cursor = self.rects.len().saturating_sub(1);
        }
    }

    pub fn move_cursor(&mut self, delta: i32) {
        if self.rects.is_empty() {
            return;
        }
        let n = self.rects.len() as i32;
        let mut c = self.cursor as i32 + delta;
        c = ((c % n) + n) % n;
        self.cursor = c as usize;
    }

    pub fn enter(&mut self) {
        if let Some(r) = self.rects.get(self.cursor) {
            let idx = r.index;
            if self
                .current()
                .children
                .get(idx)
                .map(|e| e.is_dir)
                .unwrap_or(false)
            {
                self.path.push(idx);
                self.cursor = 0;
            }
        }
    }

    pub fn back(&mut self) {
        if !self.path.is_empty() {
            self.path.pop();
            self.cursor = 0;
        }
    }

    pub fn request_delete(&mut self) {
        if self.selected().is_some() {
            self.confirm_delete = true;
        }
    }

    pub fn cancel_delete(&mut self) {
        self.confirm_delete = false;
    }

    pub fn confirm_and_delete(&mut self) {
        self.confirm_delete = false;
        let Some(r) = self.rects.get(self.cursor).copied() else {
            return;
        };
        let Some(entry) = self.current().children.get(r.index).cloned() else {
            return;
        };

        let result = if entry.is_dir {
            fs::remove_dir_all(&entry.path)
        } else {
            fs::remove_file(&entry.path)
        };

        match result {
            Ok(()) => {
                self.current_mut().children.remove(r.index);
                fixup_sizes(&mut self.root);
                self.message = Some(format!("deleted {}", entry.name));
            }
            Err(e) => {
                self.message = Some(format!("delete failed: {}", e));
            }
        }
    }
}

fn node<'a>(root: &'a Entry, path: &[usize]) -> &'a Entry {
    let mut cur = root;
    for &i in path {
        cur = &cur.children[i];
    }
    cur
}

fn node_mut<'a>(root: &'a mut Entry, path: &[usize]) -> &'a mut Entry {
    let mut cur = root;
    for &i in path {
        cur = &mut cur.children[i];
    }
    cur
}

fn fixup_sizes(e: &mut Entry) -> u64 {
    if !e.is_dir {
        return e.size;
    }
    let total: u64 = e.children.iter_mut().map(fixup_sizes).sum();
    e.size = total;
    total
}

pub fn breadcrumb(app: &App) -> String {
    let mut parts = vec![app.root.name.clone()];
    let mut cur = &app.root;
    for &i in &app.path {
        cur = &cur.children[i];
        parts.push(cur.name.clone());
    }
    parts.join(" / ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::Entry;
    use std::path::PathBuf;

    fn dir(name: &str, children: Vec<Entry>) -> Entry {
        let size = children.iter().map(|c| c.size).sum();
        Entry {
            name: name.to_string(),
            path: PathBuf::from(name),
            is_dir: true,
            size,
            children,
        }
    }

    fn file(name: &str, size: u64) -> Entry {
        Entry {
            name: name.to_string(),
            path: PathBuf::from(name),
            is_dir: false,
            size,
            children: Vec::new(),
        }
    }

    #[test]
    fn navigation_enters_and_backs_out() {
        let root = dir("root", vec![dir("sub", vec![file("a.txt", 10)])]);
        let mut app = App::new(root);
        app.refresh_layout(20.0, 10.0);
        app.enter();
        assert_eq!(app.path, vec![0]);
        assert_eq!(app.current().name, "sub");
        app.back();
        assert!(app.path.is_empty());
    }

    #[test]
    fn fixup_sizes_propagates_up_after_removal() {
        let root = dir(
            "root",
            vec![dir("sub", vec![file("a.txt", 10), file("b.txt", 20)])],
        );
        assert_eq!(root.size, 30);
        let mut app = App::new(root);
        app.refresh_layout(20.0, 10.0);
        app.path.push(0);
        app.cursor = 0;
        app.refresh_layout(20.0, 10.0);

        app.current_mut().children.remove(0);
        fixup_sizes(&mut app.root);

        assert_eq!(app.root.children[0].size, 20);
        assert_eq!(app.root.size, 20);
    }

    #[test]
    fn cursor_wraps_around() {
        let root = dir("root", vec![file("a", 10), file("b", 10), file("c", 10)]);
        let mut app = App::new(root);
        app.refresh_layout(20.0, 10.0);
        app.cursor = 0;
        app.move_cursor(-1);
        assert_eq!(app.cursor, app.rects.len() - 1);
    }
}
