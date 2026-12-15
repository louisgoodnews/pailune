//! Fixture installer XML and the helpers that write a test mod.

use super::super::*;
use std::fs;

/// A typical installer: a required core, a texture choice (recommended
/// default), an optional patch that sets a flag, a step only shown when that
/// flag is set, and a conditional install.
pub const XML: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<config xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <moduleName>Better Things</moduleName>
  <requiredInstallFiles>
    <folder source="core" destination="bin64" />
  </requiredInstallFiles>
  <installSteps order="Explicit">
    <installStep name="Textures">
      <optionalFileGroups order="Explicit">
        <group name="Resolution" type="SelectExactlyOne">
          <plugins order="Explicit">
            <plugin name="2K">
              <description>Smaller</description>
              <files><folder source="tex\2k" destination="files\0012" /></files>
              <typeDescriptor><type name="Optional"/></typeDescriptor>
            </plugin>
            <plugin name="4K">
              <description>Sharper</description>
              <files><folder source="tex\4k" destination="files\0012" /></files>
              <typeDescriptor><type name="Recommended"/></typeDescriptor>
            </plugin>
          </plugins>
        </group>
        <group name="Extras" type="SelectAny">
          <plugins order="Explicit">
            <plugin name="Patch">
              <description>Adds a patch</description>
              <files><file source="extra\patch.asi" destination="bin64\patch.asi" priority="5" /></files>
              <conditionFlags><flag name="patched">On</flag></conditionFlags>
              <typeDescriptor><type name="Optional"/></typeDescriptor>
            </plugin>
          </plugins>
        </group>
      </optionalFileGroups>
    </installStep>
    <installStep name="Patch settings">
      <visible><flagDependency flag="patched" value="On" /></visible>
      <optionalFileGroups>
        <group name="Mode" type="SelectExactlyOne">
          <plugins>
            <plugin name="Strong"><description/><files><file source="extra\strong.ini" destination="bin64\patch.ini"/></files><typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
            <plugin name="Mild"><description/><files><file source="extra\mild.ini" destination="bin64\patch.ini"/></files><typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
          </plugins>
        </group>
      </optionalFileGroups>
    </installStep>
  </installSteps>
  <conditionalFileInstalls><patterns><pattern>
    <dependencies operator="And"><flagDependency flag="patched" value="On"/></dependencies>
    <files><file source="extra\readme_patch.txt" destination="docs\patch.txt"/></files>
  </pattern></patterns></conditionalFileInstalls>
</config>"#;

/// Writes the installer (as UTF-16 LE with BOM, like many real ones) and
/// its files into `root`.
pub fn write_mod(root: &std::path::Path) {
    let files = [
        "core/core.asi",
        "tex/2k/a.dds",
        "tex/4k/a.dds",
        "extra/patch.asi",
        "extra/strong.ini",
        "extra/mild.ini",
        "extra/readme_patch.txt",
    ];
    files.iter().for_each(|f| {
        let path = root.join(f);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, f).unwrap();
    });
    let utf16: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain(XML.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    fs::create_dir_all(root.join("FOMOD")).unwrap();
    fs::write(root.join("FOMOD/ModuleConfig.xml"), utf16).unwrap();
}

/// The destination paths of the planned files, in order.
pub(super) fn dests(list: &[(std::path::PathBuf, std::path::PathBuf)]) -> Vec<String> {
    list.iter()
        .map(|(src, dest)| format!("{} <- {}", dest.display(), fs::read_to_string(src).unwrap()))
        .collect()
}
