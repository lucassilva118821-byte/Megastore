use std::collections::HashMap;
use crate::ProductId;
use crate::tokenizer::tokenize;

pub fn search(query: &str, index: &HashMap<String, Vec<ProductId>>) -> Vec<ProductId> {
    let tokens = tokenize(query);
    if tokens.is_empty() {
        return vec![];
    }

    let mut lists: Vec<&Vec<ProductId>> = tokens.iter()
        .filter_map(|t| index.get(t))
        .collect();
    if lists.is_empty() {
        return vec![];
    }

    lists.sort_by_key(|v| v.len());
    let mut result = lists[0].clone();
    for l in &lists[1..] {
        result = result.into_iter().filter(|id| l.contains(id)).collect();
    }
    result
}
