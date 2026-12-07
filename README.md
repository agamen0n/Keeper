<div align="center">
  <img src="assets/icon.jpg" alt="Ícone do Keeper" width="96" height="96" />
  <h1>Keeper</h1>
  <p><strong>Textos, tabelas, imagens e arquivos sempre à mão — num só lugar, offline e portátil.</strong></p>

  <p>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/vers%C3%A3o-1.0.0-6E8BFF?style=flat-square" alt="Versão 1.0.0" /></a>
    <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Windows 10 e 11" />
    <img src="https://img.shields.io/badge/Rust-edition%202021-000000?style=flat-square&logo=rust" alt="Rust edition 2021" />
    <img src="https://img.shields.io/badge/licen%C3%A7a-a%20definir-lightgrey?style=flat-square" alt="Licença a definir" />
  </p>

  <p>
    <a href="#sobre">Sobre</a> ·
    <a href="#recursos">Recursos</a> ·
    <a href="#tipos-de-arquivo">Tipos de arquivo</a> ·
    <a href="#como-usar">Como usar</a> ·
    <a href="#dados-e-backup">Dados e backup</a> ·
    <a href="#compilando">Compilando</a> ·
    <a href="#versionamento-e-changelog">Changelog</a>
  </p>
</div>

---

## Sobre

**Keeper** é um aplicativo desktop portátil para Windows feito para guardar aquilo que você usa o tempo todo: trechos de texto, tabelas, imagens e arquivos. Tudo fica organizado em categorias, com cópia em um clique, busca, itens fixados e backup em arquivo único.

Feito em **Rust** com **egui/eframe**, o Keeper roda localmente, sem conta, sem nuvem e sem telemetria. Os dados ficam num banco **SQLite** ao lado do executável, então a pasta inteira pode ser copiada de um computador para outro.

> **Versão atual:** `1.0.0` · veja o [CHANGELOG](CHANGELOG.md).

---

## Recursos

| Recurso | Descrição |
|---|---|
| **Categorias em abas** | Crie, renomeie, reordene arrastando e exclua categorias. |
| **Quatro tipos de item** | Texto, tabela, imagem e arquivo. |
| **Cópia em um clique** | Clique num texto, tabela ou imagem para copiar na hora. |
| **Arquivos com Abrir/Salvar** | Clique num arquivo e escolha **Abrir** ou **Salvar como…**. |
| **Colar da área de transferência** | `Ctrl+V` salva texto ou imagem copiada de outro programa. |
| **Fixar no topo** | Marque itens importantes com a estrela; eles aparecem primeiro. |
| **Busca por categoria** | Filtre os itens pelo título ou conteúdo. |
| **Datas e tamanhos** | Cada item mostra data, hora e tamanho em KB/MB. |
| **Bandeja do sistema** | Feche a janela e continue com o Keeper na bandeja. |
| **Atalho global** | `Ctrl+Alt+K` mostra ou oculta a janela de qualquer lugar. |
| **Iniciar com o Windows** | Opcional, ativado nas configurações. |
| **Instância única** | Abrir o `.exe` de novo apenas traz a janela existente. |
| **Backup completo** | Exporte/importe tudo num único arquivo `.keeper`. |
| **Dados portáteis** | Pasta `KeeperData` ao lado do `.exe`, com migração automática. |
| **Tema escuro** | Interface minimalista, tipografia Segoe UI e paleta escura. |

---

## Tipos de arquivo

O botão **Arquivo** aceita **qualquer extensão**. O programa guarda os bytes originais do arquivo, sem converter nem modificar. Algumas extensões recebem tratamento especial para deixar o item mais útil:

