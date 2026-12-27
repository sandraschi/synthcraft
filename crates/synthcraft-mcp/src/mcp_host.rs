//! SynthCraft MCP host built on `craft_biz::mcp` + `craft_mcp_connect`.
//!
//! Replaces the legacy hand-rolled JSON-RPC stdio loop with:
//! - Full MCP `2026-07-28`..`2024-11-05` negotiation, `instructions`, `ping`,
//!   bounded framing, BOM guard, and `notifications/cancelled`.
//! - Real MCP tool `annotations` on all 75 tools (`ReadOnly`, `Edits`, `Replaces`, `Files`).
//! - Compact Core mode (`--compact`: 4 meta-tools + 9 core tools) vs Full mode
//!   (default / `--all-tools`: exact 75-tool parity with `mcpb/manifest.json`).
//! - `resources/list` (SEP-1865 `ui://synthcraft/dashboard.html`, `synthcraft://status`),
//!   `resources/templates/list` (`synthcraft://patch/{name}`), `resources/subscribe`
//!   with monotonic revision tracking, synth design `prompts`, and `completion/complete`.
//! - Per-call `save_if_changed` persistence and mandatory `--automation-read-root` /
//!   `--automation-write-root` confinement across direct calls, `call_command`, and `batch`.
//! - Loopback Streamable HTTP (`--http`) via `craft-mcp-connect`.

use crate::mcp_app;
use craft_biz::mcp::{
    annotate_tool, CompletionRef, ParamCheck, Server, ServerOptions, ToolEffect, ToolHost,
    ToolMode, ToolOutput,
};
use craft_mcp_connect::http::{resolve_token, spawn_http, HttpConfig};
use serde_json::{json, Value};
use std::path::PathBuf;
use synthcraft_core::sandbox::PathPolicy;
use synthcraft_core::{SynthEngine, Wavetable, APP_VERSION, RACK_PRESETS};

/// Runtime options for launching SynthCraft's MCP server (stdio or Streamable HTTP).
#[derive(Debug, Clone, Default)]
pub struct McpRunConfig {
    pub compact: bool,
    pub all_tools: bool,
    pub structured: bool,
    pub param_check: ParamCheck,
    pub http_bind: Option<String>,
    pub http_info_file: Option<PathBuf>,
    pub http_token_file: Option<PathBuf>,
}

/// SynthCraft [`ToolHost`] implementation shared by stdio, Streamable HTTP, and `handle_mcp_request`.
pub struct SynthCraftHost {
    engine: SynthEngine,
    db_path: PathBuf,
    policy: PathPolicy,
    revision: u64,
}

impl SynthCraftHost {
    pub fn new(engine: SynthEngine, db_path: PathBuf, policy: PathPolicy) -> Self {
        Self {
            engine,
            db_path,
            policy,
            revision: 0,
        }
    }

    pub fn engine_mut(&mut self) -> &mut SynthEngine {
        &mut self.engine
    }

    /// Classify every SynthCraft MCP tool into its MCP annotation effect tier.
    pub fn tool_effect(name: &str) -> ToolEffect {
        match name {
            // Pure read-only status, preview, spectrum, catalog, inspection, and validation tools
            "synth_status"
            | "synth_summary"
            | mcp_app::TOOL_NAME
            | "list_patches"
            | "synthesize_preview"
            | "analyze_spectrum"
            | "export_clap_manifest"
            | "list_rack_cables"
            | "list_rack_modules"
            | "list_rack_presets"
            | "pocket_cc_map"
            | "inspect_pocket_dump"
            | "pocket_sample_plan"
            | "validate_pocket_bank"
            | "scan_clap_plugins"
            | "inspect_clap_plugin"
            | "get_clap_host_status"
            | "list_wavetables"
            | "djcraft_live_status"
            | "vcv_bridge_status"
            | "vcv_bridge_state" => ToolEffect::ReadOnly,

            // File I/O (sandboxed read/write roots) and external IPC mutations
            "render_wav_file"
            | "export_djcraft_stem"
            | "export_dawproject"
            | "export_midi_file"
            | "export_pocket_sfz"
            | "export_wasm_bundle"
            | "set_sampler_bank"
            | "load_wavetable"
            | "import_midi_file"
            | "configure_clap_host"
            | "run_genopatch"
            | "vcv_bridge_add_module"
            | "vcv_bridge_add_cable"
            | "vcv_bridge_set_param"
            | "vcv_bridge_load_patch"
            | "forge_and_load_djcraft_deck" => ToolEffect::Files,

            // Destructive resets, clears, removals, and disconnects
            "disconnect_rack_cable"
            | "reset_rack_cables"
            | "remove_rack_module"
            | "reset_rack_layout"
            | "clear_mod_matrix"
            | "reset_factory_patches" => ToolEffect::Replaces,

            // Scoped in-memory patch, oscillator, filter, envelope, FX, sequencer, and rack edits
            _ => ToolEffect::Edits,
        }
    }

