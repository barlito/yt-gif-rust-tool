use std::process::{ChildStdout, Command, Stdio};

pub fn download_segment(url: &str, start: u32, duration: u32) -> Result<ChildStdout, String> {
    let section = format!("*{}-{}", start, start + duration);

    let mut child = Command::new("yt-dlp")
        .arg("--download-sections")
        .arg(&section)
        .arg("--force-keyframes-at-cuts")
        .arg("-f")
        .arg("bestvideo[height<=720][vcodec^=avc1]")
        .arg("--quiet")
        .arg("-o")
        .arg("-")
        .arg(url)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn yt-dlp: {}", e))?;

    child.stdout.take().ok_or("Failed to get yt-dlp stdout".to_string())
}
