use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::generation::embeddings::request::GenerateEmbeddingsRequest;
use ollama_rs::generation::options::GenerationOptions;
use ollama_rs::Ollama;

// pub async fn ask(questiom:String) -> Result<String, String> {
//     let ollama = Ollama::default(); // connects to localhost:11434
//     let generation_request=GenerationRequest::new("llama".to_string(),
//                            questiom.clone().into())
//         .system("you are a converting the given question into a sentence that whill be converted to embedding to find most relevant embedding")  // system prompt // conversation context
//         .options(GenerationOptions::default().temperature(0.7).top_p(0.9));
//     let response = ollama.generate(generation_request).await.map_err(|e| e.to_string())?;
//     let refined_question = response.response;
//
//     // now use the store to search
//     let embed_request = GenerateEmbeddingsRequest::new(
//         "nomic-embed-text".to_string(),
//         refined_question.into()
//     );
//     let embed_response = ollama.generate_embeddings(embed_request).await.map_err(|e| e.to_string())?;
//     // let vector: Vec<f32> = embed_response.embeddings;
//
//     let chunks = store.search(vector, 3).await?;
//     Ok(chunks.join("\n"))
// }