    fn status_json(&self) -> Value {
        let p = self.engine.active_patch();
        json!({
            "app": "synthcraft",
            "version": APP_VERSION,
            "status": "ready",
            "active_patch_id": p.id,
            "active_patch_name": p.name,
            "bpm": p.bpm,
            "camelot_key": p.camelot_key,
            "sample_rate_hz": self.engine.sample_rate_hz,
            "patch_count": self.engine.patches.len(),
            "clap_plugin_id": "dev.sandraschi.synthcraft",
        })
    }

    fn run_tool(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        let before = serde_json::to_string(&self.engine).unwrap_or_default();
        let val = crate::dispatch_mcp_tool(&mut self.engine, &self.policy, name, args)
            .map_err(|e| e.to_string())?;
        let changed = crate::save_if_changed(&self.engine, &before, &self.db_path)
            .map_err(|e| format!("saving failed: {e}"))?;
        if changed || !matches!(Self::tool_effect(name), ToolEffect::ReadOnly) {
            self.revision = self.revision.saturating_add(1);
        }
        Ok(val)
    }
}

/// Complete annotated SynthCraft tool catalog (exact 75-tool parity with `mcpb/manifest.json`).
pub fn annotated_tools() -> Vec<Value> {
    let mut raw = crate::mcp_tools_schema()
        .as_array()
        .cloned()
        .unwrap_or_default();
    raw.push(mcp_app::tool_spec());
    raw.into_iter()
        .map(|def| {
            let eff = def["name"]
                .as_str()
                .map(SynthCraftHost::tool_effect)
                .unwrap_or(ToolEffect::Edits);
            annotate_tool(def, eff)
        })
        .collect()
}

impl ToolHost for SynthCraftHost {
    fn server_name(&self) -> &str {
        "synthcraft-mcp"
    }

    fn server_title(&self) -> Option<&str> {
        Some("SynthCraft")
    }

    fn server_version(&self) -> &str {
        APP_VERSION
    }

    fn instructions(&self) -> Option<String> {
        Some(
            "SynthCraft modular DSP synthesizer studio. Start with synth_status, synth_summary, \
             or list_patches to inspect the active patch and library. Meta-tools find_commands, \
             describe_command, call_command, and batch are callable by name in both full and \
             --compact modes to search, inspect, and pipeline all 75 synthesis, sequencer, \
             Eurorack, CLAP, and export tools. All file reads and writes are confined to \
             --automation-read-root and --automation-write-root. Inspect live state via \
             synthcraft://status and synthcraft://patch/{name}, or open the SEP-1865 UI with \
             synthcraft_dashboard."
                .into(),
        )
    }

    fn tools(&self) -> Vec<Value> {
        annotated_tools()
    }

    fn core_tool_names(&self) -> Vec<&str> {
        vec![
            "synth_status",
            "synth_summary",
            mcp_app::TOOL_NAME,
            "list_patches",
            "load_patch",
            "update_oscillators",
            "update_filter",
            "render_wav_file",
            "synthesize_preview",
        ]
    }

