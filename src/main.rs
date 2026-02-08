use std::{fs::File, io::Write};

use clap::{Arg, Command};
use reqwest;
use futures::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let matches = Command::new("rget")
        .version("0.1.0")
        .about("A Rust-based download utility")
        .arg(Arg::new("url")
            .help("The URL to download")
            .required(true)
            .index(1))
        .get_matches();

    if let Some(url) = matches.get_one::<String>("url") {
        println!("Downloading from: {}", url);
        match download(url).await {
            Ok(file_name) => {
                println!("Successfully downloaded to: {}", file_name);
                Ok(())
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                Err(e)
            }
        }
    } else {
        Ok(())
    }
}


async fn download(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let response: reqwest::Response = client.get(url).send().await?;

    if !response.status().is_success() {
        return Err(format!("HTTP error: {}", response.status()).into());
    }

    // Get file name
    let file_name = if let Some(content_disp) = response.headers().get("content-disposition") {
        content_disp
            .to_str()
            .ok()
            .and_then(|s| {
                s.split("filename=")
                    .nth(1)
                    .map(|f| f.trim_matches('"').split(';').next().unwrap_or("download").to_string())
            })
            .unwrap_or_else(|| extract_filename_from_url(url))
    } else {
        extract_filename_from_url(url)
    };

    // Get total file size from headers
    let total_size = response.content_length();

    // Create progress bar
    let pb = create_progress_bar(total_size);

    // Create/open file for writing
    let mut file = File::create(&file_name)?;
    // Get the stream to read the response (instead of reading the full body at once)
    let mut stream = response.bytes_stream();
    let mut downloaded = 0u64;

    // Read and write in chunks
    while let Some(item) = stream.next().await {
        let chunk = item?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;
        
        // Update progress bar
        if total_size.is_some() {
            pb.inc(chunk.len() as u64);
        } else {
            pb.set_message(format!("{} bytes", downloaded));
            pb.inc(1);
        }
    }

    // Write all data in buffer to disk
    file.flush()?;
    
    // Finish progress bar
    pb.finish_with_message(format!("Downloaded {} to {}", downloaded, file_name));

    
    Ok(file_name) 
}

fn extract_filename_from_url(url: &str) -> String {
    url.split('/')
        .last()
        .and_then(|s| {
            let name = s.split('?').next().unwrap_or(s);
            if name.is_empty() { None } else { Some(name.to_string()) }
        })
        .unwrap_or_else(|| "download".to_string())
}

fn create_progress_bar(total_size: Option<u64>) -> ProgressBar {
    match total_size {
        Some(size) => {
            let pb = ProgressBar::new(size);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("{msg}\n{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")
                    .unwrap()
                    .progress_chars("█▓░"),
            );
            pb
        }
        None => {
            let pb = ProgressBar::new_spinner();
            pb.set_style(
                ProgressStyle::default_spinner()
                    .template("{spinner:.green} [{elapsed_precise}] {bytes} downloaded")
                    .unwrap(),
            );
            pb
        }
    }
}