| Ação | Extensões | Como fica | Ao clicar |
|---|---|---|---|
| **Imagem** | `.png` `.jpg` `.jpeg` `.gif` `.webp` `.bmp` | Item **IMAGEM**, convertido para PNG, com miniatura | Copia a imagem |
| **Arquivo** | Qualquer arquivo (`.pdf`, `.docx`, `.xlsx`, `.zip`, `.exe`, etc.) | Item **ARQUIVO** com os bytes originais | Abre **Abrir** / **Salvar como…** |
| **Arquivo** (imagens) | `.png` `.jpg` `.jpeg` `.gif` `.webp` `.bmp` | Item **ARQUIVO** com a imagem original | Abre **Abrir** / **Salvar como…** |
| **Arquivo** (planilhas) | `.csv` `.tsv` | Item **TABELA** | Copia como TSV |
| **Arquivo** (texto/código) | `.txt` `.md` `.json` `.xml` `.yaml` `.yml` `.log` `.ini` `.toml` `.rs` `.py` `.js` `.ts` `.html` `.css` | Item **TEXTO** | Copia o texto |
| **Arrastar e soltar** | Detecção automática | Imagem → imagem; CSV/TSV → tabela; texto/código → texto; restante → arquivo | Conforme o tipo |

> [!NOTE]
> Arquivos maiores que **2 MB** são aceitos normalmente, mas exibem um aviso de tamanho. O Keeper não define um limite rígido de extensão para o botão **Arquivo**.

> [!WARNING]
> **Abrir** usa o programa padrão do Windows. Isso inclui executáveis e scripts. Só abra arquivos em que você confia. O Keeper apenas armazena os bytes; ele não executa nada ao anexar.

---

## Como usar

1. **Execute `Keeper.exe`.** Não há instalador; o programa é portátil.
2. **Crie uma categoria** com o botão `+` nas abas, ou use a categoria **Geral** já existente.
3. **Adicione itens** pelos botões `+ Texto`, `Colar`, `+ Tabela`, `Imagem` e `Arquivo` — ou arraste arquivos para dentro da janela.
4. **Clique num item** para copiar texto/tabela/imagem. Em arquivos, escolha **Abrir** ou **Salvar como…**.
5. **Fixe itens importantes** clicando na estrela `☆`. Eles vão para o topo da categoria.
6. **Use o menu `⋯`** do item para editar, duplicar ou excluir.
7. **Feche a janela** para manter o Keeper na bandeja. Use `Ctrl+Alt+K` para mostrá-lo novamente.

### Atalhos e gestos

| Ação | O que faz |
|---|---|
| `Ctrl+V` | Cola texto ou imagem da área de transferência |
| `Ctrl+Alt+K` | Mostra/oculta a janela |
| Clique no item | Copia (texto/tabela/imagem) ou abre opções (arquivo) |
| Duplo clique | Edita o item (texto/tabela/imagem) ou abre opções (arquivo) |
| `☆` / `★` | Fixa/desafixa o item |
| `⋯` | Editar, duplicar ou excluir |
| Arrastar aba | Reordena categorias |
| Botão direito na aba | Renomear, mover ou excluir a categoria |
| Arrastar arquivo | Anexa à categoria atual |
| Fechar a janela | Mantém o Keeper na bandeja (se ativado) |

> [!NOTE]
> O atalho global `Ctrl+Alt+K` depende de o Windows permitir o registro da combinação. Se outro programa já estiver usando `Ctrl+Alt+K`, o atalho não será capturado pelo Keeper.

---

## Dados e backup

O Keeper grava tudo ao lado do executável, na pasta `KeeperData`:

```text
KeeperData/
├─ keeper.db      # banco SQLite com categorias e itens
├─ settings.json  # preferências do aplicativo
├─ backups/       # backups automáticos do banco (até 10)
└─ tmp/           # arquivos extraídos temporariamente para "Abrir"
```

- **Portátil:** para levar os dados, copie a pasta `KeeperData` junto com o `Keeper.exe`.
- **Fallback:** se a pasta do executável não for gravável, os dados vão para `%APPDATA%\Keeper`.
- **Migração automática:** ao iniciar, o Keeper procura dados em localizações conhecidas e copia o banco com mais itens, sem apagar o original. Um `.bak` é criado antes de qualquer substituição.
- **Backup de segurança:** uma cópia do banco também é mantida em `%APPDATA%\Keeper` quando possível.
- **Exportar/Importar:** use os botões no topo para gerar um arquivo `.keeper` com banco, imagens e arquivos anexados. Ao importar, escolha **Mesclar** (adiciona só o que falta) ou **Substituir tudo** (cria backup automático antes).

