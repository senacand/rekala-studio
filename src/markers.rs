// SPDX-License-Identifier: MPL-2.0
//! Review notes belong to a particular timeline. A placement uses its parent's clock.
use crate::{editor::Editor, model::*, scope::Scope};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;
fn clock_key<'a>(scope: &'a Scope, p: &Project) -> &'a str {
    if p.source("main").is_some_and(|main| main.id == scope.clock) {
        ""
    } else {
        &scope.clock
    }
}
pub(crate) fn on_timeline(scope: &Scope, p: &Project, pin: &Value) -> bool {
    let key = s(pin, "timeline");
    if key.is_empty() || key == "main" {
        clock_key(scope, p).is_empty()
    } else {
        key == scope.clock
    }
}
impl Editor {
    /// Borrow notes on this timeline and express their times in the local
    /// Scene clock. Ruler layout and snapping must agree for trimmed placements.
    pub fn timeline_marks<'a>(&'a self, scope: &'a Scope) -> impl Iterator<Item = (i32, &'a Value)> {
        arr(&self.project.meta, "marks").iter().filter_map(move |mark| {
            let t = int(mark, "frame", -1);
            (on_timeline(scope, &self.project, mark) && (scope.first..=scope.last).contains(&t))
                .then(|| (scope.local(t), mark))
        })
    }
    pub fn has_review_pins(&self) -> bool {
        !arr(&self.project.meta, "marks").is_empty()
            && Scope::current(self).is_ok_and(|scope| self.timeline_marks(&scope).next().is_some())
    }
    pub fn marks(&self) -> Vec<Value> {
        let Ok(scope) = Scope::current(self) else {
            return Vec::new();
        };
        self.timeline_marks(&scope)
            .map(|(_, mark)| mark.clone())
            .collect()
    }
    /// One note drives both the canvas pin and the agent's activeMark.
    pub fn active_mark(&self) -> Option<&Value> {
        let all = arr(&self.project.meta, "marks");
        if all.is_empty() {
            return None;
        }
        let scope = Scope::current(self).ok()?;
        let frame = self.focus.time.saturating_add(scope.origin);
        let mut fallback = None;
        for m in all.iter().rev() {
            if int(m, "frame", -1) != frame || !on_timeline(&scope, &self.project, m) {
                continue;
            }
            if s(m, "id") == self.focus.active_mark {
                return Some(m);
            }
            if fallback.is_none() {
                fallback = Some(m);
            }
        }
        fallback
    }
    pub fn mark(&mut self, action: &str, id: &str, note: &str, location: Option<[f32; 2]>) -> Result<String> {
        let scope = Scope::current(self)?;
        let frame = self.focus.time.saturating_add(scope.origin);
        let revision = self.revision;
        ensure!(
            note.chars().count() <= 512 && !note.chars().any(char::is_control),
            "Use a single line of up to 512 characters"
        );
        if let Some(coords) = location {
            ensure!(
                coords.into_iter().all(|v| (0.0..=1.0).contains(&v)),
                "Pin the point inside the picture"
            );
        }
        self.edit("Review note",|p,f,_|{
            let mut list=arr(&p.meta,"marks").to_vec();
            let mut name=id.to_string();
            if action=="add"{
                let [x,y]=location.unwrap_or([-1.,-1.]);name=uid("pin");
                ensure!(list.len()<10000,"Too many review notes");
                list.push(json!({"id":name,"note":note,"timeline":clock_key(&scope,p),"frame":frame,"revision":revision,"selection":f.primary(),"x":x,"y":y}));
            }else{
                let i=list.iter().position(|v|s(v,"id")==id&&on_timeline(&scope,p,v)).context("Find a marker in this timeline")?;
                match action{"rename"=>list[i]["note"]=json!(note),"delete"=>{list.remove(i);},_=>bail!("Choose add, rename or delete")}
            }
            f.active_mark=if action=="delete"{String::new()}else{name.clone()};
            Arc::make_mut(&mut p.meta)["marks"]=Value::Array(list);Ok(name)
        })
    }
}
