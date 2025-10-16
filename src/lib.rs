pub mod tokenizer;
pub mod index;
pub mod search;
pub mod graph;

use serde::{Deserialize, Serialize};
use std::fs;

pub type ProductId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: ProductId,
    pub name: String,
    pub brand: String,
    pub category: String,
}

pub fn load_products(path: &str) -> Result<Vec<Product>, Box<dyn std::error::Error>> {
    let data = fs::read_to_string(path)?;
    let products: Vec<Product> = serde_json::from_str(&data)?;
    Ok(products)
}

pub use index::build_inverted_index;
pub use search::search;
pub use graph::{build_sample_graph, recommend_from_item};
