use gridwell_ffi::*;
use std::ffi::CString;
use std::fs;
use std::path::PathBuf;
use std::ptr;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures")
}

fn load_fixture_json(path: &str) -> String {
    let full_path = fixtures_dir().join(path);
    fs::read_to_string(&full_path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {e}", full_path.display()))
}

// ─── Parse tests ───

#[test]
fn parse_valid_ir() {
    let json = load_fixture_json("minimal/minimal_1x1.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };

    assert!(!table.is_null(), "parse should succeed");
    assert!(err.is_null(), "no error expected");
    unsafe { gridwell_free_table(table) };
}

#[test]
fn parse_invalid_json() {
    let json = "{ not valid json }}}";
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };

    assert!(table.is_null(), "parse should fail");
    assert!(!err.is_null(), "error expected");

    let code = unsafe { gridwell_error_code(err) };
    assert_eq!(code, 1); // ERR_PARSE

    let msg = unsafe { gridwell_error_message(err) };
    assert!(!msg.is_null());

    unsafe { gridwell_free_error(err) };
}

#[test]
fn parse_null_pointer() {
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(ptr::null(), 0, &mut err) };

    assert!(table.is_null());
    assert!(!err.is_null());
    let code = unsafe { gridwell_error_code(err) };
    assert_eq!(code, 4);
    unsafe { gridwell_free_error(err) };
}

// ─── Validate tests ───

