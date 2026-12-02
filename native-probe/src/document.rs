use anyhow::{anyhow, ensure, Context, Result};
use resvg::{tiny_skia, usvg};
use rune::Pixels;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::{tempdir, NamedTempFile};
use tmpltr::{
    config::{load_or_create_config, ResolvedPaths},
    content::ContentFile,
    typst::{CompileOptions, ElementPosition, OutputFormat, TypstCompiler},
};
use toml_edit::{DocumentMut, Item};

pub struct Page {
    pub pixels: Pixels,
    pub size: (f32, f32),
    pub fields: Vec<ElementPosition>,
}

pub struct Document {
    pub path: PathBuf,
    pub source: String,
    pub page: Page,
}

pub fn compiler() -> Result<TypstCompiler> {
    let mut paths = ResolvedPaths::discover(None)?;
    let config = load_or_create_config(&paths)?;
    paths.apply_config(&config)?;
    Ok(TypstCompiler::from_config(&config, &paths)?)
}

fn options(output: &Path, format: OutputFormat, with_positions: bool) -> CompileOptions {
    CompileOptions {
        output: output.into(),
        format: Some(format),
        with_positions,
        brand_data: None,
        brand_font_paths: vec![],
        experimental_html: false,
        check_only: false,
    }
}

fn render(compiler: &TypstCompiler, path: &Path, source: &str) -> Result<Page> {
    let content = ContentFile::parse(path.into(), source)?;
    let temp = tempdir()?;
    let svg = temp.path().join("page.svg");
    let result = compiler.compile(&content, &options(&svg, OutputFormat::Svg, true))?;
    let fields = result
        .positions
        .context("missing slot positions")?
        .into_iter()
        .filter(|f| {
            f.page == 1
                && f.width.is_some()
                && f.height.is_some()
                && content.get(&f.id).is_some_and(|v| v.is_str())
        })
        .collect();
    // Typst emits pt dimensions. At 72 dpi one SVG unit is one layout point.
    let tree = usvg::Tree::from_data(
        &fs::read(svg)?,
        &usvg::Options {
            dpi: 72.,
            ..usvg::Options::default()
        },
    )?;
    let size = (tree.size().width(), tree.size().height());
    ensure!(
        size.0 <= 1800. && size.1 <= 1800.,
        "page too large for this probe"
    );
    let mut pix = tiny_skia::Pixmap::new((2. * size.0).ceil() as u32, (2. * size.1).ceil() as u32)
        .context("invalid page")?;
    pix.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(2., 2.),
        &mut pix.as_mut(),
    );
    let pixels = Pixels::new();
    pixels.set(pix.width(), pix.height(), pix.take());
    Ok(Page {
        pixels,
        size,
        fields,
    })
}

impl Document {
    pub fn open(path: &Path, compiler: &TypstCompiler) -> Result<Self> {
        let path = path.canonicalize()?;
        let source = fs::read_to_string(&path)?;
        let page = render(compiler, &path, &source)?;
        Ok(Self { path, source, page })
    }
    pub fn value(&self, key: &str) -> Result<String> {
        let content = ContentFile::parse(self.path.clone(), &self.source)?;
        Ok(content
            .get(key)
            .and_then(|v| v.as_str())
            .context("not a text slot")?
            .into())
    }
    pub fn apply(&mut self, compiler: &TypstCompiler, key: &str, value: &str) -> Result<()> {
        ensure!(
            self.page.fields.iter().any(|f| f.id == key),
            "not an editable slot"
        );
        let mut doc = self.source.parse::<DocumentMut>()?;
        let item = key
            .split('.')
            .try_fold(doc.as_item_mut(), |i, k| i.get_mut(k))
            .context("missing slot")?;
        ensure!(item.as_str().is_some(), "not a string");
        let decor = item.as_value().unwrap().decor().clone();
        *item = Item::Value(value.into());
        *item.as_value_mut().unwrap().decor_mut() = decor;
        let source = doc.to_string();
        let page = render(compiler, &self.path, &source)?;
        self.source = source;
        self.page = page;
        Ok(())
    }
    // A copy in the same directory preserves relative template links and never replaces an existing file.
    pub fn save_copy(&self) -> Result<PathBuf> {
        let stem = self
            .path
            .file_stem()
            .context("missing filename")?
            .to_string_lossy();
        let dest = self.path.with_file_name(format!("{stem}.edited.toml"));
        let mut tmp = NamedTempFile::new_in(dest.parent().unwrap())?;
        tmp.write_all(self.source.as_bytes())?;
        tmp.persist_noclobber(&dest)?;
        Ok(dest)
    }
    pub fn export(&self, compiler: &TypstCompiler) -> Result<PathBuf> {
        let dest = self.path.with_extension("pdf");
        let temp =
            NamedTempFile::new_in(dest.parent().ok_or_else(|| anyhow!("missing directory"))?)?;
        let content = ContentFile::parse(self.path.clone(), &self.source)?;
        compiler.compile(&content, &options(temp.path(), OutputFormat::Pdf, false))?;
        temp.persist_noclobber(&dest)?;
        Ok(dest)
    }
}
