use megastore::{build_inverted_index, search, tokenizer::tokenize, build_sample_graph, recommend_from_item};
use megastore::Product;

#[test]
fn test_tokenizer() {
    let tokens = tokenize("Notebook Dell Inspiron");
    assert_eq!(tokens, vec!["notebook", "dell", "inspiron"]);
}

#[test]
fn test_index_and_search() {
    let products = vec![
        Product { id: 1, name: "Notebook Dell".into(), brand: "Dell".into(), category: "Computadores".into() },
        Product { id: 2, name: "Smartphone Samsung".into(), brand: "Samsung".into(), category: "Celulares".into() },
    ];

    let index = build_inverted_index(&products);
    let result = search("Dell", &index);
    assert_eq!(result, vec![1]);
}

#[test]
fn test_graph_recommendation() {
    let graph = build_sample_graph();
    let recs = recommend_from_item(&graph, 1, 2);
    assert_eq!(recs, vec![2, 3]);
}
