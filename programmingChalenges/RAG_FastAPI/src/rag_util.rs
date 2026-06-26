use ollama_rs::generation::embeddings::request::GenerateEmbeddingsRequest;
use ollama_rs::Ollama;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, VectorParamsBuilder, Distance,
    UpsertPointsBuilder, PointStruct, SearchPointsBuilder,
};
use crate::vector_store::VectorStore;

// #[tokio::main]
pub async fn rag(data: String)  -> Result<(), String>{
    let chunks = chunking(data,4)?;
    let ollama = Ollama::default(); // connects to localhost:11434

    for (i, chunk) in chunks.iter().enumerate() {
        println!("{:?}", chunk);
        let request = GenerateEmbeddingsRequest::new(
            "nomic-embed-text".to_string(),
            chunk.clone().into()
        );
        let response = ollama.generate_embeddings(request).await
            .map_err(|e| e.to_string())?;
        println!("{:?}", response.embeddings);
        // let vector: Vec<f32> = response.embeddings.iter().map(|&x| x as f32).collect();
        store.save(&response.embeddings, chunk);
        // store.save(i as u64, vector, chunk).await?;
    }

    Ok(())
}


pub fn chunking(data: String,chuckSize:usize)  -> Result<Vec<String>, String>{
    let mut sentences:Vec<String> = data.split(".")
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut chunks: Vec<String> = Vec::new();
    chunks.push(" ".to_string());
    let mut curresntChunkSize = 0;
    for i in 0..sentences.len(){
        chunks.last_mut().unwrap().push('.');
        chunks.last_mut().unwrap().push_str(&sentences[i]);
        curresntChunkSize += 1;
        if curresntChunkSize==chuckSize+1 {
            chunks.last_mut().unwrap().push_str(&format!("[line {}]", i));
            chunks.push(sentences[i].clone());
            curresntChunkSize=0;
        }
    }
    Ok(chunks)
}