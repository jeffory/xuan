use std::path::{Path, PathBuf};

use image::RgbaImage;
use uuid::Uuid;
use xuan::i18n::tr;

use super::{Dialog, Document, EditorApp, Layer, Point, Session, widgets};

/// Everything dropped together: files, images that came as bytes (dragged out of a
/// browser), and where on which document it landed, if the platform says.
#[derive(Default)]
pub(super) struct Dropped {
    pub(super) paths: Vec<PathBuf>,
    pub(super) images: Vec<(String, RgbaImage)>,
    pub(super) at: Option<(Uuid, Point)>,
}

impl From<Vec<PathBuf>> for Dropped {
    fn from(paths: Vec<PathBuf>) -> Self {
        Self {
            paths,
            ..Default::default()
        }
    }
}

/// A drop waiting on the "insert as layer or open as new document" choice.
pub(super) struct DropPrompt {
    images: Vec<PathBuf>,
    pixels: Vec<(String, RgbaImage)>,
    projects: Vec<PathBuf>,
    at: Option<(Uuid, Point)>,
}

fn is_project(path: &Path) -> bool {
    path.is_dir() || path.extension().is_some_and(|e| e == "xuan")
}

/// A `.cube` file, which adds a Color Lookup adjustment layer rather than opening.
fn is_lookup_table(path: &Path) -> bool {
    !path.is_dir()
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("cube"))
}

impl EditorApp {
    /// True while something else owns the window and keyboard shortcuts and drops must wait.
    pub(super) fn drops_blocked(&self) -> bool {
        self.dialog.is_some()
            || self.color_range.is_some()
            || !self.photoshop_imports.is_empty()
            || self.develop_close_requested.is_some()
            || self.job.is_some()
            || self.error.is_some()
            || self.close_tab.is_some()
            || self.close_app
    }

    /// Queues one drop (all files dropped together) for handling.
    pub(super) fn queue_drop(&mut self, drop: impl Into<Dropped>) {
        let drop = drop.into();
        // A folder or zip dropped on Manage Plugins or the install window is
        // a plugin to install, not a document to open.
        if matches!(self.dialog, Some(Dialog::Plugins | Dialog::PluginInstall))
            && drop.images.is_empty()
            && let [path] = drop.paths.as_slice()
            && super::plugin_install::installable(path)
        {
            self.stage_plugin_install(&path.clone());
            return;
        }
        if !drop.paths.is_empty() || !drop.images.is_empty() {
            self.pending_drops.push_back(drop);
        }
    }

    /// Queues what egui reports dropped this frame; `at` is where it landed, in points.
    pub(super) fn queue_dropped_files(
        &mut self,
        files: Vec<egui::DroppedFile>,
        at: Option<egui::Pos2>,
    ) {
        let mut drop = Dropped {
            at: at.and_then(|at| self.drop_point(at)),
            ..Default::default()
        };
        for file in files {
            if let Some(path) = file.path {
                drop.paths.push(path);
            } else if let Some(bytes) = file.bytes {
                match decode(&bytes) {
                    Ok(pixels) => drop.images.push((tr("Dropped image").into(), pixels)),
                    Err(error) => {
                        self.error = Some(format!(
                            "{}\n\n{error:#}",
                            tr("Could not open the dropped image")
                        ));
                    }
                }
            }
        }
        self.queue_drop(drop);
    }

    /// The document point under `at` when it is over the canvas, with that document's id.
    fn drop_point(&self, at: egui::Pos2) -> Option<(Uuid, Point)> {
        let session = self.session()?;
        if !self.canvas_viewport?.contains(at) {
            return None;
        }
        let origin = self.canvas_rect?.min;
        let point = (at - origin) / session.zoom;
        Some((session.document.id, Point::new(point.x, point.y)))
    }

    /// Handles queued drops until one needs a dialog or the window becomes busy.
    pub(super) fn process_drops(&mut self) {
        // Develop cannot take layers or other documents, so drops wait for it to close.
        while !self.drops_blocked() && self.develop.is_none() {
            let Some(drop) = self.pending_drops.pop_front() else {
                return;
            };
            self.handle_drop(drop);
        }
    }

