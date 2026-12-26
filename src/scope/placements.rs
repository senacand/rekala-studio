// SPDX-License-Identifier: MPL-2.0
//! Enumerate visible uses, not just the immediate parents. For example a
//! nested clip in a reused Scene may be audible in two different edits.
use super::*;
use std::collections::{HashMap, HashSet};

pub struct Placement<'a> {
    pub scope: Scope,
    pub scene: &'a Source,
    pub parents: String,
    pub label: &'a str,
}

struct Index<'a> {
    links: HashMap<&'a str, Vec<(&'a Layer, &'a Source)>>,
    roots: Vec<&'a Source>,
    ancestors: Option<HashSet<&'a str>>,
    remaining: std::cell::Cell<usize>,
}
impl<'a> Index<'a> {
    fn new(p: &'a Project, filter: Option<&'a str>) -> Self {
        let sources: HashMap<_, _> = p
            .sources
            .iter()
            .filter(|s| !s.is_set)
            .map(|s| (s.id.as_str(), s.as_ref()))
            .collect();
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut links: HashMap<_, Vec<_>> = HashMap::new();
        for sc in p.sources.iter().filter(|s| !s.is_set) {
            for l in &sc.layers {
                if (l.kind == "scene" || l.displays_scene())
                    && let Some(&source) = sources.get(l.source.as_str())
                {
                    links
                        .entry(sc.id.as_str())
                        .or_default()
                        .push((l.as_ref(), source));
                    parents
                        .entry(source.id.as_str())
                        .or_default()
                        .push(sc.id.as_str());
                }
            }
        }
        // The first Scene is an independent timeline even when it is also
        // linked into a short. Other parentless Scenes have their own clocks.
        let roots = p
            .sources
            .iter()
            .filter(|s| !s.is_set)
            .enumerate()
            .filter(|(i, s)| *i == 0 || !parents.contains_key(s.id.as_str()))
            .map(|(_, s)| s.as_ref())
            .collect();
        let ancestors = filter.map(|id| {
            let mut queue = vec![id];
            let mut seen = HashSet::new();
            while let Some(id) = queue.pop() {
                if seen.insert(id)
                    && let Some(p) = parents.get(id)
                {
                    queue.extend(p.iter().copied())
                }
            }
            seen
        });
        Self {
            links,
            ancestors,
            roots,
            remaining: std::cell::Cell::new(32768),
        }
    }
    fn accepts(&self, id: &str) -> bool {
        self.ancestors.as_ref().is_none_or(|s| s.contains(id))
    }
    fn collect(
        &self,
        at: &Scope,
        path: &mut Vec<&'a str>,
        filter: Option<&str>,
        result: &mut Vec<Placement<'a>>,
    ) {
        let Some(links) = self.links.get(at.source.as_str()) else {
            return;
        };
        for &(layer, sc) in links {
            if self.remaining.get() == 0 || filter.is_some() && result.len() >= 512 {
                break;
            }
            if !self.accepts(&sc.id) {
                continue;
            }
            self.remaining.set(self.remaining.get() - 1);
            let Ok(child) = at.child(layer, sc) else {
                continue;
            };
            if filter != Some(&sc.id) {
                path.push(&sc.name);
                self.collect(&child, path, filter, result);
                path.pop();
            }
            if filter.is_none() || filter == Some(&sc.id) {
                result.push(Placement {
                    scope: child,
                    scene: sc,
                    parents: path.join("  ›  "),
                    label: &layer.name,
                });
            }
        }
    }
}

