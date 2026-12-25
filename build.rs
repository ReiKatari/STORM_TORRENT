fn main() {
    println!("cargo:rerun-if-changed=assets/AppIcon.ico");
    println!("cargo:rerun-if-changed=assets/fonts");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=ui/fonts.css");

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let guide_path = std::path::Path::new(&manifest_dir).join("ui").join("guide.js");
    let embedded_guide_rs = std::path::Path::new(&out_dir).join("embedded_guide.rs");
    if guide_path.is_file() {
        println!("cargo:rerun-if-changed=ui/guide.js");
        let escaped = guide_path.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
        std::fs::write(
            &embedded_guide_rs,
            format!("pub const UI_GUIDE_JS: &str = include_str!(\"{escaped}\");\n"),
        )
        .expect("Failed to write embedded_guide.rs");
    } else {
        std::fs::write(
            &embedded_guide_rs,
            "pub const UI_GUIDE_JS: &str = \"// guide.js pending Track A\\n\";\n",
        )
        .expect("Failed to write embedded_guide.rs fallback");
    }

    #[cfg(target_os = "windows")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let pkg_ver = env!("CARGO_PKG_VERSION");
        let win_ver = format!("{pkg_ver}.0");
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/AppIcon.ico");
        res.set("ProductName", "STORM TORRENT");
        res.set("FileDescription", "STORM TORRENT");
        res.set("CompanyName", "STORM TEAM");
        res.set("ProductVersion", pkg_ver);
        res.set("FileVersion", &win_ver);
        let manifest = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{win_ver}" processorArchitecture="*" name="STORM.TORRENT.App" type="win32"/>
  <description>STORM TORRENT</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <ws2:longPathAware xmlns:ws2="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</ws2:longPathAware>
    </windowsSettings>
  </application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#
        );
        res.set_manifest(&manifest);
        res.compile().expect("Failed to compile Windows resources");
    }
}
