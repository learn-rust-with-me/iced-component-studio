use serde_json::Value;
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=design-tokens.json");
    let raw = fs::read_to_string("design-tokens.json").expect("read design tokens");
    let tokens: Value = serde_json::from_str(&raw).expect("valid design tokens JSON");
    assert_eq!(tokens["schema_version"].as_u64(), Some(1));
    let mut out = String::from("// Generated from design-tokens.json. Do not edit.\n");
    for (group, names) in [
        ("space", &["xs", "sm", "md", "lg", "xl"][..]),
        ("radius", &["sm", "md", "lg"][..]),
        ("font", &["sm", "md", "lg", "xl"][..]),
        (
            "control",
            &[
                "button_sm",
                "button_md",
                "button_lg",
                "checkbox",
                "slider",
                "progress",
            ][..],
        ),
        (
            "layout",
            &[
                "nav_width",
                "inspector_width",
                "wide_min",
                "window_width",
                "window_height",
                "min_width",
                "min_height",
            ][..],
        ),
    ] {
        for name in names {
            let value = tokens[group][*name].as_u64().expect("integer token");
            let max = if group == "layout" { 4096 } else { 128 };
            assert!((1..=max).contains(&value), "token outside supported range");
            out.push_str(&format!(
                "pub const {}_{}: f32 = {}.0;\n",
                group.to_uppercase(),
                name.to_uppercase(),
                value
            ));
        }
    }
    for group in ["light", "dark"] {
        for name in [
            "background",
            "text",
            "primary",
            "success",
            "danger",
            "warning",
        ] {
            let hex = tokens[group][name].as_str().expect("hex color token");
            let rgb = hex.strip_prefix('#').expect("#RRGGBB color");
            assert_eq!(rgb.len(), 6);
            let value = u32::from_str_radix(rgb, 16).expect("valid hex color");
            out.push_str(&format!(
                "pub const {}_{}: [u8; 3] = [{}, {}, {}];\n",
                group.to_uppercase(),
                name.to_uppercase(),
                (value >> 16) & 255,
                (value >> 8) & 255,
                value & 255
            ));
        }
    }
    let dest = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(dest.join("tokens.rs"), out).expect("write generated tokens");
}
