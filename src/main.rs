mod downloader;
mod gif;

use clap::Parser;
use std::io;
use url::Url;

#[derive(Parser)]
#[command(name = "yt-gif", about = "Generate a GIF from a YouTube video")]
struct Args {
    /// YouTube video URL (the `t` query param will be used as start time)
    url: String,

    /// Start time in seconds (overrides the `t` query param from the URL)
    #[arg(long)]
    start: Option<u32>,

    /// Duration of the GIF in seconds
    duration: u32,
}

fn main() {
    let args = Args::parse();

    let parsed_url = Url::parse(&args.url).expect("Invalid URL");

    let start = args.start.or_else(|| {
        parsed_url
            .query_pairs()
            .find(|(key, _)| key == "t")
            .and_then(|(_, value)| value.parse::<u32>().ok())
    }).expect("No start time provided: pass --start or include `t` query param in the URL");

    let video_stream = match downloader::download_segment(&args.url, start, args.duration) {
        Ok(stream) => stream,
        Err(e) => {
            eprintln!("Error downloading segment: {}", e);
            return;
        }
    };

    let mut gif_stream = match gif::encode_gif(video_stream) {
        Ok(stream) => stream,
        Err(e) => {
            eprintln!("Error encoding GIF: {}", e);
            return;
        }
    };

    if let Err(e) = io::copy(&mut gif_stream, &mut io::stdout()) {
        eprintln!("Error writing GIF to stdout: {}", e);
    }
}
