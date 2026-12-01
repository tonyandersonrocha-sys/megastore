use megastore::grafo::Grafo;
use megastore::produto::{Catalogo, Produto};
use std::time::Instant;

fn main() {
    println!("=== ConectaStore ===");
    println!("Sistema de Recomendacao de Produtos baseado em Grafos");

    // Cadastro do catalogo
    let mut catalogo = Catalogo::novo();

    let produtos = vec![
        Produto {
            id: "P001".to_string(),
            nome: "Notebook".to_string(),
            categoria: "Informatica".to_string(),
            preco: 3500.00,
        },
        Produto {
            id: "P002".to_string(),
            nome: "Mouse".to_string(),
            categoria: "Acessorios".to_string(),
            preco: 120.00,
        },
        Produto {
            id: "P003".to_string(),
            nome: "Teclado".to_string(),
            categoria: "Acessorios".to_string(),
            preco: 180.00,
        },
        Produto {
            id: "P004".to_string(),
            nome: "Monitor".to_string(),
            categoria: "Informatica".to_string(),
            preco: 950.00,
        },
    ];

    for produto in produtos {
        catalogo.cadastrar(produto);
    }

    println!("\n--- CATALOGO ---");
    println!("Produtos cadastrados: {}", catalogo.quantidade());

    if let Some(produto) = catalogo.buscar("P001") {
        println!(
            "Consulta: {} | {} | {} | R$ {:.2}",
            produto.id, produto.nome, produto.categoria, produto.preco
        );
    }

    // Criacao do grafo de compras
    let mut grafo = Grafo::novo();

    grafo.adicionar_aresta("C001", "P001");
    grafo.adicionar_aresta("C001", "P002");

    grafo.adicionar_aresta("C002", "P002");
    grafo.adicionar_aresta("C002", "P003");

    grafo.adicionar_aresta("C003", "P001");
    grafo.adicionar_aresta("C003", "P003");
    grafo.adicionar_aresta("C003", "P004");

    println!("\n--- GRAFO DE RELACIONAMENTOS ---");
    println!("Conexoes diretas de C001:");

    if let Some(vizinhos) = grafo.obter_vizinhos("C001") {
        for vizinho in vizinhos {
            println!("- {}", vizinho);
        }
    }

    // Busca em largura
    println!("\n--- BUSCA EM LARGURA (BFS) ---");
    for vertice in grafo.busca_em_largura("C001") {
        println!("- {}", vertice);
    }

    // Recomendacoes
    println!("\n--- RECOMENDACOES PARA C001 ---");

    let recomendacoes = grafo.recomendar_produtos("C001");

    if recomendacoes.is_empty() {
        println!("Nenhuma recomendacao encontrada.");
    } else {
        for (id, pontuacao) in recomendacoes {
            if let Some(produto) = catalogo.buscar(&id) {
                println!(
                    "{} | {} | R$ {:.2} | Pontuacao: {}",
                    produto.id, produto.nome, produto.preco, pontuacao
                );
            }
        }
    }

    // Medicao simples de desempenho da BFS
    println!("\n--- MEDICOES DE DESEMPENHO DA BFS ---");
    executar_benchmark();
}

fn executar_benchmark() {
    let volumes = [100, 500, 1000, 5000];

    for quantidade in volumes {
        let mut grafo = Grafo::novo();

        // Forma uma rede conectada com clientes e produtos.
        for i in 0..quantidade {
            let cliente = format!("C{i}");
            let produto = format!("P{i}");

            grafo.adicionar_aresta(&cliente, &produto);

            if i > 0 {
                let cliente_anterior = format!("C{}", i - 1);
                grafo.adicionar_aresta(&cliente_anterior, &produto);
            }
        }

        let inicio = Instant::now();
        let visitados = grafo.busca_em_largura("C0");
        let duracao = inicio.elapsed();

        println!(
            "Volume: {} clientes | Vertices visitados: {} | Tempo BFS: {:?}",
            quantidade,
            visitados.len(),
            duracao
        );
    }
}