> [!TIP]
> Para atualizar o Keeper, substitua apenas o `Keeper.exe` e mantenha a pasta `KeeperData`. Para trocar de computador, exporte um `.keeper`, copie o arquivo e importe no destino.

---

## Instalação

1. Baixe o `Keeper.exe` na página de **Releases** do repositório.
2. Coloque o executável numa pasta em que você tenha permissão de escrita (por exemplo, `C:\Keeper`).
3. Execute o `Keeper.exe`. A pasta `KeeperData` será criada automaticamente.
4. Opcional: abra **Ajustes** (`⚙`) para ativar **Iniciar automaticamente com o Windows**.

> [!NOTE]
> Por ser um executável sem assinatura digital, o Windows SmartScreen pode exibir um aviso na primeira execução. Use **Mais informações → Executar assim mesmo** apenas se você confiar na origem do arquivo.

---

## Compilando

**Requisitos:** Windows 10/11, [Rust](https://rustup.rs/) estável (edition 2021) e toolchain MSVC.

```bash
git clone https://github.com/SEU-USUARIO/keeper.git
cd keeper
cargo build --release
```

O executável será gerado em `target/release/keeper.exe`. Durante o desenvolvimento, os dados ficam em `target/release/KeeperData`.

O SQLite é compilado junto com o projeto (`rusqlite` com a feature `bundled`), então não é necessário instalar SQLite separadamente.

---

## Estrutura do projeto

| Arquivo | Responsabilidade |
|---|---|
| `src/main.rs` | Entrada do programa, instância única, banco, migração de dados e janela do eframe |
| `src/app.rs` | Interface, ações, editores, diálogos e janelas |
| `src/model.rs` | Tipos `Item`, `Category`, `TableData` e `ItemKind` |
| `src/db.rs` | Esquema SQLite, CRUD, ordenação e hash de conteúdo |
| `src/transfer.rs` | Exportação/importação `.keeper` e backups |
| `src/clipboard.rs` | Cópia e leitura de texto/imagem |
| `src/platform.rs` | Integrações Win32: atalho global, bandeja, autostart, pastas e abertura de arquivos |
| `src/tray.rs` | Ícone e menu da bandeja |
| `src/settings.rs` | Preferências em `settings.json` |
| `src/theme.rs` | Paleta escura, fontes e estilos |
| `assets/icon.jpg` | Ícone do aplicativo |
| `KeeperData/` | Dados em tempo de execução (não versionar) |

---

## Versionamento e changelog

O projeto segue o [Versionamento Semântico](https://semver.org/lang/pt-BR/) no formato **MAJOR.MINOR.PATCH**:

| Tipo de mudança | Incremento | Exemplo |
|---|---|---|
| Correção de bug ou ajuste visual pequeno | **PATCH** | `1.0.1` |
| Nova funcionalidade compatível | **MINOR** | `1.1.0` |
| Mudança que quebra comportamento anterior | **MAJOR** | `2.0.0` |

A versão canônica fica em `Cargo.toml` (campo `version`). A cada alteração:

1. Atualize `version` em `Cargo.toml`.
2. Adicione uma entrada no [CHANGELOG.md](CHANGELOG.md).
3. Recompile com `cargo build --release`.

Consulte o [CHANGELOG](CHANGELOG.md) para o histórico completo.

---

## Limitações

- Apenas **Windows** (o aplicativo usa APIs nativas do sistema).
- Sem sincronização em nuvem, contas ou colaboração.
- Os dados ficam em SQLite local **sem criptografia**; proteja a pasta `KeeperData` em computadores compartilhados.
- Uma janela por vez (instância única).
- Arquivos grandes são aceitos, mas acima de 2 MB exibem um aviso.

---

## Licença

Este projeto ainda não possui uma licença definida. Antes de redistribuir ou reutilizar o código, entre em contato pelo repositório.

---

<div align="center">
  <sub>Feito com Rust, egui/eframe, SQLite, arboard, rfd e tray-icon.</sub>
</div>
