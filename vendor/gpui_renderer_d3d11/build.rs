// Waypoint change: validate the embedded HLSL at build time. The system D3D compiler
// compiles the same entry points on Windows when the renderer first needs them.
fn main() {
    println!("cargo:rerun-if-changed=src/shaders.hlsl");
    let hlsl = include_str!("src/shaders.hlsl");
    for stem in [
        "quad",
        "opaque_quad",
        "shadow",
        "path_tile",
        "underline",
        "monochrome_sprite",
        "subpixel_sprite",
        "polychrome_sprite",
    ] {
        for stage in ["vertex", "fragment"] {
            assert!(
                hlsl.contains(&format!(" {stem}_{stage}(")),
                "Missing GPUI shader {stem}_{stage}"
            );
        }
    }
}