#[test]
fn validate_valid_table() {
    let json = load_fixture_json("minimal/minimal_1x1.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null());

    let validation_err = unsafe { gridwell_validate(table) };
    assert!(
        validation_err.is_null(),
        "valid table should pass validation"
    );

    unsafe { gridwell_free_table(table) };
}

#[test]
fn validate_invalid_table() {
    let json = load_fixture_json("invalid/col_count_mismatch.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null());

    let validation_err = unsafe { gridwell_validate(table) };
    assert!(
        !validation_err.is_null(),
        "invalid table should fail validation"
    );

    let code = unsafe { gridwell_error_code(validation_err) };
    assert_eq!(code, 2); // ERR_VALIDATE

    unsafe { gridwell_free_error(validation_err) };
    unsafe { gridwell_free_table(table) };
}

// ─── Text render tests ───

#[test]
fn render_html() {
    let json = load_fixture_json("minimal/minimal_1x1.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null());

    let format = CString::new("html").unwrap();
    let result = unsafe { gridwell_render_text(table, format.as_ptr(), &mut err) };

    assert!(!result.text.is_null(), "render should produce output");
    assert!(result.len > 0);
    assert!(err.is_null());

    // Check it contains HTML
    let output = unsafe {
        std::str::from_utf8(std::slice::from_raw_parts(
            result.text as *const u8,
            result.len,
        ))
        .unwrap()
    };
    assert!(output.contains("<table"), "output should be HTML");

    unsafe {
        gridwell_free_text_result(result);
        gridwell_free_table(table);
    };
}

#[test]
fn render_all_text_formats() {
    let json = load_fixture_json("minimal/minimal_1x1.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null());

    let formats = [
        "html", "latex", "typst", "rtf", "svg", "ansi", "pandoc", "quarto",
    ];

    for fmt in &formats {
        let format = CString::new(*fmt).unwrap();
        let result = unsafe { gridwell_render_text(table, format.as_ptr(), &mut err) };

        assert!(
            !result.text.is_null(),
            "render to {fmt} should produce output"
        );
        assert!(result.len > 0, "{fmt} output should be non-empty");
        assert!(err.is_null(), "{fmt} should not produce an error");

        unsafe { gridwell_free_text_result(result) };
    }

    unsafe { gridwell_free_table(table) };
}

#[test]
fn render_unknown_format() {
    let json = load_fixture_json("minimal/minimal_1x1.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null());

    let format = CString::new("nosuchformat").unwrap();
    let result = unsafe { gridwell_render_text(table, format.as_ptr(), &mut err) };

    assert!(result.text.is_null(), "unknown format should fail");
    assert!(!err.is_null());

    let code = unsafe { gridwell_error_code(err) };
    assert_eq!(code, 3); // ERR_RENDER

    unsafe {
        gridwell_free_error(err);
        gridwell_free_table(table);
    };
}

// ─── Binary render tests ───

#[test]
fn render_all_binary_formats() {
    let json = load_fixture_json("minimal/minimal_1x1.json");
    let mut err: *mut GridwellError = ptr::null_mut();

    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null());

    let formats = ["docx", "xlsx", "pptx"];

    for fmt in &formats {
        let format = CString::new(*fmt).unwrap();
        let result = unsafe { gridwell_render_binary(table, format.as_ptr(), &mut err) };

        assert!(
            !result.data.is_null(),
            "render to {fmt} should produce output"
        );
        assert!(result.len > 100, "{fmt} output should be substantial");
        assert!(err.is_null(), "{fmt} should not produce an error");

        // Verify ZIP magic bytes
        let bytes = unsafe { std::slice::from_raw_parts(result.data, result.len) };
        assert_eq!(&bytes[0..4], b"PK\x03\x04", "{fmt} should be a valid ZIP");

        unsafe { gridwell_free_binary_result(result) };
    }

    unsafe { gridwell_free_table(table) };
}

// ─── Free null pointers (should not crash) ───

#[test]
fn free_null_pointers_safe() {
    unsafe {
        gridwell_free_table(ptr::null_mut());
        gridwell_free_error(ptr::null_mut());
        gridwell_free_text_result(GridwellTextResult {
            text: ptr::null_mut(),
            len: 0,
        });
        gridwell_free_binary_result(GridwellBinaryResult {
            data: ptr::null_mut(),
            len: 0,
        });
    }
}

// ─── Render refuses invalid IR ───

fn parse(json: &str) -> *mut GridwellTable {
    let mut err: *mut GridwellError = ptr::null_mut();
    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const i8, json.len(), &mut err) };
    assert!(!table.is_null() && err.is_null(), "parse failed");
    table
}

fn error_message(err: *const GridwellError) -> String {
    unsafe { std::ffi::CStr::from_ptr(gridwell_error_message(err)) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn render_text_refuses_invalid_ir() {
    let table = parse(&load_fixture_json("invalid/span_overflow_right.json"));
    for fmt in [
        "html", "latex", "typst", "rtf", "svg", "ansi", "pandoc", "quarto",
    ] {
        let format = CString::new(fmt).unwrap();
        let mut err: *mut GridwellError = ptr::null_mut();
        let result = unsafe { gridwell_render_text(table, format.as_ptr(), &mut err) };
        assert!(
            result.text.is_null() && result.len == 0,
            "{fmt}: rendered invalid IR"
        );
        assert!(!err.is_null(), "{fmt}: no error");
        assert_eq!(
            unsafe { gridwell_error_code(err) },
            2,
            "{fmt}: expected ERR_VALIDATE"
        );
        let msg = error_message(err);
        assert!(msg.contains("[SPAN_OVERFLOW_RIGHT]"), "{fmt}: {msg}");
        unsafe { gridwell_free_error(err) };
    }
    unsafe { gridwell_free_table(table) };
}

#[test]
fn render_binary_refuses_invalid_ir() {
    let table = parse(&load_fixture_json("invalid/col_count_mismatch.json"));
    for fmt in ["docx", "xlsx", "pptx"] {
        let format = CString::new(fmt).unwrap();
        let mut err: *mut GridwellError = ptr::null_mut();
        let result = unsafe { gridwell_render_binary(table, format.as_ptr(), &mut err) };
        assert!(
            result.data.is_null() && result.len == 0,
            "{fmt}: rendered invalid IR"
        );
        assert_eq!(
            unsafe { gridwell_error_code(err) },
            2,
            "{fmt}: expected ERR_VALIDATE"
        );
        assert!(error_message(err).contains("[COL_COUNT]"), "{fmt}");
        unsafe { gridwell_free_error(err) };
    }
    unsafe { gridwell_free_table(table) };
}

#[test]
fn render_invalid_ir_with_null_err_pointer_does_not_crash() {
    let table = parse(&load_fixture_json("invalid/span_overlap.json"));
    let format = CString::new("html").unwrap();
    let result = unsafe { gridwell_render_text(table, format.as_ptr(), ptr::null_mut()) };
    assert!(result.text.is_null());
    unsafe { gridwell_free_table(table) };
}

// ─── Workbook render tests ───

use std::os::raw::c_char;

fn parse_fixture(path: &str) -> *mut GridwellTable {
    let json = load_fixture_json(path);
    let mut err: *mut GridwellError = ptr::null_mut();
    let table = unsafe { gridwell_parse_ir(json.as_ptr() as *const c_char, json.len(), &mut err) };
    assert!(!table.is_null() && err.is_null(), "{path} should parse");
    table
}

/// What `gridwell_render_workbook` returns: the bytes, or the error code and message.
fn workbook(
    tables: &[*const GridwellTable],
    names: Option<&[*const c_char]>,
    options: Option<&CString>,
) -> Result<Vec<u8>, (i32, String)> {
    let mut err: *mut GridwellError = ptr::null_mut();
    let result = unsafe {
        gridwell_render_workbook(
            if tables.is_empty() {
                ptr::null()
            } else {
                tables.as_ptr()
            },
            names.map_or(ptr::null(), <[_]>::as_ptr),
            tables.len(),
            options.map_or(ptr::null(), |o| o.as_ptr()),
            &mut err,
        )
    };
    if result.data.is_null() {
        assert_eq!(result.len, 0);
        assert!(!err.is_null(), "a failure sets the error");
        let code = unsafe { gridwell_error_code(err) };
        let msg = unsafe { std::ffi::CStr::from_ptr(gridwell_error_message(err)) }
            .to_str()
            .unwrap()
            .to_owned();
        unsafe { gridwell_free_error(err) };
        return Err((code, msg));
    }
    assert!(err.is_null());
    let bytes = unsafe { std::slice::from_raw_parts(result.data, result.len) }.to_vec();
    unsafe { gridwell_free_binary_result(result) };
    Ok(bytes)
}

/// The same workbook through the registry, for comparison.
fn expected_workbook(fixtures: &[&str], names: &[Option<&str>]) -> Vec<u8> {
    let tables: Vec<gridwell_ir::Table> = fixtures
        .iter()
        .map(|f| gridwell_ir::Table::from_json(&load_fixture_json(f)).unwrap())
        .collect();
    let sheets: Vec<_> = tables
        .iter()
        .zip(names)
        .map(|(table, &name)| gridwell_render::WorkbookSheet { table, name })
        .collect();
    gridwell_render::render_workbook(&sheets, None).unwrap()
}

const TWO: [&str; 2] = ["minimal/minimal_1x1.json", "minimal/colspan_basic.json"];

#[test]
fn workbook_with_names() {
    let tables = TWO.map(parse_fixture);
    let (a, b) = (
        CString::new("First").unwrap(),
        CString::new("Second").unwrap(),
    );
    let names = [a.as_ptr(), b.as_ptr()];
    let bytes = workbook(&[tables[0], tables[1]], Some(&names), None).unwrap();
    assert_eq!(&bytes[0..4], b"PK\x03\x04");
    assert_eq!(
        bytes,
        expected_workbook(&TWO, &[Some("First"), Some("Second")])
    );
    for t in tables {
        unsafe { gridwell_free_table(t) };
    }
}

#[test]
fn workbook_with_null_names_derives_them() {
    let tables = TWO.map(parse_fixture);
    let bytes = workbook(&[tables[0], tables[1]], None, None).unwrap();
    assert_eq!(bytes, expected_workbook(&TWO, &[None, None]));
    for t in tables {
        unsafe { gridwell_free_table(t) };
    }
}

#[test]
fn workbook_with_null_name_entries_derives_those() {
    let tables = TWO.map(parse_fixture);
    let name = CString::new("Mine").unwrap();
    let names = [ptr::null(), name.as_ptr()];
    let bytes = workbook(&[tables[0], tables[1]], Some(&names), None).unwrap();
    assert_eq!(bytes, expected_workbook(&TWO, &[None, Some("Mine")]));
    for t in tables {
        unsafe { gridwell_free_table(t) };
    }
}

#[test]
fn workbook_of_one_table_is_the_xlsx_render() {
    let table = parse_fixture(TWO[0]);
    let bytes = workbook(&[table], None, None).unwrap();
    let format = CString::new("xlsx").unwrap();
    let mut err: *mut GridwellError = ptr::null_mut();
    let single = unsafe { gridwell_render_binary(table, format.as_ptr(), &mut err) };
    assert!(err.is_null());
    assert_eq!(bytes, unsafe {
        std::slice::from_raw_parts(single.data, single.len)
    });
    unsafe {
        gridwell_free_binary_result(single);
        gridwell_free_table(table);
    }
}

#[test]
fn workbook_options_apply() {
    let table = parse_fixture(TWO[0]);
    let off = CString::new(r#"{"base_styles": false}"#).unwrap();
    let plain = workbook(&[table], None, Some(&off)).unwrap();
    assert_ne!(plain, workbook(&[table], None, None).unwrap());
    let bad = CString::new(r#"{"nope": 1}"#).unwrap();
    let (code, msg) = workbook(&[table], None, Some(&bad)).unwrap_err();
    assert_eq!(code, 6, "{msg}"); // ERR_OPTIONS
    unsafe { gridwell_free_table(table) };
}

#[test]
fn workbook_of_no_tables_is_an_options_error() {
    let (code, msg) = workbook(&[], None, None).unwrap_err();
    assert_eq!(code, 6, "{msg}"); // ERR_OPTIONS
}

#[test]
fn workbook_bad_name_is_an_options_error() {
    let table = parse_fixture(TWO[0]);
    for bad in ["a/b", "", "History", &"x".repeat(32)] {
        let name = CString::new(bad).unwrap();
        let (code, msg) = workbook(&[table], Some(&[name.as_ptr()]), None).unwrap_err();
        assert_eq!(code, 6, "{bad:?}: {msg}"); // ERR_OPTIONS
    }
    let (a, b) = (CString::new("Same").unwrap(), CString::new("SAME").unwrap());
    let (code, msg) = workbook(&[table, table], Some(&[a.as_ptr(), b.as_ptr()]), None).unwrap_err();
    assert_eq!(code, 6, "{msg}");
    let (code, msg) = workbook(&[table], Some(&[c"a/b".as_ptr()]), None).unwrap_err();
    assert!(msg.contains("a/b") && msg.contains('/'), "{msg}");
    assert_eq!(code, 6);
    unsafe { gridwell_free_table(table) };
}

#[test]
fn workbook_invalid_table_is_a_validate_error() {
    let good = parse_fixture(TWO[0]);
    let bad = parse_fixture("invalid/col_count_mismatch.json");
    let (code, msg) = workbook(&[good, bad], None, None).unwrap_err();
    assert_eq!(code, 2, "{msg}"); // ERR_VALIDATE
    unsafe {
        gridwell_free_table(good);
        gridwell_free_table(bad);
    }
}

#[test]
fn workbook_null_arguments_are_invalid_arg_errors() {
    let table = parse_fixture(TWO[0]);
    let (code, _) = workbook(&[table, ptr::null()], None, None).unwrap_err();
    assert_eq!(code, 4);
    // A null `tables` with a count above 0.
    let mut err: *mut GridwellError = ptr::null_mut();
    let result =
        unsafe { gridwell_render_workbook(ptr::null(), ptr::null(), 2, ptr::null(), &mut err) };
    assert!(result.data.is_null() && result.len == 0);
    assert_eq!(unsafe { gridwell_error_code(err) }, 4);
    unsafe { gridwell_free_error(err) };
    // A null `err` is allowed.
    let result = unsafe {
        gridwell_render_workbook(ptr::null(), ptr::null(), 0, ptr::null(), ptr::null_mut())
    };
    assert!(result.data.is_null());
    unsafe { gridwell_free_table(table) };
}
