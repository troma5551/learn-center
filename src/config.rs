//! Runs learn-center.lua in a sandbox and turns it into JSON for the browser.
use mlua::{HookTriggers, Lua, LuaOptions, StdLib, Table, Value};
use std::{cell::RefCell, fs, path::Path, rc::Rc};

const SECTIONS: [&str; 5] = ["general", "colors", "fonts", "text", "ui"];

pub fn file(root: &Path) -> String {
    fs::read_to_string(root.join("learn-center.lua")).unwrap_or_default()
}

fn quote(s: &str) -> String {
    let body: String = s
        .chars()
        .map(|c| match c {
            '"' => "\\\"".into(),
            '\\' => "\\\\".into(),
            c if c.is_control() => format!("\\u{:04x}", c as u32),
            c => c.to_string(),
        })
        .collect();
    format!("\"{body}\"")
}

fn object(pairs: &[(String, String)]) -> String {
    let body: Vec<String> = pairs.iter().map(|(k, v)| format!("{}:{v}", quote(k))).collect();
    format!("{{{}}}", body.join(","))
}

pub fn evaluate(source: &str) -> mlua::Result<String> {
    let lua = Lua::new_with(StdLib::TABLE | StdLib::STRING | StdLib::MATH, LuaOptions::default())?;
    lua.set_memory_limit(16 * 1024 * 1024)?;
    // Stop endless loops.
    lua.set_hook(HookTriggers::new().every_nth_instruction(1_000_000), |_, _| {
        Err(mlua::Error::RuntimeError("the config runs too long".into()))
    });
    let globals = lua.globals();
    for name in ["dofile", "loadfile", "load", "require"] {
        globals.set(name, Value::Nil)?;
    }
    let settings = Rc::new(RefCell::new(Vec::new()));
    let binds = Rc::new(RefCell::new(Vec::new()));
    let css = Rc::new(RefCell::new(String::new()));
    for section in SECTIONS {
        let out = settings.clone();
        globals.set(section, lua.create_function(move |_, table: Table| {
            for pair in table.pairs::<String, Value>() {
                let (key, value) = pair?;
                let json = match value {
                    Value::Boolean(b) => b.to_string(),
                    Value::Integer(i) => i.to_string(),
                    Value::Number(n) if n.is_finite() => n.to_string(),
                    Value::String(s) => quote(s.to_str()?),
                    _ => return Err(mlua::Error::RuntimeError(format!("{section}.{key}: unsupported value"))),
                };
                out.borrow_mut().push((key, json));
            }
            Ok(())
        })?)?;
    }
    let out = binds.clone();
    globals.set("bind", lua.create_function(move |_, (key, action): (String, String)| {
        out.borrow_mut().push((key, quote(&action)));
        Ok(())
    })?)?;
    let out = css.clone();
    globals.set("css", lua.create_function(move |_, text: String| {
        out.borrow_mut().push_str(&text);
        Ok(())
    })?)?;
    lua.load(source).set_name("learn-center.lua").exec()?;
    let result = format!(
        "{{\"settings\":{},\"binds\":{},\"css\":{}}}",
        object(&settings.borrow()),
        object(&binds.borrow()),
        quote(&css.borrow())
    );
    Ok(result)
}

/// The script loaded by every page. A broken file leaves the defaults in place.
pub fn script(root: &Path) -> String {
    let json = evaluate(&file(root)).unwrap_or_else(|_| "{\"settings\":{},\"binds\":{},\"css\":\"\"}".into());
    format!("window.CONFIG={json};")
}
