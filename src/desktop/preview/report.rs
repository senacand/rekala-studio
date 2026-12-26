// SPDX-License-Identifier: MPL-2.0
//! The MCP adapter reads the same preview state and limits as the timeline.
use super::*;
use serde_json::{Value, json};
fn ranges(ticks: impl Iterator<Item = i32>, origin: i32) -> Vec<Value> {
    let mut spans: Vec<[i32; 2]> = vec![];
    for t in ticks {
        let t = t.saturating_add(origin);
        if let Some(range) = spans.last_mut()
            && range[1] + 1 == t
        {
            range[1] = t;
        } else if spans.len() < 360 {
            spans.push([t, t])
        }
    }
    spans
        .into_iter()
        .map(|[first, last]| json!({"first":first,"last":last}))
        .collect()
}
impl Preview {
    pub fn report_shot(&self, out: &mut Value, e: &Editor, origin: i32) {
        for (key, x) in [
            ("extensionCalls", self.counts.scripts),
            ("modelLoads", self.counts.models),
            ("assetLoads", (self.counts.images + self.counts.models)),
            ("assetBytes", self.counts.asset_bytes),
            ("fileConversions", self.counts.conversions),
            ("reusedConversions", self.counts.reused),
        ] {
            out[key] = json!(out[key].as_u64().unwrap_or(0).saturating_add(x));
        }
        let ready = self.valid(e);
        out["shotSource"] = json!(if ready { "live" } else { "waiting" });
        out["shotFrame"] = json!(self.tick.map_or(-1, |t| t.saturating_add(origin)));
        out["shotUpdates"] = json!(self.updates);
        out["shotRevision"] = json!(self.revision);
        if !ready && out["preview"] == "live" {
            out["preview"] = json!("loading");
        }
        if self.failed == Some(e.focus.time) {
            out["preview"] = json!("error");
            out["previewError"] = json!(self.fault);
        }
    }
    pub fn report(&self, out: &mut Value, e: &Editor, origin: i32) {
        let ready = self.valid(e);
        let error = self.failed == Some(e.focus.time);
        out["preview"] = json!(if error {
            "error"
        } else if !e.live {
            "off"
        } else if ready {
            "live"
        } else {
            "loading"
        });
        out["previewFrame"] = json!(self.tick.map_or(-1, |t| t.saturating_add(origin)));
        let surface = self
            .signature
            .as_ref()
            .and_then(|k| k.surface.as_ref().map(|(id, _)| id.as_str()));
        out["surfaceLayer"] = json!(surface);
        out["showCanvas"] =
            json!(surface.is_none() && self.canvas_plane && !e.active().is_some_and(|s| s.is_set));
        out["groundGrid"] = json!(self.edit_grid);
        out["canvasDistance"] = json!(self.frame().and_then(|v| v.sheet).map_or(0., |p| p.distance));
        out["previewError"] = json!(if error {
            self.fault.as_deref().unwrap_or("Preview failed")
        } else {
            ""
        });
        out["previewPendingMs"] = json!(if ready {
            0.
        } else {
            self.waiting.elapsed().as_secs_f32() * 1000.
        });
        out["previewAgeMs"] = json!(self.displayed.map_or(0., |v| v.elapsed().as_secs_f32() * 1000.));
        out["shotReadyMs"] = json!(self.ready_ms);
        out["viewportUpdates"] = json!(if self.shown.is_some() { self.updates } else { 0 });
        out["embeddedTextures"] = json!(self.counts.embedded);
        out["textureReuses"] = json!(self.counts.texture_reuses);
        out["assetBudget"] = json!(rekala_studio::render::ASSET_BUDGET);
        out["cachedAssets"] = json!(self.counts.cached);
        out["residentAssetBytes"] = json!(self.counts.resident);
        out["assetEvictions"] = json!(self.counts.evictions);
        out["scriptPending"] = json!(
            !ready
                && self.inflight.is_some()
                && e.project
                    .assets
                    .iter()
                    .any(|a| rekala_studio::extensions::scripted(a))
        );
        out["videoPending"] = json!(usize::from(
            !ready
                && self.inflight.is_some()
                && e.active().is_some_and(|sc| sc
                    .layers
                    .iter()
                    .any(|l| l.kind == "video" && l.visible(e.focus.time)))
        ));
        out["videoDecoder"] = json!(self.counts.video.last_decoder.unwrap_or("none"));
        out["hardwareFrames"] = json!(self.counts.video.hw_frames);
        out["softwareFrames"] = json!(self.counts.video.sw_frames);
        out["videoFallbacks"] = json!(self.counts.video.hw_fallbacks);
        out["cacheWhileIdle"] = json!(self.idle);
        out["previewGiB"] = json!(self.disk_gib);
        out["preRenderFirst"] = json!(self.start.map_or(-1, |t| t.saturating_add(origin)));
        out["preRenderLast"] = json!(self.until.map_or(-1, |t| t.saturating_add(origin)));
        out["preRenderNext"] = json!(if self.warm {
            self.next_storage.saturating_add(origin)
        } else {
            -1
        });
        out["shotFrame"] = out["previewFrame"].clone();
        out["shotRevision"] = json!(self.revision);
        out["shotUpdates"] = json!(self.updates);
        out["shotSource"] = json!(if !e.live {
            "off"
        } else if !ready {
            "waiting"
        } else if self.reviewing {
            "review"
        } else {
            "live"
        });
        if let (Some(key), Some(tick)) = (&self.signature, self.tick) {
            let (source, t) =
                rekala_studio::scope::outer_frame(&e.project, &key.scene, tick, &key.placements);
            out["displayScene"] = json!(source);
            out["displayFrame"] = json!(t);
        }
        out["shadowPasses"] = json!(self.counts.shadow_passes);
        out["shadowCacheHits"] = json!(self.counts.shadow_hits);
        out["extensionCalls"] = json!(self.counts.scripts);
        out["modelLoads"] = json!(self.counts.models);
        out["assetLoads"] = json!(self.counts.models + self.counts.images);
        out["assetBytes"] = json!(self.counts.asset_bytes);
        out["pendingAssets"] = json!(usize::from(!ready && self.inflight.is_some()));
        out["preloadedAssets"] = json!(self.counts.images + self.counts.models);
        out["fileConversions"] = json!(self.counts.conversions);
        out["reusedConversions"] = json!(self.counts.reused);
        out["previewWidth"] = json!(self.frame().map_or(0, |v| v.texture.width()));
        out["previewHeight"] = json!(self.frame().map_or(0, |v| v.texture.height()));
        out["previewMs"] = json!(self.elapsed);
        let v = self.counts.video;
        out["hardwareDecode"] = json!(self.hardware);
        out["hardwareDecoderOpens"] = json!(v.hw_opens);
        out["softwareFallbacks"] = json!(v.hw_fallbacks);
        out["videoHits"] = json!(v.hits);
        out["videoMisses"] = json!(v.misses);
        out["videoDecodes"] = json!(v.decodes);
        out["videoOpens"] = json!(v.opens);
        out["proxyBytes"] = json!(v.bytes);
        out["status"] = json!(if e.note.is_empty() { "ready" } else { &e.note });
        out["previewWarnings"] = json!(self.frame().map(|v| &v.warnings));
        let per = self.signature.as_ref().map_or(0, Signature::bytes);
        out["cachedFrames"] = json!(self.slots.len());
        out["frameCacheHits"] = json!(self.texture_hits);
        out["frameCacheBytes"] = json!(per * self.slots.len() as u64);
        out["frameCacheCount"] = json!(self.slots.len());
        out["frameCacheLimit"] = json!(self.capacity);
        out["frameCacheCapacity"] = json!(self.capacity);
        out["framesAhead"] = json!(self.ahead);
        out["preparedDuringPlayback"] = json!(self.prepared);
        out["preRendering"] = json!(self.warm);
        out["cacheWhilePlaying"] = json!(self.rolling);
        out["cacheWhenIdle"] = json!(self.idle);
        out["previewDiskBytes"] = json!(per * self.disk.len() as u64);
        out["diskPreviewFrames"] = json!(self.disk.len());
        out["diskPreviewLimit"] = json!(self.until.map_or(0, |end| end + 1 - self.start.unwrap_or(0)));
        out["diskPreviewHits"] = json!(self.hits);
        out["previewStorageGB"] = json!(self.disk_gib);
        out["gpuRanges"] = json!(ranges(self.cached(), origin));
        out["diskRanges"] = json!(ranges(self.disk.iter().copied(), origin));
    }
}
