use super::*;

#[test]
fn reads_reg_output_and_forwards_to_vortex() {
    let output = "\r\nHKEY_CURRENT_USER\\Software\\Classes\\nxm\\shell\\open\\command\r\n    (Standard)    REG_SZ    \"C:\\Program Files\\Black Tree Gaming Ltd\\Vortex\\Vortex.exe\" -d \"%1\"\r\n\r\n";
    let command = parse_default(output).unwrap();
    assert_eq!(
        expand(&command, "nxm://skyrim/mods/1/files/2"),
        [
            r"C:\Program Files\Black Tree Gaming Ltd\Vortex\Vortex.exe",
            "-d",
            "nxm://skyrim/mods/1/files/2"
        ]
    );
    assert_eq!(parse_default("ERROR: nothing"), None);
    let ours = command_line(Path::new(r"C:\Games\Pailune\pailune.exe"));
    assert_eq!(ours, r#""C:\Games\Pailune\pailune.exe" "%1""#);
    assert_eq!(
        expand(&ours, "nxm://x"),
        [r"C:\Games\Pailune\pailune.exe", "nxm://x"]
    );
}
