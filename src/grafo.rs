use std::collections::{HashMap, HashSet, VecDeque};

/// Grafo nao direcionado representado por lista de adjacencia.
#[derive(Debug, Default)]
pub struct Grafo {
    adjacencias: HashMap<String, Vec<String>>,
}

impl Grafo {
    /// Cria um grafo vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Adiciona um vertice ao grafo.
    pub fn adicionar_vertice(&mut self, id: &str) {
        self.adjacencias.entry(id.to_string()).or_default();
    }

    /// Adiciona uma aresta nos dois sentidos, sem duplicar conexoes.
    pub fn adicionar_aresta(&mut self, origem: &str, destino: &str) {
        self.adicionar_vertice(origem);
        self.adicionar_vertice(destino);

        let vizinhos_origem = self.adjacencias.get_mut(origem).unwrap();
        if !vizinhos_origem.iter().any(|v| v == destino) {
            vizinhos_origem.push(destino.to_string());
        }

        let vizinhos_destino = self.adjacencias.get_mut(destino).unwrap();
        if !vizinhos_destino.iter().any(|v| v == origem) {
            vizinhos_destino.push(origem.to_string());
        }
    }

    /// Consulta as conexoes diretas de um vertice.
    pub fn obter_vizinhos(&self, id: &str) -> Option<&[String]> {
        self.adjacencias.get(id).map(Vec::as_slice)
    }

    /// Percorre os vertices utilizando busca em largura (BFS).
    pub fn busca_em_largura(&self, inicio: &str) -> Vec<String> {
        let mut visitados = HashSet::new();
        let mut fila = VecDeque::new();
        let mut resultado = Vec::new();

        if !self.adjacencias.contains_key(inicio) {
            return resultado;
        }

        visitados.insert(inicio.to_string());
        fila.push_back(inicio.to_string());

        while let Some(atual) = fila.pop_front() {
            resultado.push(atual.clone());

            if let Some(vizinhos) = self.adjacencias.get(&atual) {
                for vizinho in vizinhos {
                    if visitados.insert(vizinho.clone()) {
                        fila.push_back(vizinho.clone());
                    }
                }
            }
        }

        resultado
    }

    /// Recomenda produtos com base em compras de outros clientes.
    ///
    /// Convencao dos identificadores:
    /// C = cliente; P = produto.
    ///
    /// O resultado contem o ID do produto e sua pontuacao.
    /// A pontuacao representa quantos clientes em comum indicaram
    /// aquele produto como uma possibilidade de recomendacao.
    pub fn recomendar_produtos(&self, cliente: &str) -> Vec<(String, usize)> {
        let mut comprados = HashSet::new();
        let mut pontuacoes: HashMap<String, usize> = HashMap::new();

        let Some(produtos_cliente) = self.adjacencias.get(cliente) else {
            return Vec::new();
        };

        for produto in produtos_cliente {
            comprados.insert(produto.clone());
        }

        for produto in produtos_cliente {
            if let Some(outros_clientes) = self.adjacencias.get(produto) {
                for outro_cliente in outros_clientes {
                    if outro_cliente == cliente || !outro_cliente.starts_with('C') {
                        continue;
                    }

                    if let Some(produtos_do_outro) = self.adjacencias.get(outro_cliente) {
                        for candidato in produtos_do_outro {
                            if candidato.starts_with('P') && !comprados.contains(candidato) {
                                *pontuacoes.entry(candidato.clone()).or_insert(0) += 1;
                            }
                        }
                    }
                }
            }
        }

        let mut recomendacoes: Vec<(String, usize)> = pontuacoes.into_iter().collect();

        recomendacoes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        recomendacoes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cria_conexoes_nos_dois_sentidos() {
        let mut grafo = Grafo::novo();
        grafo.adicionar_aresta("C001", "P001");

        assert!(
            grafo
                .obter_vizinhos("C001")
                .unwrap()
                .contains(&"P001".to_string())
        );
        assert!(
            grafo
                .obter_vizinhos("P001")
                .unwrap()
                .contains(&"C001".to_string())
        );
    }

    #[test]
    fn nao_duplica_arestas() {
        let mut grafo = Grafo::novo();
        grafo.adicionar_aresta("C001", "P001");
        grafo.adicionar_aresta("C001", "P001");

        assert_eq!(grafo.obter_vizinhos("C001").unwrap().len(), 1);
    }

    #[test]
    fn busca_em_largura_percorre_o_grafo() {
        let mut grafo = Grafo::novo();
        grafo.adicionar_aresta("C001", "P001");
        grafo.adicionar_aresta("C001", "P002");
        grafo.adicionar_aresta("P002", "C002");
        grafo.adicionar_aresta("C002", "P003");

        let resultado = grafo.busca_em_largura("C001");

        assert_eq!(resultado.len(), 5);
        assert!(resultado.contains(&"P003".to_string()));
    }

    #[test]
    fn recomenda_produto_que_cliente_ainda_nao_comprou() {
        let mut grafo = Grafo::novo();
        grafo.adicionar_aresta("C001", "P001");
        grafo.adicionar_aresta("C001", "P002");
        grafo.adicionar_aresta("C002", "P002");
        grafo.adicionar_aresta("C002", "P003");

        let recomendacoes = grafo.recomendar_produtos("C001");

        assert_eq!(recomendacoes, vec![("P003".to_string(), 1)]);
    }
}
