use std::collections::HashMap;
use crate::ProductId;

pub type AdjList = HashMap<ProductId, Vec<(ProductId, u32)>>;

pub fn add_edge(graph: &mut AdjList, a: ProductId, b: ProductId) {
    graph.entry(a).or_default().push((b, 1));
    graph.entry(b).or_default().push((a, 1));
}

pub fn recommend_from_item(graph: &AdjList, item: ProductId, top_k: usize) -> Vec<ProductId> {
    if let Some(neighbors) = graph.get(&item) {
        let mut v = neighbors.clone();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.into_iter().map(|(id, _)| id).take(top_k).collect()
    } else {
        vec![]
    }
}

pub fn build_sample_graph() -> AdjList {
    let mut graph = AdjList::new();
    add_edge(&mut graph, 1, 2);
    add_edge(&mut graph, 1, 3);
    add_edge(&mut graph, 2, 4);
    add_edge(&mut graph, 3, 5);
    graph
}
