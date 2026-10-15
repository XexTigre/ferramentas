//! Experimental proposals use the existing headless engine behind a restricted control bridge.
use designcraft_engine::{Session, proposal::Proposal};
use designcraft_mcp::{Backend, Headless};
use designcraft_render::RenderOptions;
use serde_json::{Value, json};

const COMMANDS: &[&str] = &[
    "document.inspect",
    "story.get",
    "story.setText",
    "story.replaceRange",
    "text.select",
    "selection.set",
    "type.char",
    "object.fill",
    "edit.undo",
    "edit.redo",
];

pub enum Action {
    None,
    Apply,
    Discard,
}

pub struct Preview {
    pub base: Proposal,
    pub backend: Headless,
    items: Vec<u64>,
    stories: Vec<u64>,
    page: usize,
    textures: Option<(egui::TextureHandle, egui::TextureHandle)>,
    rendered_revision: Option<u64>,
    editor_story: Option<u64>,
    editor_text: String,
    size: f64,
    error: Option<String>,
    pending_text: bool,
    pending_size: bool,
}

impl Preview {
    pub fn begin(source: &Session) -> Result<Self, String> {
        let (base, mut session) = Proposal::begin(source).map_err(|e| e.to_string())?;
        // Text edits in this MVP must not implicitly create pages through smart reflow.
        session.prefs.smart_text_reflow = false;
        let st = session.doc().map_err(|e| e.to_string())?;
        let items: Vec<_> = st.selection.items.iter().map(|i| i.0).collect();
        let stories: Vec<_> = st
            .doc
            .stories
            .iter()
            .filter(|(id, story)| st.selection.text.is_some_and(|t| t.story == **id) || story.frames.iter().any(|f| items.contains(&f.0)))
            .map(|(id, _)| id.0)
            .collect();
        if items.is_empty() && stories.is_empty() {
            return Err("Selecione um quadro ou texto no original antes de criar a proposta".into());
        }
        let mut backend = Headless::new();
        backend.session = session;
        Ok(Self {
            base,
            backend,
            items,
            stories,
            page: 0,
            textures: None,
            rendered_revision: None,
            editor_story: None,
            editor_text: String::new(),
            size: 12.0,
            error: None,
            pending_text: false,
            pending_size: false,
        })
    }

