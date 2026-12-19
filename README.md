# Grade

Protótipo de uma planilha com o **comportamento do Excel** (teclado, seleção, fórmulas, ordenar/filtrar) e o **acabamento discreto** de ferramentas modernas (espaçamento generoso, cabeçalhos leves, modo escuro).

Este repositório cobre só a **Fase 3** do plano: a grade. Ela abre um `.csv` grande e rola sem travar. Edição, fórmulas e `.xlsx` ainda não existem.

Há duas versões do mesmo protótipo:

| Pasta | Tecnologia | Estado |
|---|---|---|
| [`rust/`](rust) | Rust + egui/eframe | compila, roda e foi medida |
| [`java/`](java) | Java + Swing (sem dependências) | **escrita, mas não compilada nem testada** (não havia JDK na máquina) |

## O que a grade faz hoje

- Abre um `.csv` pelo argumento ou arrastando o arquivo para a janela.
- Pinta só as células visíveis (virtualização), com cabeçalhos e números de linha fixos.
- Seleção por mouse (clique e arraste) e teclado: setas, Shift (estende), PgUp/PgDn, Home/End, Ctrl+Home/End.
- Tema escuro com paleta provisória própria.
- Barra de status com linhas × colunas, tempo de abertura, memória e tempo de quadro.
- Os dados ficam num único buffer de texto + um deslocamento (`u32`) por célula, sem um `String` por célula.

## Desempenho (versão Rust, só a carga do arquivo)

Medido com `grade --bench`, build `release`, Windows 11. Arquivos gerados por `gen` (8 colunas).

| Arquivo | Abertura | Dados em memória | Processo |
|---|---|---|---|
| 100 mil linhas (7 MB) | 41 ms | 8,8 MB | 20 MB |
| 1 milhão de linhas (73 MB) | 367 ms | 90 MB | 100 MB |

**Não medido:** tempo de quadro na rolagem (aparece na barra de status ao rodar) e qualquer número da versão Java.

**Limite conhecido:** a rolagem usa `f32`, que perde precisão perto de 16 milhões de pixels. Com linhas de 24 px isso começa em torno de 700 mil linhas, então a rolagem pode ficar imprecisa em 1 milhão. A correção seria rolar por blocos.

## Como rodar

### Rust

```powershell
cd rust
cargo run --release --bin gen -- 1000000 1m.csv     # gera um CSV de teste
cargo run --release --bin grade -- 1m.csv           # abre a grade
cargo run --release --bin grade -- --bench 1m.csv   # só mede a carga, sem janela
```

No Windows, se o linker falhar por caminho muito longo, use um diretório de build curto: `$env:CARGO_TARGET_DIR="C:\gt"`.

### Java (não testado)

```powershell
cd java
javac Grade.java
java Grade arquivo.csv          # abre a grade
java Grade --bench arquivo.csv  # só mede a carga
```

Use um CSV gerado pelo `gen` do Rust, ou qualquer CSV com cabeçalho.

## E o Excel (.xlsx)?

**Ainda não é suportado.** O plano para a Fase 4:

- **Ler `.xlsx`:** crate [`calamine`](https://crates.io/crates/calamine).
- **Salvar `.xlsx`:** crate [`rust_xlsxwriter`](https://crates.io/crates/rust_xlsxwriter).
- **Comportamento de Excel ainda por fazer:** arrastar para preencher, editar célula, copiar/colar, desfazer/refazer, fórmulas (SOMA, MÉDIA, SE, referências como A1), ordenar e filtrar.
- **Na versão Java:** Apache POI seria o caminho equivalente.

A tabela hoje guarda só texto; para fórmulas e tipos será preciso um modelo de célula com tipo e valor calculado.

## Plano completo

1. Definir a referência (o que é "Excel", o que é "Grist" no sentido de acabamento).
2. Identidade própria: nome, cores, ícones, tipografia. Nada de cores exatas, logotipo ou textos dos projetos de referência.
3. **Protótipo da grade** (este repositório).
4. Funções essenciais: CSV/XLSX, edição, copiar/colar, desfazer, fórmulas básicas, ordenar e filtrar.
5. Acabamento: modo escuro, atalhos, testes com arquivos reais, métricas publicadas.

Referências de comportamento e visual (apenas inspiração, sem reaproveitar código): [Univer](https://github.com/dream-num/univer) e [Grist](https://github.com/gristlabs/grist-core), ambos Apache 2.0 e em TypeScript.

Veja também [`docs/design.md`](docs/design.md).

## Licença

MIT.
