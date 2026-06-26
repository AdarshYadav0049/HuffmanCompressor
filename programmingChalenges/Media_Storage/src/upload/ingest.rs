use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use crate::{embedding, metadata};
use crate::models::media::Media;
use crate::models::media::MediaType;
pub async fn ingest(path: PathBuf) -> anyhow::Result<()> {
    let media_type = detect_type(&path)?;
    println!("ingest type: {:?}", media_type);
    let mut media = Media::new(path, media_type);

    metadata::extract(&mut media).await?;

    // embedding::generate(&mut media).await?;

    // db::save(&media).await?;

    Ok(())
}

pub fn detect_type(path: &Path) -> anyhow::Result<MediaType> {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "mp4" | "mkv" => Ok(MediaType::Video),
        "jpg" | "jpeg" | "png" => Ok(MediaType::Image),
        "pdf" => Ok(MediaType::Pdf),
        _ => anyhow::bail!("unsupported type: {}", ext),
    }
}