    fn validate_command(&self, id: &str, params: &Value) -> Result<(), String> {
        if !COMMANDS.contains(&id) {
            return Err(format!("Comando fora do MVP de propostas: {id}"));
        }
        if let Some(ids) = params.get("ids") {
            let ids = ids.as_array().ok_or("ids deve ser uma lista")?;
            if ids.is_empty() || ids.iter().any(|i| !i.as_u64().is_some_and(|n| self.items.contains(&n))) {
                return Err("A proposta só pode editar os objetos selecionados na origem".into());
            }
        }
        let selected_frame = id == "story.get"
            && (params.get("frame").and_then(Value::as_u64).is_some_and(|n| self.items.contains(&n))
                || (params.get("frame").is_none() && params.get("story").is_none()));
        if matches!(id, "story.setText" | "story.replaceRange" | "story.get" | "text.select")
            && !selected_frame
            && !params.get("story").and_then(Value::as_u64).is_some_and(|n| self.stories.contains(&n))
        {
            return Err("O texto não pertence à seleção da proposta".into());
        }
        if id == "selection.set" && (params.get("ids").is_none() || params.as_object().is_none_or(|p| p.keys().any(|k| k != "ids"))) {
            return Err("Use somente ids da seleção original".into());
        }
        if matches!(id, "story.setText" | "story.replaceRange") && params.get("text").and_then(Value::as_str).is_none_or(|t| t.len() > 100_000) {
            return Err("Texto ausente ou maior que 100 mil bytes".into());
        }
        if id == "type.char" {
            let attrs = params.get("attrs").unwrap_or(params).as_object().ok_or("Atributos inválidos")?;
            if attrs.is_empty() || attrs.keys().any(|k| !matches!(k.as_str(), "size" | "fill")) {
                return Err("O MVP permite somente tamanho e cor do texto".into());
            }
            if let Some(size) = attrs.get("size")
                && !size.as_f64().is_some_and(|n| n.is_finite() && (1.0..=500.0).contains(&n))
            {
                return Err("Tamanho deve estar entre 1 e 500 pontos".into());
            }
        }
        Ok(())
    }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        if !params.is_object() {
            return Err("Os parâmetros da proposta devem ser um objeto JSON".into());
        }
        match method {
            "engine.commands" => {
                let mut commands = self.backend.call(method, params)?;
                if let Some(list) = commands.as_array_mut() {
                    list.retain(|c| c.get("id").and_then(Value::as_str).is_some_and(|id| COMMANDS.contains(&id)));
                }
                Ok(commands)
            }
            "document.inspect" => self.backend.call(method, params),
            "engine.execute" => {
                let id = params.get("command").and_then(Value::as_str).ok_or("Comando ausente")?;
                self.validate_command(id, params.get("params").unwrap_or(&Value::Null))?;
                let result = self.backend.call(method, params)?;
                self.rendered_revision = None;
                self.editor_story = None;
                Ok(result)
            }
            "ui.render" => {
                if params.get("path").is_some() || params.get("bleed").is_some_and(|v| v != &Value::Bool(false)) {
                    return Err("A prévia não grava arquivos nem renderiza sangria".into());
                }
                let scale = params.get("scale").and_then(Value::as_f64).unwrap_or(0.5);
                let page = match params.get("page") {
                    None => 0,
                    Some(p) => p.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or("Página inválida")?,
                };
                self.check_render(page, scale)?;
                let mut params = params;
                params["scale"] = json!(scale);
                self.backend.call(method, params)
            }
            _ => Err(format!("Operação indisponível na proposta: {method}")),
        }
    }

    pub fn scoped_call(&mut self, source: &Session, uid: Option<u64>, method: &str, params: Value) -> Result<Value, String> {
        if uid != Some(self.base.draft_uid) {
            return Err("Proposta descartada, substituída ou sem vínculo válido".into());
        }
        self.base.check(source).map_err(|e| e.to_string())?;
        self.call(method, params)
    }

    fn can_apply(&self, source: &Session, busy: bool) -> bool {
        !busy
            && self.base.check(source).is_ok()
            && !self.pending_text
            && !self.pending_size
            && self.error.is_none()
            && self.rendered_revision.is_some()
            && self.rendered_revision == self.backend.session.active().map(|s| s.revision)
    }

    pub fn has_pending_fields(&self) -> bool {
        self.pending_text || self.pending_size
    }

    fn check_render(&self, page: usize, scale: f64) -> Result<(), String> {
        let doc = &self.backend.session.doc().map_err(|e| e.to_string())?.doc;
        let bounds = doc.page(page).ok_or("Página indisponível")?.bounds();
        let w = (bounds.width() * scale).ceil();
        let h = (bounds.height() * scale).ceil();
        if !scale.is_finite()
            || !(0.05..=1.0).contains(&scale)
            || !w.is_finite()
            || !h.is_finite()
            || w <= 0.0
            || h <= 0.0
            || w > 4096.0
            || h > 4096.0
            || w * h > 4_000_000.0
        {
            return Err("Dimensões da prévia excedem o limite do MVP".into());
        }
        Ok(())
    }

    fn render(&mut self, ctx: &egui::Context) -> Result<(), String> {
        self.rendered_revision = None;
        self.check_render(self.page, 0.5)?;
        let st = self.backend.session.doc().map_err(|e| e.to_string())?;
        let revision = st.revision;
        let proposed = st.doc.clone();
        let mut textures = Vec::new();
        for (name, doc) in [("proposal-original", &self.base.original), ("proposal-draft", &proposed)] {
            let img = self
                .backend
                .renderer
                .render_page(doc, &self.backend.session.cache, self.page, 0.5, false, &RenderOptions { printing_only: true, ..Default::default() })
                .ok_or("Página indisponível para prévia")?;
            let color = egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.to_straight());
            textures.push(ctx.load_texture(name, color, egui::TextureOptions::LINEAR));
        }
        let mut textures = textures.into_iter();
        if let (Some(a), Some(b)) = (textures.next(), textures.next()) {
            self.textures = Some((a, b));
            self.rendered_revision = Some(revision);
        }
        Ok(())
    }

    fn edit(&mut self, command: &str, params: Value) {
        if let Err(e) = self.call("engine.execute", json!({"command":command,"params":params})) {
            self.error = Some(e);
        } else {
            self.error = None;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, source: &Session, busy: bool) -> Action {
        let mut action = Action::None;
        egui::CollapsingHeader::new("Proposta experimental — original preservado").default_open(true).show(ui, |ui| {
            let conflict = self.base.check(source).err().map(|e| e.to_string());
            if let Some(e) = &conflict {
                ui.colored_label(egui::Color32::YELLOW, e);
            }
            let count = self.base.original.page_count().max(1);
            let mut page = self.page + 1;
            if ui.add(egui::DragValue::new(&mut page).range(1..=count).prefix("Página ")).changed() {
                self.page = page.saturating_sub(1);
                self.rendered_revision = None;
            }
            if self.rendered_revision.is_none()
                && !busy
                && let Err(e) = self.render(ui.ctx())
            {
                self.error = Some(e);
            }
            if let Some((a, b)) = &self.textures {
                ui.columns(2, |columns| {
                    for (column, texture, label) in [(0, a, "Original"), (1, b, "Proposta")] {
                        if let Some(column) = columns.get_mut(column) {
                            column.label(label);
                            let width = column.available_width();
                            column.add(
                                egui::Image::new(texture).fit_to_exact_size(egui::vec2(width, width * texture.size_vec2().y / texture.size_vec2().x)),
                            );
                        }
                    }
                });
            }
            ui.add_enabled_ui(!busy && conflict.is_none(), |ui| {
                let mut selected = self.editor_story;
                egui::ComboBox::from_id_salt("proposal-story")
                    .selected_text(selected.map(|id| format!("Texto {id}")).unwrap_or("Escolha o texto".into()))
                    .show_ui(ui, |ui| {
                        for id in &self.stories {
                            ui.selectable_value(&mut selected, Some(*id), format!("Texto {id}"));
                        }
                    });
                if selected != self.editor_story {
                    self.editor_story = selected;
                    self.editor_text = selected
                        .and_then(|id| self.backend.session.active()?.doc.stories.iter().find(|(sid, _)| sid.0 == id).map(|(_, s)| s.text.clone()))
                        .unwrap_or_default();
                    self.pending_text = false;
                    self.pending_size = false;
                }
                if let Some(story) = self.editor_story {
                    if ui.add(egui::TextEdit::multiline(&mut self.editor_text).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                        self.pending_text = true;
                    }
                    if ui.button("Atualizar texto da proposta").clicked() {
                        self.edit("story.setText", json!({"story":story,"text":self.editor_text}));
                        if self.error.is_none() {
                            self.pending_text = false;
                            self.editor_story = Some(story);
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.add(egui::DragValue::new(&mut self.size).range(1.0..=500.0).suffix(" pt")).changed() {
                            self.pending_size = true;
                        }
                        if ui.button("Atualizar tamanho").clicked() {
                            let len = self
                                .backend
                                .session
                                .active()
                                .and_then(|s| s.doc.stories.iter().find(|(sid, _)| sid.0 == story).map(|(_, s)| s.text.len()))
                                .unwrap_or(0);
                            self.edit("text.select", json!({"story":story,"anchor":0,"focus":len}));
                            if self.error.is_none() {
                                self.edit("type.char", json!({"attrs":{"size":self.size}}));
                            }
                            if self.error.is_none() {
                                self.pending_size = false;
                                self.editor_story = Some(story);
                            }
                        }
                    });
                    let colors = self
                        .backend
                        .session
                        .active()
                        .map(|s| s.doc.swatches.iter().map(|sw| sw.name.clone()).collect::<Vec<_>>())
                        .unwrap_or_default();
                    egui::ComboBox::from_id_salt("proposal-color").selected_text("Alterar cor do texto").show_ui(ui, |ui| {
                        for color in colors {
                            if ui.button(&color).clicked() {
                                let len = self
                                    .backend
                                    .session
                                    .active()
                                    .and_then(|s| s.doc.stories.iter().find(|(sid, _)| sid.0 == story).map(|(_, s)| s.text.len()))
                                    .unwrap_or(0);
                                self.edit("text.select", json!({"story":story,"anchor":0,"focus":len}));
                                if self.error.is_none() {
                                    self.edit("type.char", json!({"attrs":{"fill":color}}));
                                }
                                if self.error.is_none() {
                                    self.editor_story = Some(story);
                                }
                            }
                        }
                    });
                }
            });
            if let Some(e) = &self.error {
                ui.colored_label(egui::Color32::LIGHT_RED, e);
            }
            if self.pending_text || self.pending_size {
                ui.small("Atualize os campos alterados para incluí-los na proposta antes de aplicar.");
            }
            if self.rendered_revision.is_none() {
                ui.small("Prévia desatualizada; aguarde a atualização antes de aplicar.");
            }
            let can_apply = self.can_apply(source, busy);
            ui.horizontal(|ui| {
                if ui.add_enabled(can_apply, egui::Button::new("Aplicar")).clicked() {
                    action = Action::Apply;
                }
                if ui.add_enabled(!busy, egui::Button::new("Descartar")).clicked() {
                    action = Action::Discard;
                }
            });
            ui.small("A aplicação é uma única ação de Desfazer. Propostas não são restauradas após fechar o aplicativo.");
        });
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn preview() -> (Session, Preview) {
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        let f = s.execute("frame.create", &json!({"rect":[0,0,100,100],"content":"text","text":"Original"})).unwrap();
        s.execute("selection.set", &json!({"ids":[f["id"]]})).unwrap();
        let p = Preview::begin(&s).unwrap();
        (s, p)
    }
    #[test]
    fn restricted_backend_cannot_save_create_or_touch_unselected_stories() {
        let (s, mut p) = preview();
        let original = s.doc().unwrap().doc.clone();
        for (m, v) in [
            ("app.save", json!({"path":"forbidden.designcraft"})),
            ("engine.execute", json!({"command":"frame.create","params":{}})),
            ("ui.render", json!({"path":"forbidden.png"})),
            ("engine.execute", json!({"command":"story.setText","params":{"story":99999,"text":"no"}})),
            ("engine.execute", json!({"command":"type.char","params":{"attrs":{"fontFamily":"unavailable"}}})),
        ] {
            assert!(p.call(m, v).is_err());
        }
        assert_eq!(s.doc().unwrap().doc, original);
        for params in [Value::Null, json!(1), json!("invalid"), json!([])] {
            assert!(p.call("ui.render", params).is_err());
        }
    }
    #[test]
    fn proposed_text_is_visible_only_after_explicit_apply() {
        let (mut s, mut p) = preview();
        let story = p.stories[0];
        p.call("engine.execute", json!({"command":"story.setText","params":{"story":story,"text":"Proposta"}})).unwrap();
        assert_eq!(s.doc().unwrap().doc.stories.values().next().unwrap().text, "Original");
        p.base.apply(&mut s, &p.backend.session).unwrap();
        assert_eq!(s.doc().unwrap().doc.stories.values().next().unwrap().text, "Proposta");
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.doc().unwrap().doc.stories.values().next().unwrap().text, "Original");
    }

    #[test]
    fn late_requests_cannot_modify_a_replacement_proposal() {
        let (s, old) = preview();
        let old_uid = old.base.draft_uid;
        drop(old);
        let mut p = Preview::begin(&s).unwrap();
        let story = p.stories[0];
        let edit = json!({"command":"story.setText","params":{"story":story,"text":"Late response"}});
        assert!(p.scoped_call(&s, Some(old_uid), "engine.execute", edit.clone()).is_err());
        assert!(p.scoped_call(&s, None, "engine.execute", edit).is_err());
        assert_eq!(p.backend.session.doc().unwrap().doc.stories.values().next().unwrap().text, "Original");
    }

    #[test]
    fn rendering_and_manual_edits_must_be_current_before_apply() {
        let (s, mut p) = preview();
        let ctx = egui::Context::default();
        assert!(!p.can_apply(&s, false));
        p.render(&ctx).unwrap();
        assert!(p.can_apply(&s, false));
        assert!(!p.can_apply(&s, true));
        p.pending_text = true;
        assert!(!p.can_apply(&s, false));
        p.pending_text = false;
        let story = p.stories[0];
        p.call("engine.execute", json!({"command":"story.setText","params":{"story":story,"text":"Texto novo"}})).unwrap();
        assert!(!p.can_apply(&s, false));
        p.render(&ctx).unwrap();
        assert!(p.can_apply(&s, false));
        assert!(p.call("ui.render", json!({"scale":100})).is_err());
    }

    #[test]
    fn source_change_stops_further_mcp_edits() {
        let (mut s, mut p) = preview();
        let story = p.stories[0];
        s.execute("story.setText", &json!({"story":story,"text":"Edição manual"})).unwrap();
        assert!(
            p.scoped_call(&s, Some(p.base.draft_uid), "engine.execute", json!({"command":"story.setText","params":{"story":story,"text":"IA"}}))
                .is_err()
        );
        assert_eq!(s.doc().unwrap().doc.stories.values().next().unwrap().text, "Edição manual");
        assert_eq!(p.backend.session.doc().unwrap().doc.stories.values().next().unwrap().text, "Original");
    }
}
