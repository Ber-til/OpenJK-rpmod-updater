//! OpenJK-rpmod Updater, retired: OpenJK-rpmod is installed and updated by the RPMod Launcher now.
//! All this does is say so. Arguments (0.2 starts it with its own) are ignored.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cleanup;

use eframe::egui;
use egui::{Color32, RichText};
use std::sync::Arc;

const ACCENT: Color32 = Color32::from_rgb(242, 190, 60);
const RPMOD_SITE: &str = "https://rpmod.jediholo.net/";

/// the release tag when GitHub Actions built it for one, otherwise Cargo.toml's version
const VERSION: &str = match option_env!("UPDATER_VERSION") {
    Some(v) if !v.is_empty() => v,
    _ => concat!("v", env!("CARGO_PKG_VERSION")),
};

struct App;

fn style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.scroll = egui::style::ScrollStyle::solid();
        style.spacing.button_padding = egui::vec2(14.0, 6.0);
        style.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.55);
        style.visuals.hyperlink_color = ACCENT;
        for (text_style, font) in style.text_styles.iter_mut() {
            font.size = match text_style {
                egui::TextStyle::Heading => 22.0,
                egui::TextStyle::Small => 12.0,
                _ => 15.0,
            };
        }
    });
}

fn primary(ui: &mut egui::Ui, text: &str) -> bool {
    ui.add(egui::Button::new(RichText::new(text).strong().color(Color32::BLACK)).fill(ACCENT)).clicked()
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).strong().color(ACCENT));
}

fn windows(ui: &mut egui::Ui) {
    section(ui, "Windows");
    ui.label(
        "Update the RPMod Launcher to version 0.5.2 or newer with the web installer from the RPMod website, \
         and keep using the Launcher from then on.",
    );
}

fn linux_and_macos(ui: &mut egui::Ui) {
    section(ui, "Linux and macOS");
    ui.label(
        "Use RPMod's RPMod-Updater.sh script, which does the same thing. It's in the rpmod folder of your GameData. \
         If you don't have it, take it from the Linux bundle on the RPMod website (for macOS too). From that rpmod folder, run:",
    );
    ui.label(RichText::new("./RPMod-Updater.sh").monospace().strong());
}

fn notice(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    ui.label(RichText::new("The OpenJK-rpmod Updater has been retired").heading());
    ui.label(
        "From Nov 29th 2026, OpenJK-rpmod is part of the RPMod Launcher, as an asset you can download and update through \
         the official RPMod Launcher, following its 0.5.2 update. From this day the OpenJK-rpmod Updater no longer works.",
    );
    // this system's first
    if cfg!(windows) {
        windows(ui);
        linux_and_macos(ui);
    } else {
        linux_and_macos(ui);
        windows(ui);
    }
    ui.add_space(8.0);
    ui.label(RichText::new("You can delete this program.").weak());
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::Panel::top("header").show(ui, |ui| {
            ui.add_space(10.0);
            ui.label(RichText::new("OpenJK-rpmod Updater").size(26.0).strong().color(ACCENT));
            ui.add_space(6.0);
        });

        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if primary(ui, "Open the RPMod website") {
                    ctx.open_url(egui::OpenUrl::new_tab(RPMOD_SITE));
                }
                if ui.button("Close").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(VERSION).small().weak());
                });
            });
            ui.add_space(6.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, notice);
        });
    }
}

fn main() -> eframe::Result {
    cleanup::clean_up();

    let mut viewport = egui::ViewportBuilder::default().with_title("OpenJK-rpmod Updater");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_inner_size([640.0, 560.0])
            .with_min_inner_size([480.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        "OpenJK-rpmod Updater",
        options,
        Box::new(|cc| {
            style(&cc.egui_ctx);
            Ok(Box::new(App))
        }),
    )
}
