// To-do
use crate::app::Dashboard;
use crate::data::Todo;
use crate::ui_util::{eyebrow, primary_button};
use eframe::egui::{self, Align, Layout, RichText, TextEdit, Ui};

impl Dashboard {
    pub fn ui_todo(&mut self, ui: &mut Ui) {
        let c = self.colors;
        eyebrow(ui, &c, "To-do");
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let w = ui.available_width() - 90.0;
            let r = ui.add(
                TextEdit::singleline(&mut self.todo_input)
                    .hint_text("Nouvelle tâche, puis Entrée")
                    .desired_width(w),
            );
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if primary_button(ui, &c, "Ajouter").clicked() || enter {
                let text = self.todo_input.trim().to_string();
                if !text.is_empty() {
                    let id = self.data.new_id();
                    self.data.todos.push(Todo { id, text, done: false });
                    self.todo_input.clear();
                    self.dirty = true;
                }
                if enter {
                    r.request_focus();
                }
            }
        });
        ui.add_space(4.0);

        if self.data.todos.is_empty() {
            ui.label(
                RichText::new("Rien à faire pour l'instant. Ajoute ta première tâche ci-dessus.")
                    .size(13.0)
                    .color(c.muted),
            );
            return;
        }

        let mut remove: Option<usize> = None;
        for i in 0..self.data.todos.len() {
            ui.horizontal(|ui| {
                let mut done = self.data.todos[i].done;
                let text = self.data.todos[i].text.clone();
                let label = if done {
                    RichText::new(text).strikethrough().color(c.muted)
                } else {
                    RichText::new(text)
                };
                if ui.checkbox(&mut done, label).changed() {
                    self.data.todos[i].done = done;
                    self.dirty = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("×").on_hover_text("Supprimer").clicked() {
                        remove = Some(i);
                    }
                });
            });
        }
        if let Some(i) = remove {
            self.data.todos.remove(i);
            self.dirty = true;
        }

        if self.data.todos.iter().any(|t| t.done) {
            ui.add_space(4.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 22.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if ui
                        .link(RichText::new("Retirer les tâches faites").size(12.5).color(c.muted))
                        .clicked()
                    {
                        self.data.todos.retain(|t| !t.done);
                        self.dirty = true;
                    }
                },
            );
        }
    }
}
