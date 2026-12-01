use std::collections::HashMap;

/// Representa um produto da MegaStore.
#[derive(Debug, Clone, PartialEq)]
pub struct Produto {
    pub id: String,
    pub nome: String,
    pub categoria: String,
    pub preco: f64,
}

/// Gerencia o cadastro e a consulta de produtos.
#[derive(Debug, Default)]
pub struct Catalogo {
    produtos: HashMap<String, Produto>,
}

impl Catalogo {
    /// Cria um catalogo vazio.
    pub fn novo() -> Self {
        Self::default()
    }

    /// Cadastra um produto. Retorna false se o ID ja existir.
    pub fn cadastrar(&mut self, produto: Produto) -> bool {
        if self.produtos.contains_key(&produto.id) {
            return false;
        }

        self.produtos.insert(produto.id.clone(), produto);
        true
    }

    /// Busca um produto pelo identificador.
    pub fn buscar(&self, id: &str) -> Option<&Produto> {
        self.produtos.get(id)
    }

    /// Retorna a quantidade de produtos cadastrados.
    pub fn quantidade(&self) -> usize {
        self.produtos.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn produto_exemplo(id: &str) -> Produto {
        Produto {
            id: id.to_string(),
            nome: "Notebook".to_string(),
            categoria: "Informatica".to_string(),
            preco: 3500.0,
        }
    }

    #[test]
    fn cadastra_e_localiza_produto() {
        let mut catalogo = Catalogo::novo();

        assert!(catalogo.cadastrar(produto_exemplo("P001")));
        assert_eq!(catalogo.buscar("P001").unwrap().nome, "Notebook");
    }

    #[test]
    fn impede_identificador_duplicado() {
        let mut catalogo = Catalogo::novo();

        assert!(catalogo.cadastrar(produto_exemplo("P001")));
        assert!(!catalogo.cadastrar(produto_exemplo("P001")));
        assert_eq!(catalogo.quantidade(), 1);
    }

    #[test]
    fn retorna_none_para_produto_inexistente() {
        let catalogo = Catalogo::novo();

        assert!(catalogo.buscar("P999").is_none());
    }
}
