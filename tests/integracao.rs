use megastore::grafo::Grafo;
use megastore::produto::{Catalogo, Produto};

#[test]
fn integra_catalogo_e_grafo() {
    let mut catalogo = Catalogo::novo();

    let produto = Produto {
        id: "P001".to_string(),
        nome: "Notebook".to_string(),
        categoria: "Informatica".to_string(),
        preco: 3500.0,
    };

    assert!(catalogo.cadastrar(produto));
    assert!(catalogo.buscar("P001").is_some());

    let mut grafo = Grafo::novo();
    grafo.adicionar_aresta("C001", "P001");

    let vizinhos = grafo.obter_vizinhos("C001").unwrap();

    assert!(vizinhos.contains(&"P001".to_string()));
}

#[test]
fn recomendacao_usa_relacionamentos_de_outros_clientes() {
    let mut grafo = Grafo::novo();

    grafo.adicionar_aresta("C001", "P001");
    grafo.adicionar_aresta("C001", "P002");
    grafo.adicionar_aresta("C002", "P002");
    grafo.adicionar_aresta("C002", "P003");

    let recomendacoes = grafo.recomendar_produtos("C001");

    assert_eq!(recomendacoes[0].0, "P003");
}
