use super::common::menu_button;
use super::{WordApp, json};
use crate::colors::Target;
use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Gap, Props as _, Show as _, ShowContainer as _};
use craft::ui::display::Divider;
use craft::ui::layout_components::Stack;
use craft::ui::list::ThumbAspect;
use craft::ui::menu::MenuItem;
use craft::ui::primitives::FacePaint;
use craft::ui::style::DataColor;

pub(super) fn design(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    row.group(RibbonGroup::new("Themes", crate::tl!("Themes"), IconId::new("themes").into()), |ui| {
        menu_button(
            ui,
            Button::new(crate::tl!("Themes")).icon(IconId::new("themes")).tooltip(crate::tl!("Themes")).arrangement(Arrangement::Stacked),
            crate::tl!("Themes"),
            Some("design.theme"),
            |ui, _| {
                // Built-in themes, then the user's own (Create New Theme…).
                let current = app.session.doc.settings.theme_name.clone();
                for t in wordcraft_engine::cmd::design::themes(&app.session) {
                    let label = if t.custom { t.name.clone() } else { crate::tl!(t.name.as_str()).to_string() };
                    MenuItem::command(CommandRef::with_params("design.theme", json!({"name": t.name})))
                        .label(label)
                        .radio_mark(t.name.eq_ignore_ascii_case(&current))
                        .sample(ThumbAspect::new(3, 1), accent_strip(&t))
                        .show(ui);
                }
                MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "createTheme"})))
                    .label(crate::tl!("Create New Theme…"))
                    .show(ui);
            },
        );
    });
    row.group(RibbonGroup::new("Document Formatting", crate::tl!("Document Formatting"), IconId::new("colors").into()), |ui| {
        super::galleries::style_sets(ui, app);
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            menu_button(
                ui,
                Button::new(crate::tl!("Colors")).icon(IconId::new("colors")).tooltip(crate::tl!("Theme Colors")),
                crate::tl!("Theme Colors"),
                Some("design.themeColors"),
                |ui, _| {
                    // Built-in themes, then the user's own (Create New Theme…).
                    let current = app.session.doc.settings.theme_name.clone();
                    for t in wordcraft_engine::cmd::design::themes(&app.session) {
                        let label = if t.custom { t.name.clone() } else { crate::tl!(t.name.as_str()).to_string() };
                        MenuItem::command(CommandRef::with_params("design.themeColors", json!({"name": t.name})))
                            .label(label)
                            .radio_mark(t.name.eq_ignore_ascii_case(&current))
                            .sample(ThumbAspect::new(3, 1), accent_strip(&t))
                            .show(ui);
                    }
                    MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "createTheme"})))
                        .label(crate::tl!("Customize Colors…"))
                        .show(ui);
                },
            );
            menu_button(
                ui,
                Button::new(crate::tl!("Fonts")).icon(crate::icons::spec("fonts")).tooltip(crate::tl!("Theme Fonts")),
                crate::tl!("Theme Fonts"),
                Some("design.themeFonts"),
                |ui, _| {
                    for t in wordcraft_engine::cmd::design::themes(&app.session) {
                        let (h, b) = (&t.heading, &t.body);
                        let name = if t.custom { t.name.clone() } else { crate::tl!(t.name.as_str()).to_string() };
                        let label = format!("{name}: {h} / {b}");
                        MenuItem::command(CommandRef::with_params("design.themeFonts", json!({"heading": h, "body": b}))).label(label).show(ui);
                    }
                },
            );
        });
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            menu_button(
                ui,
                Button::new(crate::tl!("Paragraph Spacing")).icon(IconId::new("paraSpacing")).tooltip(crate::tl!("Paragraph Spacing")),
                crate::tl!("Paragraph Spacing"),
                Some("design.paragraphSpacing"),
                |ui, _| {
                    for (l, v) in [
                        ("Default", "default"),
                        ("No Paragraph Space", "none"),
                        ("Compact", "compact"),
                        ("Tight", "tight"),
                        ("Open", "open"),
                        ("Relaxed", "relaxed"),
                        ("Double", "double"),
                    ] {
                        // "Open" here is roomy spacing, not the file verb: only a `spacing` row
                        // translates it, else it stays English.
                        let label = if l == "Open" { crate::i18n::get("spacing", l).unwrap_or(l) } else { crate::tl!(l) };
                        MenuItem::command(CommandRef::with_params("design.paragraphSpacing", json!({"value": v}))).label(label).show(ui);
                    }
                },
            );
            Button::command(CommandRef::with_params("design.effects", json!({})))
                .label(crate::tl!("Effects"))
                .icon(IconId::new("effectsDesign"))
                .show(ui);
            // Asks first, as Word does; `design.setDefault` itself never asks (#4237).
            Button::command(CommandRef::with_params("ui.dialog", json!({"name": "designSetDefault"})))
                .label(crate::tl!("Set as Default"))
                .icon(IconId::new("setDefault"))
                .show(ui);
        });
    });
    row.group(RibbonGroup::new("Page Background", crate::tl!("Page Background"), IconId::new("pageColor").into()), |ui| {
        menu_button(
            ui,
            Button::new(crate::tl!("Watermark"))
                .icon(crate::icons::spec("watermark"))
                .tooltip(crate::tl!("Watermark"))
                .arrangement(Arrangement::Stacked),
            crate::tl!("Watermark"),
            Some("design.watermark"),
            |ui, _| {
                for w in ["DRAFT", "CONFIDENTIAL", "DO NOT COPY", "SAMPLE", "ASAP", "URGENT"] {
                    MenuItem::command(CommandRef::with_params("design.watermark", json!({"text": w}))).label(crate::tl!(w)).show(ui);
                }
                Divider::horizontal().show(ui);
                MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "watermark"}))).label(crate::tl!("Custom Watermark…")).show(ui);
                MenuItem::command(CommandRef::with_params("design.watermark", json!({"remove": true})))
                    .label(crate::tl!("Remove Watermark"))
                    .show(ui);
            },
        );
        menu_button(
            ui,
            Button::new(crate::tl!("Page\nColor")).icon(IconId::new("pageColor")).tooltip(crate::tl!("Page Color")).arrangement(Arrangement::Stacked),
            crate::tl!("Page Color"),
            Some("design.pageColor"),
            |ui, _| {
                MenuItem::command(CommandRef::with_params("design.pageColor", json!({"color": null}))).label(crate::tl!("No Color")).show(ui);
                let _ = crate::colors::menu(ui, app, Target::cmd("design.pageColor"));
            },
        );
        Button::command(CommandRef::with_params("design.pageBorders", json!({})))
            .label(crate::tl!("Page\nBorders"))
            .icon(IconId::new("pageBorders"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
}

/// A theme's six accent colours side by side: the sample beside its name in the Themes and Colors menus.
fn accent_strip(t: &wordcraft_engine::cmd::design::Theme) -> FacePaint {
    let accents = t.accents;
    let key = accents.iter().fold(0u64, |k, c| (k << 8 ^ k >> 56) ^ (u64::from(c.0) << 16 | u64::from(c.1) << 8 | u64::from(c.2)));
    FacePaint::new(key, move |cx, r| {
        let cells = accents.iter().map(|c| DataColor::new(crate::theme::c32(*c))).collect();
        crate::dialogs_smart_art::paint_strip(cx, r, cells);
    })
}
