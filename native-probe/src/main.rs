mod document;
#[cfg(test)]
mod tests;
use anyhow::Result;
use document::{compiler, Document};
use rune::{col, el, row, text, text_input, tok, App, AppSpec, Cx, El, TextEdit};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tmpltr::typst::TypstCompiler;

enum Preview {
    Loading,
    Ready(usize),
    Failed(String),
}

struct Card {
    path: PathBuf,
    preview: Preview,
}

struct State {
    compiler: Arc<TypstCompiler>,
    cards: Vec<Card>,
    docs: Vec<Document>,
    open: Option<usize>,
    slot: Option<String>,
    input: TextEdit,
    status: String,
}
impl State {
    fn open_library(paths: Vec<PathBuf>) -> Result<Self> {
        let cards = paths
            .into_iter()
            .map(|path| Card {
                path,
                preview: Preview::Loading,
            })
            .collect();
        Ok(Self {
            compiler: Arc::new(compiler()?),
            cards,
            docs: Vec::new(),
            open: None,
            slot: None,
            input: TextEdit::new(""),
            status: String::new(),
        })
    }
    fn finish_preview(&mut self, index: usize, result: Result<Document>) {
        self.cards[index].preview = match result {
            Ok(doc) => {
                self.docs.push(doc);
                Preview::Ready(self.docs.len() - 1)
            }
            Err(err) => Preview::Failed(err.to_string()),
        };
    }

    fn choose(&mut self, index: usize) {
        match &self.cards[index].preview {
            Preview::Ready(doc) => {
                self.open = Some(*doc);
                self.clear_field();
            }
            Preview::Failed(reason) => {
                self.status = format!("{}: {reason}", name(&self.cards[index].path))
            }
            Preview::Loading => {}
        }
    }