    fn handle_drop(&mut self, mut drop: Dropped) {
        // A lookup table opens the adjustment dialog; the rest of the drop waits for it.
        if let Some(index) = drop.paths.iter().position(|p| is_lookup_table(p)) {
            let table = drop.paths.remove(index);
            if !drop.paths.is_empty() || !drop.images.is_empty() {
                self.pending_drops.push_front(drop);
            }
            if self.sessions.is_empty() {
                self.error = Some(tr("Open an image before adding a colour lookup table").into());
            } else {
                self.load_color_lookup(&table, true);
            }
            return;
        }
        let (projects, images): (Vec<_>, Vec<_>) =
            drop.paths.into_iter().partition(|p| is_project(p));
        let prompt = DropPrompt {
            images,
            pixels: drop.images,
            projects,
            at: drop.at,
        };
        if prompt.count() == 0 || self.sessions.is_empty() {
            for path in prompt.projects.iter().chain(&prompt.images) {
                self.open_path(path, false);
            }
            for (name, pixels) in prompt.pixels {
                self.open_image_document(name, pixels);
            }
            return;
        }
        // Projects open after the choice so layers land in the document that was open.
        self.drop_prompt = Some(prompt);
        self.dialog = Some(Dialog::DropChoice);
    }

    pub(super) fn drop_dialog(&mut self, ctx: &egui::Context) {
        let Some(prompt) = &self.drop_prompt else {
            self.dialog = None;
            return;
        };
        let count = prompt.count();
        let mut choice = None;
        widgets::Window::new(tr("Add dropped files"))
            .default_width(420.0)
            .show_with_footer(
                ctx,
                |ui| {
                    ui.label(if count == 1 {
                        tr("Insert the dropped file as a layer, or open it as a new document?")
                    } else {
                        tr("Insert the dropped files as layers, or open them as new documents?")
                    });
                },
                |ui, ()| {
                    let mut open = false;
                    let response = widgets::dialog_footer(
                        ui,
                        widgets::FooterButtons::commit(tr("Insert as layer")),
                        |ui| {
                            open = widgets::button(ui, tr("Open as new document")).clicked();
                        },
                    );
                    if response.cancel {
                        choice = Some(None);
                    } else if open {
                        choice = Some(Some(false));
                    } else if response.commit {
                        choice = Some(Some(true));
                    }
                },
            );
        if choice.is_none() {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                choice = Some(None);
            } else if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                choice = Some(Some(true));
            }
        }
        let Some(choice) = choice else { return };
        let prompt = self.drop_prompt.take().unwrap();
        self.finish_drop(prompt, choice);
    }

    fn finish_drop(&mut self, prompt: DropPrompt, choice: Option<bool>) {
        self.dialog = None;
        match choice {
            Some(true) => {
                let current = self.session().map(|s| s.document.id);
                self.place_at = prompt
                    .at
                    .filter(|(document, _)| Some(*document) == current)
                    .map(|(_, point)| point);
                self.insert_layers(&prompt.images, prompt.pixels);
                self.place_at = None;
            }
            Some(false) => {
                for path in &prompt.images {
                    self.open_path(path, false);
                }
                for (name, pixels) in prompt.pixels {
                    self.open_image_document(name, pixels);
                }
            }
            None => {}
        }
        for path in &prompt.projects {
            self.open_path(path, false);
        }
    }

    /// Opens pixels that have no file as a new, unsaved document.
    fn open_image_document(&mut self, name: String, pixels: RgbaImage) {
        let document = Document::new(pixels.width(), pixels.height()).map(|mut document| {
            let layer = Layer::image(name.clone(), pixels);
            document.select(layer.id, false);
            document.layers = vec![layer];
            document
        });
        match document {
            Ok(document) => {
                let mut session = Session::new(document, name, None);
                session.history.mark_modified();
                self.sessions.push(session);
                self.current = self.sessions.len() - 1;
                self.mask_target = false;
            }
            Err(error) => self.error = Some(format!("{error:#}")),
        }
    }
}

impl DropPrompt {
    /// How many images the drop would insert or open.
    fn count(&self) -> usize {
        self.images.len() + self.pixels.len()
    }
}

/// Decodes an image dragged in as bytes, refusing sizes Xuan cannot hold.
fn decode(bytes: &[u8]) -> anyhow::Result<RgbaImage> {
    let reader = || image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format();
    let (width, height) = reader()?.into_dimensions()?;
    xuan::document::validate_size(width, height)?;
    Ok(reader()?.decode()?.to_rgba8())
}

#[cfg(test)]
impl EditorApp {
    /// Resolves the open prompt like a button press: `None` cancels.
    pub(super) fn drop_choose_for_test(&mut self, choice: Option<bool>) {
        let prompt = self.drop_prompt.take().unwrap();
        self.finish_drop(prompt, choice);
    }
}
