//! Collapsible live VCV Rack 2 bridge control panel (`VCVBridge` on `127.0.0.1:11265`).

use eframe::egui::{self, Color32, RichText};
use serde_json::Value;
use synthcraft_core::{
    vcv_bridge_add_module, vcv_bridge_health, vcv_bridge_port, vcv_bridge_remove_module,
    vcv_bridge_set_param, vcv_bridge_state,
};

#[derive(Clone)]
struct VcvBridgeUiState {
    status_line: String,
    connected: bool,
    modules: Vec<Value>,
    cables_count: usize,
    spawn_plugin: String,
    spawn_model: String,
}

impl Default for VcvBridgeUiState {
    fn default() -> Self {
        Self {
            status_line: format!("Not probed yet (127.0.0.1:{})", vcv_bridge_port()),
            connected: false,
            modules: Vec::new(),
            cables_count: 0,
            spawn_plugin: "SynthCraft".into(),
            spawn_model: "SynthCraft".into(),
        }
    }
}

fn refresh_state(st: &mut VcvBridgeUiState) {
    match vcv_bridge_health() {
        Ok(h) => {
            let in_patch = h
                .get("widget_in_patch")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if in_patch {
                match vcv_bridge_state() {
                    Ok(s) => {
                        st.modules = s
                            .get("modules")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        st.cables_count = s
                            .get("cables")
                            .and_then(Value::as_array)
                            .map(|c| c.len())
                            .unwrap_or(0);
                        st.connected = true;
                        st.status_line = format!(
                            "Connected :{} ({} modules, {} cables)",
                            vcv_bridge_port(),
                            st.modules.len(),
                            st.cables_count
                        );
                    }
                    Err(e) => {
                        st.connected = false;
                        st.status_line = e.to_string();
                    }
                }
            } else {
                st.connected = false;
                st.modules.clear();
                st.cables_count = 0;
                st.status_line = format!(
                    "Rack listening on :{} — add VCVBridge module to patch for live control",
                    vcv_bridge_port()
                );
            }
        }
        Err(_) => {
            st.connected = false;
            st.modules.clear();
            st.cables_count = 0;
            st.status_line = format!("VCVBridge offline on 127.0.0.1:{}", vcv_bridge_port());
        }
    }
}

/// Render a collapsible live VCV Rack 2 bridge control bar inside Workbench 1.
pub fn render_vcv_bridge_panel(ui: &mut egui::Ui) {
    let id = ui.make_persistent_id("synthcraft_vcv_bridge_ui_state");
    let mut st = ui
        .ctx()
        .data_mut(|d| d.get_temp::<VcvBridgeUiState>(id))
        .unwrap_or_default();

    let header = if st.connected {
        format!(
            "VCV Rack 2 Live Bridge (:{} · LIVE · {} modules)",
            vcv_bridge_port(),
            st.modules.len()
        )
    } else {
        format!("VCV Rack 2 Live Bridge (:{} · Offline)", vcv_bridge_port())
    };

    egui::CollapsingHeader::new(RichText::new(header).strong())
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let badge_color = if st.connected {
                    Color32::from_rgb(34, 197, 94)
                } else {
                    Color32::from_rgb(148, 163, 184)
                };
                ui.label(RichText::new(&st.status_line).small().color(badge_color));
                if ui.button("Probe / Refresh").clicked() {
                    refresh_state(&mut st);
                }
            });

            ui.horizontal_wrapped(|ui| {
                ui.label("Spawn:");
                ui.add(
                    egui::TextEdit::singleline(&mut st.spawn_plugin)
                        .desired_width(110.0)
                        .hint_text("Plugin"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut st.spawn_model)
                        .desired_width(110.0)
                        .hint_text("Model"),
                );
                if ui
                    .add_enabled(st.connected, egui::Button::new("+ Spawn in Rack 2"))
                    .clicked()
                {
                    let x = (st.modules.len() as f64) * 150.0;
                    match vcv_bridge_add_module(&st.spawn_plugin, &st.spawn_model, x, 0.0) {
                        Ok(_) => refresh_state(&mut st),
                        Err(e) => st.status_line = e.to_string(),
                    }
                }
            });

            if !st.modules.is_empty() {
                ui.separator();
                let mut remove_id: Option<i64> = None;
                let mut param_edit: Option<(i64, i64, f64)> = None;

                for m in &st.modules {
                    let mod_id = m.get("id").and_then(Value::as_i64).unwrap_or(-1);
                    let plugin = m.get("plugin").and_then(Value::as_str).unwrap_or("?");
                    let model = m.get("model").and_then(Value::as_str).unwrap_or("?");

                    ui.horizontal_wrapped(|ui| {
                        ui.strong(format!("{plugin}/{model}"));
                        ui.label(RichText::new(format!("#{mod_id}")).small().monospace());
                        if model != "VCVBridge" && ui.small_button("Remove").clicked() {
                            remove_id = Some(mod_id);
                        }
                    });

                    if let Some(params) = m.get("params").and_then(Value::as_array) {
                        ui.horizontal_wrapped(|ui| {
                            for p in params.iter().take(4) {
                                let pid = p.get("id").and_then(Value::as_i64).unwrap_or(0);
                                let pname = p.get("name").and_then(Value::as_str).unwrap_or("P");
                                let mut val =
                                    p.get("value").and_then(Value::as_f64).unwrap_or(0.0);
                                let min = p.get("min").and_then(Value::as_f64).unwrap_or(0.0);
                                let max = p.get("max").and_then(Value::as_f64).unwrap_or(1.0);
                                let slider = egui::Slider::new(&mut val, min..=max).text(pname);
                                if ui.add(slider).changed() {
                                    param_edit = Some((mod_id, pid, val));
                                }
                            }
                        });
                    }
                }

                if let Some(mid) = remove_id {
                    let _ = vcv_bridge_remove_module(mid);
                    refresh_state(&mut st);
                }
                if let Some((mid, pid, v)) = param_edit {
                    let _ = vcv_bridge_set_param(mid, pid, v);
                    refresh_state(&mut st);
                }
            }
        });

    ui.ctx().data_mut(|d| d.insert_temp(id, st));
}
