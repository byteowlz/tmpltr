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
    let state = State::open_library(vec![path.clone()])?;
    assert_eq!(state.docs[0].page.size, (350., 465.));
    let before = state.docs[0].page.fields.clone();
    let mut rt = Runtime::new(
        state,
        view,
        (830., 610.),
        Env {
            system_dark: true,
            scale: 2.,
        },
    );
    click(&mut rt, "doc-0");
    click(&mut rt, "field-note.station");
    assert_eq!(
        rt.state.input.text,
        "Eastern bank",
        "slot {:?}; status {}; rect {:?}",
        rt.state.slot,
        rt.state.status,
        rt.presented("field-note.station")
    );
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
