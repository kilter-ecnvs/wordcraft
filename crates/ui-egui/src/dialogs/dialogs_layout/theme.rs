//! Create New Theme (Design › Themes and Colors): a name, the heading and body fonts, and the
//! eight theme colours. Save runs `design.createTheme`; Delete Theme (on a saved theme) runs
//! `design.deleteTheme`.

use craft::font_manager::picker::FontPickerSettings;
use craft::ui::contract::{Bind, Show as _, ShowContainer as _};
use craft::ui::form::Field;
use craft::ui::layout_components::Stack;
use craft::ui::patterns::form_dialogs::FormCx;
use craft::ui::runtime::env::Label;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::text::TextField;
use egui::Ui;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::WordApp;
use crate::colors::{AutoFace, ColorFieldEmpty, Palette};
use crate::dialogs::dialogs_para::{color_row, srgba, word};
use crate::dialogs::host::{Asks, ChildAnswer, WordForm};
use crate::widgets::font_box::{CatalogRef, font_picker};

/// The colour fields' keys (More Colors… answers come back under them).
const KEYS: [&str; 8] = ["text", "background", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6"];

/// The dialog's fields: the document's current theme to start from. `colors` are hex: Text/Background
/// (Dark 2, Light 2), then Accent 1–6; empty keeps the document's colour.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ThemeForm {
    pub name: String,
    pub heading: String,
    pub body: String,
    pub colors: [String; 8],
    /// The name is one of the user's saved themes (Delete Theme shows).
    #[serde(skip)]
    saved: bool,
    #[serde(skip)]
    document: [String; 8],
    #[serde(skip)]
    palette: Palette,
    #[serde(skip)]
    catalog: CatalogRef,
    #[serde(skip)]
    settings: FontPickerSettings,
}

impl ThemeForm {
    pub fn read(app: &WordApp) -> ThemeForm {
        let s = &app.session;
        let theme = &s.doc.settings.theme_colors;
        let colors = [2, 3, 4, 5, 6, 7, 8, 9].map(|i: usize| theme.get(i).copied().unwrap_or_default().hex());
        // The document's own theme when it's the user's (to change it), else a new name.
        let current = &s.doc.settings.theme_name;
        let name = if s.prefs.themes.iter().any(|t| t.name.eq_ignore_ascii_case(current)) {
            current.clone()
        } else {
            let custom = tl!("Custom");
            (1..).map(|n| format!("{custom} {n}")).find(|n| !s.prefs.themes.iter().any(|t| t.name.eq_ignore_ascii_case(n))).unwrap_or_default()
        };
        ThemeForm {
            name,
            heading: s.doc.settings.major_font.clone(),
            body: s.doc.settings.minor_font.clone(),
            document: colors.clone(),
            colors,
            ..ThemeForm::default()
        }
    }

    /// `design.createTheme` parameters for Save.
    pub fn params(&self) -> Value {
        let colors: Vec<&String> = self.colors.iter().zip(&self.document).map(|(c, d)| if c.is_empty() { d } else { c }).collect();
        json!({"name": self.name.trim(), "heading": self.heading, "body": self.body, "accents": &colors[2..], "text": colors[0], "background": colors[1]})
    }
}

impl WordForm for ThemeForm {
    fn key(&self) -> &'static str {
        "createTheme"
    }

    fn title(&self) -> Label {
        word(tl!("Create New Theme"))
    }

    fn ok_label(&self) -> Option<Label> {
        Some(word(tl!("Save")))
    }

    fn prepare(&mut self, app: &WordApp) {
        self.palette = Palette::of(app);
        self.catalog = CatalogRef(Some(app.font_catalog()));
        self.settings = app.font_picker_settings();
        let name = self.name.trim();
        self.saved = app.session.prefs.themes.iter().any(|t| t.name.eq_ignore_ascii_case(name));
    }

    fn write_back(&self, app: &mut WordApp) {
        app.set_font_picker_settings(self.settings.clone());
    }

    fn body(&mut self, ui: &mut Ui, _cx: &mut FormCx<'_, '_>, asks: &mut Vec<Asks>) -> bool {
        let palette = self.palette.clone();
        Stack::new().show(ui, |ui, _| {
            Field::new(word(tl!("Name:"))).show(ui, |ui, _| {
                TextField::new(word(tl!("Name:")), Bind::bound(&mut self.name)).show(ui);
            });
            if let Some(catalog) = self.catalog.get() {
                for (label, font) in [(tl!("Heading font:"), &mut self.heading), (tl!("Body font:"), &mut self.body)] {
                    Field::new(word(label)).show(ui, |ui, _| {
                        font_picker(word(label), Bind::bound(font), catalog, Bind::bound(&mut self.settings), &[], None).show(ui);
                    });
                }
            }
            for (i, value) in self.colors.iter_mut().enumerate() {
                let label = match i {
                    0 => tl!("Text:").to_string(),
                    1 => tl!("Background:").to_string(),
                    n => crate::i18n::fmt(tl!("Accent {n}:"), &[("n", &(n - 1).to_string())]),
                };
                let face = srgba(wordcraft_doc::Rgb::parse(&self.document[i]).unwrap_or_default());
                let empty = ColorFieldEmpty::Automatic { label: word(tl!("Automatic")), value: "", face: AutoFace::One(face) };
                Field::new(word(&label)).show(ui, |ui, _| color_row(ui, KEYS[i], &word(&label), value, &empty, &palette, asks));
            }
        });
        !self.name.trim().is_empty()
    }

    fn commands(&self) -> Vec<(String, Value)> {
        vec![("design.createTheme".to_string(), self.params())]
    }

    fn extra_buttons(&self) -> Vec<FooterButton> {
        if self.saved { vec![FooterButton::new(word(tl!("Delete Theme")), DialogRole::Other)] } else { Vec::new() }
    }

    fn extra(&mut self, _at: usize) -> Vec<(String, Value)> {
        vec![("design.deleteTheme".to_string(), json!({"name": self.name.trim()}))]
    }

    fn answer(&mut self, answer: ChildAnswer) {
        if let ChildAnswer::Color { field, hex } = answer
            && let Some(i) = KEYS.iter().position(|k| *k == field)
        {
            self.colors[i] = hex;
        }
    }
}

