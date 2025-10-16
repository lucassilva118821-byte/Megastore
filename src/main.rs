use clap::Parser;
use megastore::{build_inverted_index, load_products, search, recommend_from_item};

#[derive(Parser)]
#[command(name = "MegaStore")]
#[command(about = "Sistema de Busca e Recomendação com Rust", long_about = None)]
struct Args {
    #[arg(short, long)]
    query: Option<String>,

    #[arg(short, long)]
    recommend: Option<u64>,
}

fn main() {
    let args = Args::parse();
    let products = load_products("data/sample_products.json").expect("Erro ao carregar produtos");

    let index = build_inverted_index(&products);
    let graph = megastore::build_sample_graph();

    if let Some(query) = args.query {
        let result = search(&query, &index);
        println!("Resultados da busca: {:?}", result);
    }

    if let Some(id) = args.recommend {
        let recs = recommend_from_item(&graph, id, 3);
        println!("Recomendações para o produto {}: {:?}", id, recs);
    }
}