impl Project {
    pub fn scene_placements(&self, id: &str) -> Vec<Placement<'_>> {
        let Some(target) = self.source(id) else {
            return vec![];
        };
        let index = Index::new(self, Some(&target.id));
        let mut result = vec![];
        for &root in &index.roots {
            if index.accepts(&root.id) {
                index.collect(
                    &Scope::root(root),
                    &mut vec![&root.name],
                    Some(&target.id),
                    &mut result,
                );
            }
        }
        result.sort_by_key(|p| p.scope.first);
        result
    }

    pub fn navigable_scenes(&self) -> Vec<Placement<'_>> {
        let index = Index::new(self, None);
        let mut result = vec![];
        for &root in &index.roots {
            let at = Scope::root(root);
            result.push(Placement {
                scope: at.clone(),
                scene: root,
                parents: String::new(),
                label: "",
            });
            let start = result.len();
            index.collect(&at, &mut vec![&root.name], None, &mut result);
            result[start..].sort_by_key(|p| p.scope.first);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn link(
        p: &mut Project,
        lib: &Catalog,
        owner: &str,
        child: &str,
        at: i32,
        len: i32,
        offset: i32,
    ) -> Result<String> {
        let mut layer = p.create_layer(lib, p.source(owner).context("Parent")?, "scene", "", "", child)?;
        layer.start = at;
        layer.length = len;
        layer.offset = f64::from(offset);
        let id = layer.id.clone();
        p.source_mut(owner)?.insert(layer);
        Ok(id)
    }
    #[test]
    fn picker_follows_nested_trims_and_uses_the_selected_parent_clock() -> Result<()> {
        let lib = Arc::new(Catalog::load()?);
        let mut p = Project::blank("Picker");
        let main = p.add_source(&lib, "Movie", false, 600)?;
        let mid = p.add_source(&lib, "Edition", false, 360)?;
        let leaf = p.add_source(&lib, "Title", false, 180)?;
        let short = p.add_source(&lib, "Short", false, 90)?;
        let a = link(&mut p, &lib, &main, &mid, 90, 100, 65)?;
        let b = link(&mut p, &lib, &main, &mid, 360, 60, 20)?;
        link(&mut p, &lib, &main, &mid, 460, 40, 170)?;
        link(&mut p, &lib, &short, &mid, 20, 70, 80)?;
        let inner = link(&mut p, &lib, &mid, &leaf, 40, 110, 20)?;
        let choices = p.scene_placements(&leaf);
        let intervals = choices
            .iter()
            .map(|z| (z.parents.as_str(), z.scope.first, z.scope.last))
            .collect::<Vec<_>>();
        assert_eq!(
            intervals,
            vec![
                ("Short  ›  Edition", 20, 89),
                ("Movie  ›  Edition", 90, 174),
                ("Movie  ›  Edition", 380, 419)
            ]
        );
        assert_eq!(
            p.navigable_scenes().iter().filter(|z| z.scene.id == leaf).count(),
            3
        );
        let path = format!("{main}/{a}/{inner}");
        let scope = Scope::resolve(&p, &path)?;
        let mut editor = Editor::empty(lib);
        editor.project = Arc::new(p);
        editor.file = Some("test.mvstudio".into());
        editor.open_source(&main, None)?;
        editor.seek(500);
        scope.enter(&mut editor)?;
        assert_eq!(editor.focus.location(), path);
        assert_eq!(editor.focus.time, 45);
        assert_eq!(editor.focus.parents.len(), 2);
        editor.seek(59);
        let focus = &editor.focus;
        assert_eq!(
            crate::scope::outer_frame(&editor.project, &focus.source, focus.time, &focus.parents),
            (main.as_str(), 104)
        );
        editor.back()?;
        assert_eq!(editor.focus.time, 79);
        editor.back()?;
        assert_eq!(editor.focus.time, 104);
        assert_eq!(editor.focus.primary(), a);
        editor.seek(397);
        Scope::resolve(&editor.project, &format!("{main}/{b}/{inner}"))?.enter(&mut editor)?;
        assert_eq!(editor.focus.time, 37);
        assert_eq!(editor.revision, 0);
        Ok(())
    }
    #[test]
    fn find_uses_intersects_each_layer_with_nested_trims_before_ranking() -> Result<()> {
        let lib = Arc::new(Catalog::load()?);
        let mut p = Project::blank("Trims");
        let main = p.add_source(&lib, "Final", false, 280)?;
        let group = p.add_source(&lib, "Section", false, 200)?;
        let leaf = p.add_source(&lib, "Source", false, 100)?;
        let root = link(&mut p, &lib, &main, &group, 60, 180, 10)?;
        let a = link(&mut p, &lib, &group, &leaf, 20, 35, 0)?;
        let b = link(&mut p, &lib, &group, &leaf, 90, 35, 60)?;
        for (name, start) in [("Early", 8), ("Hidden", 41), ("Late", 74)] {
            let mut l = p.create_layer(&lib, p.source(&leaf).context("Leaf")?, "text", name, "", "")?;
            l.start = start;
            l.length = 9;
            l.meta_mut()["template"] = serde_json::json!("Title style");
            p.source_mut(&leaf)?.insert(l);
        }
        let mut e = Editor::empty(lib);
        e.project = Arc::new(p);
        e.file = Some("test.mvstudio".into());
        e.open_source(&main, None)?;
        e.seek(81);
        let q = Scope::resolve(&e.project, &format!("{main}/{root}/{a}"))?;
        q.enter(&mut e)?;
        let early = e
            .scene()?
            .layers
            .iter()
            .find(|l| l.name == "Early")
            .context("Early layer")?;
        let items = q.instances(&e.project, 81, early, "text")?;
        assert_eq!(items.len(), 3);
        let pick = |name: &str| items.iter().find(|i| i.layer.name == name).context("Missing use");
        let current = pick("Early")?;
        assert!(current.active && current.matching);
        assert_eq!(current.target.path, q.path);
        assert_eq!(current.target.frame, 81);
        let hidden = pick("Hidden")?;
        assert!(!hidden.active);
        assert_eq!(hidden.target.path, leaf);
        assert_eq!(hidden.target.frame, 45);
        let late = pick("Late")?;
        assert_eq!([late.first, late.last], [154, 162]);
        assert_eq!(late.target.path, format!("{main}/{root}/{b}"));
        assert_eq!(late.target.frame, 158);
        let mut follow = late.target.clone();
        follow.frame = 140;
        assert!(follow.open(&mut e).is_err());
        assert_eq!(e.focus.location(), q.path);
        follow.frame = 158;
        follow.open(&mut e)?;
        assert_eq!(e.focus.time, 78);
        assert_eq!(e.focus.channel, "text");
        assert_eq!(e.focus.primary(), follow.layer);
        e.back()?;
        e.back()?;
        assert_eq!(e.focus.time, 158);
        assert_eq!(e.revision, 0);
        Ok(())
    }
    #[test]
    fn main_is_navigable_as_both_a_root_and_a_linked_short() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Related timelines");
        let main = p.add_source(&lib, "Main", false, 210)?;
        let nested = p.add_source(&lib, "Shot", false, 90)?;
        let short = p.add_source(&lib, "Short", false, 160)?;
        link(&mut p, &lib, &main, &nested, 60, 80, 8)?;
        link(&mut p, &lib, &short, &main, 0, 160, 0)?;
        let views = p.scene_placements(&nested);
        assert_eq!(views.len(), 2);
        assert_eq!(views[0].scope.clock, main);
        assert_eq!(views[1].scope.clock, short);
        Ok(())
    }
}
