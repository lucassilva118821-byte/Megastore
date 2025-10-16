use std::collections::HashMap;
use crate::{Product, ProductId};
use crate::tokenizer::tokenize;

pub fn build_inverted_index(products: &[Product]) -> HashMap<String, Vec<ProductId>> {
    let mut index: HashMap<String, Vec<ProductId>> = HashMap::new();

    for p in products {
        let tokens = tokenize(&p.name);
        for t in tokens {
            index.entry(t).or_default().push(p.id);
        }
    }
    index
}
