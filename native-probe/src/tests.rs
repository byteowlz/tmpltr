use super::*;
use rune::{Env, Ime, Runtime};
use std::fs;

fn click(rt: &mut Runtime<State>, key: &str) {
    for _ in 0..30 {
        rt.frame(1. / 60.);
    }
    let (x, y) = rt.find(key).expect(key);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.);
}

fn open_station_amid_failures(paths: Vec<PathBuf>) -> Result<Runtime<State>> {
    let state = State::open_library(paths.clone())?;
    let compiler = state.compiler.clone();
    let mut rt = Runtime::new(
        state,
        view,
        (830., 610.),
        Env {
            system_dark: true,
            scale: 2.,
        },
    );
    // The first frame has all the cards before the worker even starts.
    rt.frame(0.);
    let locations = |rt: &Runtime<State>| ["doc-0", "doc-1", "doc-2"].map(|k| rt.find(k).unwrap());
    let initial = locations(&rt);
    assert!(rt.state.docs.is_empty());
    click(&mut rt, "doc-1");
    assert_eq!(rt.state.open, None);
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        load_previews(paths, &compiler, |i, result| tx.send((i, result)).unwrap());
    });
    let next = |rt: &mut Runtime<State>| -> Result<()> {
        let (i, result) = rx.recv_timeout(std::time::Duration::from_secs(30))?;
        rt.state.finish_preview(i, result);
        rt.frame(0.);
        Ok(())
    };
    next(&mut rt)?;
    click(&mut rt, "doc-0");
    assert!(rt.state.status.starts_with("broken.toml:"));
    assert_eq!(rt.state.open, None);
    next(&mut rt)?;
    assert_eq!(rt.state.docs[0].page.size, (350., 465.));
    assert_eq!(locations(&rt), initial);
    click(&mut rt, "doc-1");
    click(&mut rt, "field-note.station");
    // Delivery of a late failure cannot clear the active editor.
    next(&mut rt)?;
    worker.join().unwrap();
    assert!(matches!(rt.state.cards[2].preview, Preview::Failed(_)));
    assert_eq!(rt.state.open, Some(0));
    assert_eq!(
        rt.state.input.text,
        "Eastern bank",
        "slot {:?}; status {}; rect {:?}",
        rt.state.slot,
        rt.state.status,
        rt.presented("field-note.station")
    );
    Ok(rt)
}

#[test]
fn gallery_to_edited_file_and_pdf() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("survey.toml");
    let original = include_str!("../fixtures/survey.toml")
        .replace("Eastern bank\"", "Eastern bank\" # keep comment");
    fs::write(&path, &original)?;
    fs::write(
        dir.path().join("field-note.typ"),
        include_str!("../fixtures/field-note.typ"),
    )?;
    let bad = dir.path().join("broken.toml");
    fs::write(&bad, "[invalid")?;
    let paths = vec![bad, path.clone(), dir.path().join("missing.toml")];
    let mut rt = open_station_amid_failures(paths)?;
    let before = rt.state.docs[0].page.fields.clone();
    click(&mut rt, "input");
    rt.ime(Ime::Commit("Tide".into()));
    rt.frame(0.);
    assert!(rt.state.input.text.contains("Tide"));
    click(&mut rt, "Save TOML copy");
    assert!(!dir.path().join("survey.edited.toml").exists());
    click(&mut rt, "Apply");
    assert_ne!(before, rt.state.docs[0].page.fields);
    click(&mut rt, "Save TOML copy");
    click(&mut rt, "Export PDF");
    let copy = dir.path().join("survey.edited.toml");
    let reopened = Document::open(&copy, &rt.state.compiler)?;
    assert_eq!(reopened.page.fields, rt.state.docs[0].page.fields);
    assert_eq!(reopened.value("note.station")?, rt.state.input.text);
    assert!(reopened.source.contains("# keep comment"));
    assert_eq!(fs::read_to_string(path)?, original);
    let pdf = dir.path().join("survey.pdf");
    assert!(fs::read(&pdf)?.starts_with(b"%PDF-"));
    // Compare the independent PDF extraction to Typst preview page dimensions and field content.
    let extracted = std::process::Command::new("pdftotext")
        .arg("-bbox")
        .arg(&pdf)
        .arg("-")
        .output()?;
    assert!(extracted.status.success());
    let xml = String::from_utf8(extracted.stdout)?;
    assert!(xml.contains(r#"width="350.000000" height="465.000000""#));
    assert!(xml.contains("Tide"));
    fs::write(&copy, "reserved")?;
    fs::write(&pdf, "existing pdf")?;
    assert!(rt.state.docs[0].save_copy().is_err());
    assert!(rt.state.docs[0].export(&rt.state.compiler).is_err());
    assert_eq!(fs::read_to_string(copy)?, "reserved");
    assert_eq!(fs::read_to_string(pdf)?, "existing pdf");
    Ok(())
}
