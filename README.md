# 🚀 MegaStore – Sistema de Recomendação com Estruturas de Dados em Rust

## 🎯 Objetivo
Criar um sistema de **busca e recomendação de produtos** usando **HashMaps e Grafos**, desenvolvido em **Rust**.

## 🏗️ Estrutura
O projeto está dividido em:
- `tokenizer.rs` → separa palavras;
- `index.rs` → cria índice invertido;
- `search.rs` → busca por palavras;
- `graph.rs` → recomenda produtos;
- `main.rs` → executa tudo junto.

## ⚙️ Executar
```bash
cargo build
cargo run -- --query "Samsung"
cargo run -- --recommend 1
cargo test