    fn pre_call_check(&self, name: &str, args: &Value) -> Result<(), String> {
        let check_write = |raw: &str| {
            self.policy
                .check_write(raw)
                .map(|_| ())
                .map_err(|e| e.to_string())
        };
        let check_read = |raw: &str| {
            self.policy
                .check_read(raw)
                .map(|_| ())
                .map_err(|e| e.to_string())
        };

        match name {
            "render_wav_file" => {
                let p = args
                    .get("output_path")
                    .and_then(Value::as_str)
                    .unwrap_or("synthcraft_out.wav");
                check_write(p)
            }
            "export_djcraft_stem" => {
                if let Some(p) = args.get("output_path").and_then(Value::as_str) {
                    check_write(p)
                } else {
                    Ok(())
                }
            }
            "export_dawproject" => {
                let p = args
                    .get("output_path")
                    .and_then(Value::as_str)
                    .unwrap_or("synthcraft.dawproject");
                check_write(p)
            }
            "export_midi_file" => {
                let p = args
                    .get("output_path")
                    .and_then(Value::as_str)
                    .unwrap_or("synthcraft_clip.mid");
                check_write(p)
            }
            "export_pocket_sfz" | "forge_and_load_djcraft_deck" => {
                let p = args
                    .get("output_path")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                check_write(p)
            }
            "export_wasm_bundle" => {
                let p = args
                    .get("output_dir")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                check_write(p)
            }
            "set_sampler_bank" => {
                let Some(spec) = args
                    .get("bank")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                else {
                    return Ok(());
                };
                let path = match spec.rsplit_once('#') {
                    Some((p, n)) if n.trim().parse::<usize>().is_ok() => p,
                    _ => spec,
                };
                check_read(path)
            }
            "load_wavetable" => {
                let spec = args
                    .get("spec")
                    .and_then(Value::as_str)
                    .unwrap_or("analog_morph");
                if Wavetable::builtin(spec).is_some() {
                    Ok(())
                } else {
                    check_read(spec)
                }
            }
            "import_midi_file"
            | "inspect_pocket_dump"
            | "validate_pocket_bank"
            | "inspect_clap_plugin"
            | "vcv_bridge_load_patch" => {
                let p = args.get("path").and_then(Value::as_str).unwrap_or_default();
                check_read(p)
            }
            "configure_clap_host" => {
                if let Some(p) = args.get("plugin_path").and_then(Value::as_str) {
                    check_read(p)
                } else {
                    Ok(())
                }
            }
            "run_genopatch" => {
                if self.policy.is_active() {
                    if let Some(p) = args.get("wav_path").and_then(Value::as_str) {
                        return check_read(p);
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn is_local_only(&self, name: &str) -> bool {
        name == mcp_app::TOOL_NAME
    }

    fn is_dynamic_resource(&self, uri: &str) -> bool {
        !uri.starts_with("ui://")
    }

    fn call(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        if name == mcp_app::TOOL_NAME {
            return Ok(mcp_app::call_dashboard(&mut self.engine));
        }
        self.run_tool(name, args)
    }

    fn call_rich(&mut self, name: &str, args: &Value, opts: &ServerOptions) -> ToolOutput {
        if name == mcp_app::TOOL_NAME {
            let raw = mcp_app::call_dashboard(&mut self.engine);
            return ToolOutput {
                content: raw["content"].as_array().cloned().unwrap_or_default(),
                structured_content: raw.get("structuredContent").cloned(),
                is_error: false,
            };
        }
        match self.run_tool(name, args) {
            Ok(v) => ToolOutput::json_value(&v, opts.compact_json, opts.structured_content),
            Err(e) => ToolOutput::error_text(e),
        }
    }

    fn resources(&self) -> Vec<Value> {
        vec![
            mcp_app::resource_entry(),
            json!({
                "uri": "synthcraft://status",
                "name": "SynthCraft Engine Status",
                "description": "Live SynthCraft active patch, BPM, Camelot key, and sample rate snapshot (JSON).",
                "mimeType": "application/json"
            }),
        ]
    }

    fn resource_templates(&self) -> Vec<Value> {
        vec![json!({
            "uriTemplate": "synthcraft://patch/{name}",
            "name": "SynthCraft Patch Definition",
            "description": "Full JSON parameters and sequencer steps for one SynthCraft patch by ID or name.",
            "mimeType": "application/json"
        })]
    }

    fn read_resource(&self, uri: &str) -> Result<Vec<Value>, String> {
        if uri == mcp_app::APP_URI {
            return mcp_app::resource_read(uri)
                .map(|v| v["contents"].as_array().cloned().unwrap_or_default())
                .map_err(|(_, msg)| msg);
        }
        if uri == "synthcraft://status" {
            let st = self.status_json();
            return Ok(vec![json!({
                "uri": uri,
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&st).unwrap_or_else(|_| st.to_string())
            })]);
        }
        if let Some(name) = uri.strip_prefix("synthcraft://patch/") {
            let patch = self
                .engine
                .patches
                .iter()
                .find(|p| {
                    p.id == name
                        || p.id.eq_ignore_ascii_case(name)
                        || p.name.eq_ignore_ascii_case(name)
                })
                .ok_or_else(|| format!("unknown patch resource: {uri}"))?;
            let text = serde_json::to_string_pretty(patch)
                .map_err(|e| format!("failed to serialize patch {name}: {e}"))?;
            return Ok(vec![json!({
                "uri": uri,
                "mimeType": "application/json",
                "text": text
            })]);
        }
        Err(format!("unknown resource: {uri}"))
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn prompts(&self) -> Vec<Value> {
        vec![
            json!({
                "name": "design-patch",
                "description": "Sculpt a synthesizer patch from oscillators through filter, envelope, FX, and spectrum check.",
                "arguments": [
                    { "name": "base_patch", "description": "Starting patch ID (e.g. vienna_acid_303, goliath_reese_sub)", "required": false },
                    { "name": "style", "description": "Target sonic style: acid, ambient, bass, dub, fm_bell, pad, or pluck", "required": false }
                ]
            }),
            json!({
                "name": "build-rack",
                "description": "Assemble and patch a 3U Eurorack modular rig with cables, modulation, and auditioning.",
                "arguments": [
                    { "name": "preset", "description": "Optional starting 3U rack preset ID (e.g. berlin_school_sequence)", "required": false },
                    { "name": "goal", "description": "Desired modular routing or performance texture", "required": false }
                ]
            }),
            json!({
                "name": "export-stem",
                "description": "Check BPM, Camelot key, and spectrum, then export a WAV, DJCraft stem, DAWproject, or MIDI file.",
                "arguments": [
                    { "name": "format", "description": "Export format: wav, djcraft_stem, dawproject, or midi", "required": true },
                    { "name": "bars", "description": "Loop length in bars (1..16)", "required": false }
                ]
            }),
        ]
    }

    fn get_prompt(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        match name {
            "design-patch" => {
                let base = args
                    .get("base_patch")
                    .and_then(Value::as_str)
                    .unwrap_or("vienna_acid_303");
                let style = args.get("style").and_then(Value::as_str).unwrap_or("acid");
                Ok(json!({
                    "description": format!("Patch design workflow ({style}) starting from {base}"),
                    "messages": [{
                        "role": "user",
                        "content": {
                            "type": "text",
                            "text": format!(
                                "Design a {style} patch in SynthCraft starting from `{base}`. \
                                 Call load_patch, then shape oscillators (update_oscillators), \
                                 4-pole ladder filter (update_filter), ADSR/LFO (update_envelope_lfo), \
                                 and master FX (set_fx or set_studio_fx). Verify spectral balance \
                                 with analyze_spectrum and report key settings."
                            )
                        }
                    }]
                }))
            }
            "build-rack" => {
                let preset = args
                    .get("preset")
                    .and_then(Value::as_str)
                    .unwrap_or("berlin_school_sequence");
                let goal = args
                    .get("goal")
                    .and_then(Value::as_str)
                    .unwrap_or("evolving rhythmic modular voice");
                Ok(json!({
                    "description": format!("3U Eurorack modular build workflow ({preset})"),
                    "messages": [{
                        "role": "user",
                        "content": {
                            "type": "text",
                            "text": format!(
                                "Build a 3U modular rack in SynthCraft for: {goal}. \
                                 Start with list_rack_presets and load_rack_preset (`{preset}`), \
                                 inspect current modules and cables with list_rack_modules and \
                                 list_rack_cables, then customize with add_rack_module, \
                                 connect_rack_cable, and set_rack_module_param. Audition with \
                                 synthesize_preview and analyze_spectrum."
                            )
                        }
                    }]
                }))
            }
            "export-stem" => {
                let format = args.get("format").and_then(Value::as_str).unwrap_or("wav");
                let bars = args.get("bars").and_then(Value::as_str).unwrap_or("4");
                Ok(json!({
                    "description": format!("Stem export workflow ({format}, {bars} bars)"),
                    "messages": [{
                        "role": "user",
                        "content": {
                            "type": "text",
                            "text": format!(
                                "Prepare and export a {bars}-bar SynthCraft stem in `{format}` format. \
                                 First inspect synth_status (BPM and Camelot key) and run \
                                 analyze_spectrum to check headroom. Then write inside \
                                 --automation-write-root using render_wav_file, export_djcraft_stem, \
                                 export_dawproject, or export_midi_file as requested."
                            )
                        }
                    }]
                }))
            }
            other => Err(format!("unknown prompt `{other}`")),
        }
    }

    fn complete(&mut self, reference: CompletionRef<'_>, arg: &str, value: &str) -> Vec<String> {
        let lower = value.to_ascii_lowercase();
        match (reference, arg) {
            (CompletionRef::Resource("synthcraft://patch/{name}"), "name")
            | (CompletionRef::Prompt("design-patch"), "base_patch") => {
                let mut ids: Vec<String> = self
                    .engine
                    .patches
                    .iter()
                    .map(|p| p.id.clone())
                    .filter(|id| id.to_ascii_lowercase().starts_with(&lower))
                    .collect();
                ids.sort();
                ids
            }
            (CompletionRef::Prompt("design-patch"), "style") => {
                ["acid", "ambient", "bass", "dub", "fm_bell", "pad", "pluck"]
                    .into_iter()
                    .filter(|s| s.starts_with(&lower))
                    .map(str::to_string)
                    .collect()
            }
            (CompletionRef::Prompt("build-rack"), "preset") => {
                let mut ids: Vec<String> = RACK_PRESETS
                    .iter()
                    .map(|p| p.id.to_string())
                    .filter(|id| id.to_ascii_lowercase().starts_with(&lower))
                    .collect();
                ids.sort();
                ids
            }
            (CompletionRef::Prompt("export-stem"), "format") => {
                ["dawproject", "djcraft_stem", "midi", "wav"]
                    .into_iter()
                    .filter(|s| s.starts_with(&lower))
                    .map(str::to_string)
                    .collect()
            }
            _ => Vec::new(),
        }
    }
}

fn env_truthy(var: &str) -> bool {
    std::env::var(var).ok().is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

/// Build the configured MCP [`Server`] and run either stdio or Streamable HTTP (`--http`).
pub fn run_mcp(
    engine: SynthEngine,
    db_path: PathBuf,
    policy: PathPolicy,
    cfg: McpRunConfig,
) -> Result<(), String> {
    let tool_mode = if cfg.all_tools {
        ToolMode::All
    } else if cfg.compact {
        ToolMode::Core
    } else if env_truthy("SYNTHCRAFT_MCP_ALL_TOOLS") {
        ToolMode::All
    } else if env_truthy("SYNTHCRAFT_MCP_COMPACT") {
        ToolMode::Core
    } else {
        ToolMode::All
    };

    let options = ServerOptions {
        param_check: cfg.param_check,
        tool_mode,
        structured_content: cfg.structured,
        compact_json: tool_mode == ToolMode::Core,
        expose_meta_tools: false,
        strict_request_ids: false,
    };

    let host = SynthCraftHost::new(engine, db_path, policy);
    let mut server = Server::new(host, options);

    if let Some(bind) = cfg.http_bind {
        let token = resolve_token(cfg.http_token_file.as_deref(), "SYNTHCRAFT_MCP_TOKEN")?;
        let running = spawn_http(
            server,
            HttpConfig {
                bind,
                token,
                info_file: cfg.http_info_file,
            },
        )?;
        running.wait();
        Ok(())
    } else {
        server
            .serve_stdio()
            .map_err(|e| format!("MCP stdio error: {e}"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn test_db(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "synthcraft_host_test_{}_{tag}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn all_75_tools_have_annotations_and_compact_mode_cuts_listing() {
        let all = annotated_tools();
        assert_eq!(
            all.len(),
            75,
            "exact 75-tool parity with mcpb/manifest.json"
        );
        for t in &all {
            assert!(
                t["annotations"]["readOnlyHint"].is_boolean(),
                "missing annotation on {}",
                t["name"]
            );
            assert!(
                t["annotations"]["destructiveHint"].is_boolean(),
                "missing destructiveHint on {}",
                t["name"]
            );
            assert!(
                t["annotations"]["openWorldHint"].is_boolean(),
                "missing openWorldHint on {}",
                t["name"]
            );
        }

        let status = all.iter().find(|t| t["name"] == "synth_status").unwrap();
        assert_eq!(status["annotations"]["readOnlyHint"], true);
        assert_eq!(status["annotations"]["openWorldHint"], false);

        let update_filter = all.iter().find(|t| t["name"] == "update_filter").unwrap();
        assert_eq!(update_filter["annotations"]["readOnlyHint"], false);
        assert_eq!(update_filter["annotations"]["destructiveHint"], false);
        assert_eq!(update_filter["annotations"]["openWorldHint"], false);

        let reset = all
            .iter()
            .find(|t| t["name"] == "reset_factory_patches")
            .unwrap();
        assert_eq!(reset["annotations"]["readOnlyHint"], false);
        assert_eq!(reset["annotations"]["destructiveHint"], true);
        assert_eq!(reset["annotations"]["openWorldHint"], false);

        let render = all.iter().find(|t| t["name"] == "render_wav_file").unwrap();
        assert_eq!(render["annotations"]["readOnlyHint"], false);
        assert_eq!(render["annotations"]["openWorldHint"], true);

        let db = test_db("compact");
        let mut srv = Server::new(
            SynthCraftHost::new(SynthEngine::default(), db.clone(), PathPolicy::default()),
            ServerOptions {
                tool_mode: ToolMode::Core,
                compact_json: true,
                ..ServerOptions::default()
            },
        );
        let list = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
            .unwrap();
        let count = list["result"]["tools"].as_array().unwrap().len();
        assert_eq!(count, 13, "4 meta-tools + 9 core tools");

        let found = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"find_commands","arguments":{"query":"eurorack cable"}}}"#)
            .unwrap();
        assert!(found["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("rack_cable"));
        let _ = std::fs::remove_file(&db);
    }

    #[test]
    fn initialize_exposes_instructions_templates_prompts_and_completions() {
        let db = test_db("init");
        let mut srv = Server::new(
            SynthCraftHost::new(SynthEngine::default(), db.clone(), PathPolicy::default()),
            ServerOptions::default(),
        );
        let init = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#)
            .unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        assert!(init["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("find_commands"));
        assert_eq!(
            init["result"]["capabilities"]["resources"]["subscribe"],
            true
        );
        assert!(init["result"]["capabilities"]["prompts"].is_object());
        assert!(init["result"]["capabilities"]["completions"].is_object());

        let res_list = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"resources/list"}"#)
            .unwrap();
        let resources = res_list["result"]["resources"].as_array().unwrap();
        assert_eq!(resources.len(), 2);
        assert!(resources.iter().any(|r| r["uri"] == mcp_app::APP_URI));
        assert!(resources.iter().any(|r| r["uri"] == "synthcraft://status"));

        let tpls = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":3,"method":"resources/templates/list"}"#)
            .unwrap();
        assert_eq!(
            tpls["result"]["resourceTemplates"]
                .as_array()
                .unwrap()
                .len(),
            1
        );

        let patch_read = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"synthcraft://patch/vienna_acid_303"}}"#)
            .unwrap();
        assert!(patch_read["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("vienna_acid_303"));

        let ui_read = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"ui://synthcraft/dashboard.html"}}"#)
            .unwrap();
        assert_eq!(
            ui_read["result"]["contents"][0]["mimeType"],
            mcp_app::APP_MIME
        );

        let comp_patch = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":6,"method":"completion/complete","params":{"ref":{"type":"ref/resource","uri":"synthcraft://patch/{name}"},"argument":{"name":"name","value":"vienna"}}}"#)
            .unwrap();
        assert_eq!(
            comp_patch["result"]["completion"]["values"],
            json!(["vienna_acid_303"])
        );

        let comp_fmt = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":7,"method":"completion/complete","params":{"ref":{"type":"ref/prompt","name":"export-stem"},"argument":{"name":"format","value":"dj"}}}"#)
            .unwrap();
        assert_eq!(
            comp_fmt["result"]["completion"]["values"],
            json!(["djcraft_stem"])
        );

        let pr = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":8,"method":"prompts/get","params":{"name":"design-patch","arguments":{"base_patch":"goliath_reese_sub","style":"bass"}}}"#)
            .unwrap();
        assert!(pr["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .contains("goliath_reese_sub"));

        let _ = std::fs::remove_file(&db);
    }

    #[test]
    fn batch_dry_run_strict_param_check_and_revision_persistence_work() {
        let db = test_db("batch");
        let mut srv = Server::new(
            SynthCraftHost::new(SynthEngine::default(), db.clone(), PathPolicy::default()),
            ServerOptions {
                param_check: ParamCheck::Strict,
                ..ServerOptions::default()
            },
        );

        // Strict param check catches typos with suggestions
        let bad = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"load_patch","arguments":{"patch_di":"vienna_acid_303"}}}"#)
            .unwrap();
        assert_eq!(bad["result"]["isError"], true);
        assert!(bad["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("did you mean `patch_id`"));

        // Read-only batch dry_run succeeds with progress notifications
        let dry = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"batch","arguments":{"commands":[{"command":"synth_status"},{"command":"list_patches"}],"dry_run":true,"timings":true},"_meta":{"progressToken":"p1"}}}"#)
            .unwrap();
        assert_eq!(dry["result"]["isError"], false);
        assert!(srv
            .drain_notifications()
            .iter()
            .any(|n| n["method"] == "notifications/progress"));
        assert_eq!(srv.host().revision(), 0);
        assert!(!db.exists(), "read-only calls must not write DB");

        // Mutating call via call_command persists DB and bumps revision
        let mut_call = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"call_command","arguments":{"id":"load_patch","params":{"patch_id":"goliath_reese_sub"}}}}"#)
            .unwrap();
        assert_eq!(mut_call["result"]["isError"], false);
        assert_eq!(srv.host().revision(), 1);
        assert!(
            db.exists(),
            "mutating call must persist via save_if_changed"
        );

        // Batch preflight rejects out-of-sandbox paths before running any earlier step
        let bad_batch = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"batch","arguments":{"commands":[{"command":"load_patch","params":{"patch_id":"vienna_acid_303"}},{"command":"render_wav_file","params":{"output_path":"outside.wav"}}]}}}"#)
            .unwrap();
        assert_eq!(bad_batch["result"]["isError"], true);
        assert!(bad_batch["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("write access is not allowed"));
        assert_eq!(
            srv.host().engine.active_patch_id,
            "goliath_reese_sub",
            "preflight failure must not execute step 0"
        );

        let _ = std::fs::remove_file(&db);
    }

    #[test]
    fn dashboard_sep1865_rich_output_and_local_only_boundary() {
        let db = test_db("dash");
        let host = SynthCraftHost::new(SynthEngine::default(), db.clone(), PathPolicy::default());
        assert!(host.is_local_only(mcp_app::TOOL_NAME));
        assert!(!host.is_local_only("synth_status"));
        assert!(!host.is_dynamic_resource(mcp_app::APP_URI));
        assert!(host.is_dynamic_resource("synthcraft://status"));
        assert!(host.is_dynamic_resource("synthcraft://patch/vienna_acid_303"));

        let mut srv = Server::new(host, ServerOptions::default());
        let resp = srv
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"synthcraft_dashboard","arguments":{}}}"#)
            .unwrap();
        assert_eq!(resp["result"]["isError"], false);
        assert!(resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("SynthCraft ready"));
        assert!(resp["result"]["structuredContent"]["status"].is_object());
        assert!(resp["result"]["structuredContent"]["patches"].is_array());
        let _ = std::fs::remove_file(&db);
    }
}
