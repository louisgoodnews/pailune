//! The per-frame update of the eframe app: panels, pages, dialogs, then the actions they return.

use crate::ui::{Action, PailuneApp, Tab, views};
use eframe::egui;

impl eframe::App for PailuneApp {
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.sync_appearance(ui.ctx());
        self.guard_close(ui.ctx());
        if std::mem::take(&mut self.focus_requested) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        let mut actions: Vec<Action> = crate::ui::shortcuts::collect(ui.ctx(), self);
        crate::ui::shortcuts::drop_hint(ui.ctx());
        actions.extend(
            egui::Panel::top("header")
                .show(ui, |ui| views::header::show(ui, self))
                .inner,
        );
        actions.extend(
            egui::Panel::bottom("status")
                .show(ui, |ui| views::status_bar::show(ui, self))
                .inner,
        );
        if !self.jobs.is_empty() {
            egui::Panel::bottom("jobs")
                .resizable(true)
                .default_size(120.0)
                .min_size(60.0)
                .show(ui, |ui| views::jobs::show(ui, self));
        }
        if self.tab == Tab::Mods && self.mods.selected.is_some() {
            let details = egui::Panel::right("details")
                .default_size(360.0)
                .resizable(true)
                .show(ui, |ui| views::mod_details::show(ui, self))
                .inner;
            actions.extend(details);
        }
        let page = egui::CentralPanel::default()
            .show(ui, |ui| match self.tab {
                Tab::Mods => views::mod_list::show(ui, self),
                Tab::Saves => views::saves::show(ui, self),
                Tab::DataBrowser => views::data_browser::show(ui, self),
                Tab::Creator => views::creator::show(ui, self),
                Tab::Profiles => views::profiles::show(ui, self),
                Tab::Nexus => views::nexus::show(ui, self),
                Tab::Log => views::log::show(ui, self),
                Tab::Settings => views::settings::show(ui, self),
            })
            .inner;
        actions.extend(page);
        actions.extend(views::readme::show(ui.ctx(), self.mods.readme.as_ref()));
        actions.extend(views::confirm::show(ui.ctx(), self.confirm.as_ref()));
        actions.extend(views::create_mod::show(ui.ctx(), &mut self.mods.create_mod));
        actions.extend(views::package_mod::show(
            ui.ctx(),
            &mut self.mods.package_mod,
        ));
        actions.extend(views::spawn_project::show(
            ui.ctx(),
            &mut self.mods.spawn_project,
        ));
        actions.extend(views::incoming::show(ui.ctx(), &self.nexus.incoming));
        let installed = self
            .nexus
            .preview
            .as_ref()
            .and_then(|p| self.nexus.collections.iter().find(|c| c.slug == p.slug));
        actions.extend(views::collection_preview::show(
            ui.ctx(),
            self.nexus.preview.as_ref(),
            installed,
        ));
        actions.extend(views::guide::show(ui.ctx(), self));
        actions.extend(views::missing::show(ui.ctx(), self));
        actions.extend(views::notifications::toasts(ui.ctx(), self));
        actions.extend(views::notifications::center(ui.ctx(), self));
        if self.setup_open {
            actions.extend(views::setup::show(ui.ctx(), self));
        }
        actions.into_iter().for_each(|action| self.dispatch(action));
        let requests = std::mem::take(&mut self.window);
        if let Some(text) = requests.clipboard {
            ui.ctx().copy_text(text);
        }
        if requests.quit {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
