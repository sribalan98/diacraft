use super::decode_png;
use std::borrow::Cow;
use std::io::{Read, Write};
use std::process::Stdio;
#[test]
fn unused_png_profile_does_not_expand_in_the_renderer() {
    let peak_kib = || -> u64 {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        status.lines().find_map(|line| line.strip_prefix("VmHWM:")).unwrap().split_whitespace().next().unwrap().parse().unwrap()
    };
    const INPUT: &str = "DIACRAFT_PNG_PROFILE_CHILD";
    if std::env::var_os(INPUT).is_some() {
        let mut bytes = Vec::new();
        std::io::stdin().take(4 << 20).read_to_end(&mut bytes).unwrap();
        let before = peak_kib();
        let raw = decode_png(&bytes, None).unwrap();
        assert_eq!(raw.rgba, [255, 0, 0, 255]);
        let growth = peak_kib().saturating_sub(before);
        assert!(growth < 16 * 1024, "unused metadata grew resident memory by {growth} KiB");
        return;
    }
    let mut bytes = Vec::new();
    {
        let mut info = png::Info::with_size(1, 1);
        info.color_type = png::ColorType::Rgba;
        info.bit_depth = png::BitDepth::Eight;
        info.icc_profile = Some(Cow::Owned(vec![0; 32 << 20]));
        let mut writer = png::Encoder::with_info(&mut bytes, info).unwrap().write_header().unwrap();
        writer.write_image_data(&[255, 0, 0, 255]).unwrap();
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "painting::picture::metadata_memory_tests::unused_png_profile_does_not_expand_in_the_renderer",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(INPUT, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&bytes).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(
        result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
