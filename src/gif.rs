use std::process::{ChildStdout, Command, Stdio};

pub fn encode_gif(input: ChildStdout) -> Result<ChildStdout, String> {
    let mut child = Command::new("ffmpeg")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg("pipe:0")
        .arg("-vf")
        .arg("fps=10,scale=480:-1:flags=lanczos")
        .arg("-f")
        .arg("gif")
        .arg("pipe:1")
        .stdin(Stdio::from(input))
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn ffmpeg: {}", e))?;

    child.stdout.take().ok_or("Failed to get ffmpeg stdout".to_string())
}