    fn select(&mut self, key: String) {
        if self.pending() {
            self.status = "Apply or cancel the current field first.".into();
            return;
        }
        match self.docs[self.open.unwrap()].value(&key) {
            Ok(v) => {
                self.input = TextEdit::new(v);
                self.slot = Some(key);
                self.status.clear()
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    fn pending(&self) -> bool {
        self.open
            .zip(self.slot.as_ref())
            .is_some_and(|(i, k)| self.docs[i].value(k).ok().as_ref() != Some(&self.input.text))
    }
    fn clear_field(&mut self) {
        self.slot = None;
        self.input = TextEdit::new("");
        self.status.clear();
    }
    fn apply(&mut self) {
        if let (Some(i), Some(key)) = (self.open, self.slot.as_deref()) {
            self.status = match self.docs[i].apply(&self.compiler, key, &self.input.text) {
                Ok(()) => "Draft updated. Original file unchanged.".into(),
                Err(e) => e.to_string(),
            };
        }
    }
    fn output(&mut self, pdf: bool) {
        if self.pending() {
            self.status = "Apply your field change before writing.".into();
            return;
        }
        let doc = &self.docs[self.open.unwrap()];
        let out = if pdf {
            doc.export(&self.compiler)
        } else {
            doc.save_copy()
        };
        self.status = match out {
            Ok(p) => format!("Wrote {}", name(&p)),
            Err(e) => format!("Not written: {e}"),
        };
    }
}
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn action(label: &'static str, run: impl Fn(&mut State) + 'static) -> El {
    let t = tok::theme(true);
    row()
        .key(label)
        .role("button")
        .label(label)
        .focusable(true)
        .h(44.)
        .px(12.)
        .center_y()
        .fill(t.card)
        .child(text(label).color(t.text))
        .on_press(run)
}
fn library(s: &State) -> El {
    let t = tok::theme(true);
    let mut cards = row().gap(16.);
    for (i, card) in s.cards.iter().enumerate() {
        let (preview, description) = match card.preview {
            Preview::Ready(id) => {
                let page = &s.docs[id].page;
                let (w, h) = page.size;
                let scale = (200. / w).min(260. / h);
                (el().size(w * scale, h * scale).pixels(&page.pixels), "Open")
            }
            Preview::Loading => (text("Loading…").color(t.text_secondary), "Loading"),
            Preview::Failed(_) => (
                text("Preview unavailable").color(t.text_secondary),
                "Show error",
            ),
        };
        cards = cards.child(
            col()
                .key(format!("doc-{i}"))
                .role("button")
                .label(format!("{description}: {}", name(&card.path)))
                .focusable(!matches!(card.preview, Preview::Loading))
                .padding(10.)
                .gap(8.)
                .fill(t.card)
                .child(col().size(200., 260.).center().child(preview))
                .child(text(name(&card.path)).color(t.text))
                .on_press(move |s: &mut State| s.choose(i)),
        );
    }
    col()
        .gap(14.)
        .child(
            text("Local documents")
                .font(tok::type_::TITLE)
                .color(t.text),
        )
        .child(cards)
}
fn paper_view(d: &Document) -> El {
    let (w, h) = d.page.size;
    let scale = (430. / w).min(480. / h);
    let mut paper = el()
        .key("page")
        .size(w * scale, h * scale)
        .pixels(&d.page.pixels);
    for field in &d.page.fields {
        let key = field.id.clone();
        paper = paper.child(
            el().key(format!("field-{key}"))
                .role("button")
                .label(key.clone())
                .focusable(true)
                .absolute(field.x as f32 * scale, field.y as f32 * scale)
                .size(
                    field.width.unwrap() as f32 * scale,
                    field.height.unwrap() as f32 * scale,
                )
                .border(1., tok::accent(0, true))
                .on_press(move |s: &mut State| s.select(key.clone())),
        );
    }
    paper
}
fn editor(s: &State, i: usize) -> El {
    let d = &s.docs[i];
    let t = tok::theme(true);
    let mut tools = col()
        .w(310.)
        .gap(10.)
        .child(text(name(&d.path)).font(tok::type_::TITLE).color(t.text));
    if let Some(key) = &s.slot {
        tools = tools
            .child(text(key.clone()).color(t.text_secondary))
            .child(
                text_input(&s.input, tok::type_::BODY)
                    .key("input")
                    .label("Field value")
                    .single_line()
                    .h(44.)
                    .fill(t.card)
                    .color(t.text)
                    .on_edit(|s: &mut State| &mut s.input),
            )
            .child(
                row()
                    .gap(6.)
                    .child(action("Apply", State::apply))
                    .child(action("Cancel field", State::clear_field)),
            );
    } else {
        tools = tools.child(text("Select an outlined field on the page.").color(t.text_secondary));
    }
    tools = tools
        .child(action("Save TOML copy", |s| s.output(false)))
        .child(action("Export PDF", |s| s.output(true)))
        .child(action("Documents", |s| {
            if s.pending() {
                s.status = "Apply or cancel the current field first.".into();
            } else {
                s.open = None;
                s.clear_field()
            }
        }));
    row().gap(20.).child(paper_view(d)).child(tools)
}
fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    col()
        .w_full()
        .h_full()
        .padding(20.)
        .gap(14.)
        .fill(t.bg)
        .child(text("tmpltr").color(t.text_secondary))
        .child(match s.open {
            Some(i) => editor(s, i),
            None => library(s),
        })
        .child(text(s.status.clone()).color(t.text))
}
// One worker bounds concurrent Typst processes. Publish each result as soon as it
// arrives, keeping the card order independent of the successful document list.
fn load_previews(
    paths: Vec<PathBuf>,
    compiler: &TypstCompiler,
    mut publish: impl FnMut(usize, Result<Document>),
) {
    for (index, path) in paths.into_iter().enumerate() {
        publish(index, Document::open(&path, compiler));
    }
}

fn start_worker(paths: Vec<PathBuf>, compiler: Arc<TypstCompiler>, handle: rune::AppHandle<State>) {
    std::thread::spawn(move || {
        load_previews(paths, &compiler, |i, result| {
            handle.update(move |s, _| s.finish_preview(i, result));
        });
    });
}

fn main() -> Result<()> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let paths = std::env::var_os("TMPLTR_PROBE_FILES")
        .map(|v| std::env::split_paths(&v).collect())
        .unwrap_or_else(|| vec![fixtures.join("survey.toml"), fixtures.join("workshop.toml")]);
    let mut state = State::open_library(paths.clone())?;
    let compiler = state.compiler.clone();
    let app = App::new(AppSpec::new(
        "tmpltr",
        (830., 610.),
        || unreachable!(),
        view,
    ));
    // Rune's offscreen tooling has no native first-frame callback.
    if rune::is_headless() {
        load_previews(paths, &compiler, |i, result| {
            state.finish_preview(i, result)
        });
        app.init(move || state).run();
    } else {
        let handle = app.handle();
        let mut jobs = Some((paths, compiler, handle));
        app.init(move || state)
            .on_ready(move |_| {
                if let Some((paths, compiler, handle)) = jobs.take() {
                    start_worker(paths, compiler, handle);
                }
            })
            .run();
    }
    Ok(())
}
