//! Shaders are compiled at build time, so the engine never loads the HLSL compiler.

use std::{env, ffi::CString, fs, path::Path};

use windows::{
    Win32::Graphics::Direct3D::{Fxc::D3DCompile, ID3DBlob},
    core::PCSTR,
};

const SHADERS: &[(&str, &str, &str)] = &[
    ("play.hlsl", "vs_main", "vs_5_0"),
    ("play.hlsl", "ps_main", "ps_5_0"),
    ("record.hlsl", "ps_luma", "ps_5_0"),
    ("record.hlsl", "ps_chroma", "ps_5_0"),
];

fn main() {
    let output = env::var("OUT_DIR").unwrap();
    for (file, entry, target) in SHADERS {
        let path = Path::new("shaders").join(file);
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read(&path).unwrap();
        let (entry_c, target_c) = (CString::new(*entry).unwrap(), CString::new(*target).unwrap());
        let (mut code, mut errors): (Option<ID3DBlob>, Option<ID3DBlob>) = (None, None);
        let result = unsafe {
            D3DCompile(
                source.as_ptr().cast(),
                source.len(),
                PCSTR::null(),
                None,
                None,
                PCSTR(entry_c.as_ptr().cast()),
                PCSTR(target_c.as_ptr().cast()),
                1 << 15, // D3DCOMPILE_OPTIMIZATION_LEVEL3
                0,
                &mut code,
                Some(&mut errors),
            )
        };
        if let Err(error) = result {
            panic!("{file}:{entry}: {error}\n{}", errors.map(|e| String::from_utf8_lossy(bytes(&e)).into_owned()).unwrap_or_default());
        }
        fs::write(Path::new(&output).join(format!("{entry}.cso")), bytes(&code.unwrap())).unwrap();
    }
}

fn bytes(blob: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
}
