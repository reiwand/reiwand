use crate::effects::{Descriptor, PRELUDE};
use crate::{CONTRACT, effect_source};
use naga::Module;
use naga::valid::{Capabilities, ValidationFlags, Validator};

mod cell;

pub fn guarded(d: &Descriptor) -> Result<Module, String> {
    if !crate::verdicts::passed(d.key) {
        return Err("its shader was not checked".into());
    }
    let source = straightened(source(d));
    crate::shader::roomy(|| armed(crate::shader::compile(&source)?.0, &source))
}

pub fn straightened(source: String) -> String {
    let plain = "fn tap(uv: vec2<f32>) -> vec4<f32> {\n    return sample(input_tex, uv);\n}\n";
    let read = "fn sample(t: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {\n    let half = 0.5 / vec2<f32>(textureDimensions(t));\n    let lo = fx.clip.xy + half;\n    return textureSampleLevel(t, samp, clamp(uv, lo, max(fx.clip.zw - half, lo)), 0.0);\n}\n";
    source.replacen(read, include_str!("own.wgsl"), 1).replacen(plain, include_str!("straight.wgsl"), 1)
}

pub(crate) fn source(d: &Descriptor) -> String {
    let pictured = match d.stage {
        crate::Stage::Material => include_str!("pictured.wgsl"),
        crate::Stage::Transition => include_str!("crossing.wgsl"),
        _ => "",
    };
    format!("{CONTRACT}{}{pictured}", &effect_source(&[d])[PRELUDE.len()..])
}

pub(crate) fn armed(mut module: Module, source: &str) -> Result<Module, String> {
    crate::fence::guard(&mut module);
    crate::guard::cell::cell(&mut module)?;
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::default());
    validator.validate(&module).map_err(|e| format!("its guarded shader: {}", e.emit_to_string(source)))?;
    Ok(module)
}
