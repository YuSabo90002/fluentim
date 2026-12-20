//! Windows: the version resource (VERSIONINFO) of the DLL and of
//! fluentim-setup.exe, compiled with llvm-rc (`FLUENTIM_RC`, else `llvm-rc`
//! on PATH, without the C preprocessor: the script has no includes) and handed
//! to the linker. With `FLUENTIM_ICON` (the path of fluentim.ico, which
//! nix/icon-windows.nix makes from the logo), both also carry it as their
//! first icon resource: the input processor profile's icon is the DLL's icon 0.
//! Nothing on other targets.

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=FLUENTIM_RC");
    println!("cargo:rerun-if-env-changed=FLUENTIM_ICON");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let rc = std::env::var("FLUENTIM_RC").unwrap_or_else(|_| "llvm-rc".into());
    // The icon first: Windows takes a module's icon 0 from its first icon group.
    let icon = match std::env::var("FLUENTIM_ICON") {
        Ok(path) => {
            println!("cargo:rerun-if-changed={path}");
            format!("1 ICON \"{}\"\n", path.replace('\\', "/"))
        }
        Err(_) => String::new(),
    };
    // (file type: 1 an application, 2 a DLL), the file name, the description.
    for (kind, ty, file, description) in [
        ("cdylib", 2, format!("fluentim-tsf-{version}.dll"), "fluentim Japanese input (text service)"),
        ("bins", 1, "fluentim-setup.exe".to_string(), "fluentim setup"),
    ] {
        let script = Path::new(&out).join(format!("version-{kind}.rc"));
        let res = Path::new(&out).join(format!("version-{kind}.res"));
        std::fs::write(&script, icon.clone() + &resource(&version, ty, &file, description)).expect("write the resource script");
        let status = Command::new(&rc)
            .args(["/nologo", "/no-preprocess", "/c", "65001", "/fo"])
            .arg(&res)
            .arg(&script)
            .status()
            .unwrap_or_else(|e| panic!("{rc}: {e} (set FLUENTIM_RC to llvm-rc)"));
        assert!(status.success(), "{rc} failed on {}", script.display());
        println!("cargo:rustc-link-arg-{kind}={}", res.display());
    }
}

fn resource(version: &str, ty: u32, file: &str, description: &str) -> String {
    let mut parts: Vec<u32> = version.split(['.', '-']).filter_map(|p| p.parse().ok()).collect();
    parts.resize(4, 0);
    let commas = parts.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    format!(
        r#"1 VERSIONINFO
FILEVERSION {commas}
PRODUCTVERSION {commas}
FILEFLAGSMASK 0x3F
FILEFLAGS 0x0
FILEOS 0x40004
FILETYPE {ty}
FILESUBTYPE 0x0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "fluentim\0"
      VALUE "FileDescription", "{description}\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "InternalName", "{file}\0"
      VALUE "LegalCopyright", "MIT License\0"
      VALUE "OriginalFilename", "{file}\0"
      VALUE "ProductName", "fluentim\0"
      VALUE "ProductVersion", "{version}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    )
}
