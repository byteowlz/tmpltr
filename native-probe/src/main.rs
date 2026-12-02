mod document;
#[cfg(test)]
mod tests;
use anyhow::{Context, Result};
use document::{compiler, Document};
use rune::{col, el, row, text, text_input, tok, App, AppSpec, Cx, El, TextEdit};
use std::path::{Path, PathBuf};
use tmpltr::typst::TypstCompiler;

struct State {
    compiler: TypstCompiler,
    docs: Vec<Document>,
    open: Option<usize>,
    slot: Option<String>,
    input: TextEdit,
    status: String,
}
impl State {
    fn open_library(paths: Vec<PathBuf>) -> Result<Self> {
        let compiler = compiler()?;
        let docs = paths
            .iter()
            .map(|p| {
                Document::open(p, &compiler).with_context(|| format!("opening {}", p.display()))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            compiler,
            docs,
            open: None,
            slot: None,
            input: TextEdit::new(""),
            status: String::new(),
        })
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
    for (i, d) in s.docs.iter().enumerate() {
        let (w, h) = d.page.size;
        let scale = (200. / w).min(260. / h);
        cards = cards.child(
            col()
                .key(format!("doc-{i}"))
                .role("button")
                .label(name(&d.path))
                .focusable(true)
                .padding(10.)
                .gap(8.)
                .fill(t.card)
                .child(el().size(w * scale, h * scale).pixels(&d.page.pixels))
                .child(text(name(&d.path)).color(t.text))
                .on_press(move |s: &mut State| {
                    s.open = Some(i);
                    s.clear_field()
                }),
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
fn main() -> Result<()> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let paths = std::env::var_os("TMPLTR_PROBE_FILES")
        .map(|v| std::env::split_paths(&v).collect())
        .unwrap_or_else(|| vec![fixtures.join("survey.toml"), fixtures.join("workshop.toml")]);
    let state = State::open_library(paths)?;
    App::new(AppSpec::new(
        "tmpltr",
        (830., 610.),
        || unreachable!(),
        view,
    ))
    .init(move || state)
    .run();
    Ok(())
}
