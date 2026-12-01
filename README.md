
# ConectaStore — Sistema de Recomendação de Produtos Baseado em Grafos

## 1. Objetivo do projeto

O ConectaStore é um sistema de recomendação de produtos desenvolvido em Rust, utilizando estruturas de dados e conceitos de teoria dos grafos.

O objetivo é demonstrar como os relacionamentos entre clientes e produtos podem ser representados por um grafo para identificar produtos que ainda não foram adquiridos por determinado cliente, mas que aparecem nas compras de outros clientes com interesses semelhantes.

## 2. Funcionamento do sistema

O sistema possui um catálogo de produtos e uma estrutura de grafo que representa os relacionamentos entre clientes e produtos.

Os identificadores seguem a seguinte convenção:
- C: representa um cliente.
- P: representa um produto.

Quando um cliente adquire um produto, uma aresta conecta os dois vértices.

A partir desses relacionamentos, o sistema identifica produtos que podem ser recomendados ao cliente consultado.

## 3. Modelagem do grafo

O projeto utiliza um grafo não direcionado e não ponderado, representado por uma lista de adjacência.

**Vértices:**
- Clientes cadastrados.
- Produtos disponíveis ou relacionados às compras.

**Arestas:**
- Representam a relação de compra entre um cliente e um produto.

**Tipo de grafo:**
- Não direcionado: a conexão pode ser percorrida nos dois sentidos.
- Não ponderado: cada aresta representa uma relação existente, sem atribuição de peso individual.

A pontuação das recomendações é calculada a partir dos relacionamentos compartilhados entre clientes e produtos.

## 4. Estruturas de dados utilizadas

### HashMap

Utilizado para armazenar e localizar produtos pelo identificador e para representar as listas de adjacência do grafo.

### Vec

Utilizado para armazenar os vizinhos de cada vértice e organizar os resultados das recomendações.

### HashSet

Utilizado para controlar os vértices visitados durante a busca em largura e evitar recomendações de produtos que o cliente já possui.

### VecDeque

Utilizado como fila na implementação da busca em largura (BFS).

## 5. Algoritmos implementados

### Busca em largura (BFS)

A busca em largura percorre o grafo a partir de um vértice inicial, visitando seus vizinhos e posteriormente os vértices alcançáveis.

A implementação utiliza uma fila e um conjunto de vértices visitados.

### Sistema de recomendação

O algoritmo de recomendação analisa os produtos relacionados ao cliente consultado, identifica outros clientes conectados aos mesmos produtos e verifica quais produtos adicionais esses clientes possuem.

Os produtos já adquiridos pelo cliente são excluídos das recomendações.

Os resultados são organizados por pontuação, em ordem decrescente.

## 6. Complexidade computacional

Considerando V como o número de vértices e E como o número de arestas:

- Busca em largura (BFS): O(V + E), utilizando lista de adjacência.
- Armazenamento do grafo: O(V + E).
- Consulta de produtos no HashMap: O(1) em média.
- Inserção e consulta de elementos em HashSet: O(1) em média.

A complexidade do algoritmo de recomendação depende da quantidade de relacionamentos percorridos e dos produtos candidatos analisados.

## 7. Organização do projeto

```text
megastore/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── grafo.rs
│   └── produto.rs
├── tests/
│   └── integracao.rs
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── README.md
```

## 8. Tecnologias utilizadas

- Linguagem Rust.
- Cargo para gerenciamento e execução do projeto.
- Git e GitHub para versionamento e disponibilização do código.
- GitHub Codespaces e Visual Studio Code para desenvolvimento.

## 9. Como executar o projeto

É necessário ter o Rust e o Cargo instalados.

Clone o repositório:

```bash
git clone URL_DO_REPOSITORIO
```

Entre na pasta:

```bash
cd megastore
```

Execute o sistema:

```bash
cargo run
```

## 10. Como executar os testes

Para executar todos os testes:

```bash
cargo test
```

O projeto possui:
- 4 testes unitários relacionados ao grafo.
- 3 testes unitários relacionados ao catálogo de produtos.
- 2 testes de integração.

**Resultado da validação:** 9 testes aprovados e nenhuma falha.

## 11. Resultados de desempenho

Foram realizadas medições do tempo de execução da busca em largura (BFS) em diferentes volumes de dados.

| Clientes | Vértices visitados | Tempo observado |
|---:|---:|---:|
| 100 | 200 | 356,575 µs |
| 500 | 1.000 | 1,970214 ms |
| 1.000 | 2.000 | 3,620742 ms |
| 5.000 | 10.000 | 12,955141 ms |

Os tempos representam uma execução observada no ambiente de desenvolvimento e podem variar conforme os recursos computacionais disponíveis.

A construção do grafo ocorre antes da medição; os tempos apresentados correspondem à execução da BFS.

## 12. Escalabilidade e desempenho

A utilização de lista de adjacência permite armazenar somente as conexões existentes entre os vértices, evitando o custo de uma matriz de adjacência em grafos esparsos.

O uso de HashMap e HashSet permite realizar consultas e verificações com custo médio constante, contribuindo para a eficiência das operações.

A busca em largura apresenta complexidade O(V + E), permitindo percorrer os vértices e arestas alcançáveis a partir de um ponto inicial.

## 13. Vídeo pitch

Demonstração do projeto, apresentação da modelagem do grafo, estruturas de dados, execução do sistema, testes e resultados de desempenho.

**Link do vídeo:** https://www.youtube.com/watch?v=gNKY3uWZIaU

## 14. Autor e repositório

**Projeto:** ConectaStore — Sistema de Recomendação de Produtos Baseado em Grafos.

**Repositório GitHub:** https://github.com/tonyandersonrocha-sys/megastore

## 15. Publicação deste projeto no Linkedin:
https://www.linkedin.com/feed/update/urn:li:activity:7533445952528027649/
