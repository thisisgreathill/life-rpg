//! Temporary, version-specific compatibility fix for upstream wgpu 0.19.4.
//! Chrome 133 removed maxInterStageShaderComponents from requiredLimits.
//! Do not request this obsolete limit; the browser supplies its own defaults.
use std::{env, fs, path::Path};

const OLD: &str =
    "        (maxInterStageShaderComponents, max_inter_stage_shader_components),\n";

fn patch(source: &str) -> Result<String, &'static str> {
    if source.matches(OLD).count() != 1
        || !source.contains("fn map_js_sys_limits(limits: &wgt::Limits)")
    {
        return Err("unexpected upstream wgpu 0.19.4 source; review compatibility patch");
    }
    Ok(source.replace(OLD, ""))
}

fn main() {
    let path = env::args().nth(1).expect("path to wgpu-0.19.4 webgpu.rs");
    let path = Path::new(&path);
    assert!(path.ends_with("wgpu-0.19.4/src/backend/webgpu.rs"));
    let source = fs::read_to_string(path).expect("read upstream source");
    let patched = patch(&source).expect("exact upstream match");
    fs::write(path, patched).expect("write compatibility fix");
    println!("wgpu 0.19.4: omitted removed WebGPU limit");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_removes_one_expected_mapping() {
        let source = format!("fn map_js_sys_limits(limits: &wgt::Limits)\n{OLD}keep\n");
        assert_eq!(
            patch(&source).unwrap(),
            "fn map_js_sys_limits(limits: &wgt::Limits)\nkeep\n"
        );
        assert!(patch("unexpected").is_err());
        assert!(patch(&format!("{source}{OLD}")).is_err());
    }
}
