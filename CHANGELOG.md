# Changelog

Todas as mudanças notáveis deste projeto são documentadas neste arquivo.

O formato é baseado no [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

A versão canônica do aplicativo fica em `Cargo.toml` (campo `[package] version`) e deve ser atualizada junto com uma entrada neste arquivo a cada alteração.

## [Não lançado]

Nenhuma mudança pendente.

## [1.2.0] - 2026-12-17

### Adicionado

- Ao anexar um arquivo (botão **Arquivo** ou arrastar e soltar), o Keeper abre o editor com o campo **Título**, igual aos itens de texto, tabela e imagem. O título é o nome/descrição usado pela busca; se ficar vazio, vale o nome do arquivo.
- O nome original do arquivo é guardado à parte, então **Abrir** e **Salvar como…** continuam usando o nome e a extensão originais.
- Arquivos existentes ganham o campo de título preenchido com o nome do arquivo na primeira abertura, sem perda de dados.

### Alterado

- O menu **…** dos itens de arquivo agora tem **Renomear**, e a janela de opções do arquivo ganhou o botão **Renomear**.
- O banco SQLite ganhou a coluna `file_name`, criada automaticamente em bancos antigos. O backup `.keeper` inclui esse campo (backups antigos continuam compatíveis).

## [1.1.0] - 2026-12-15

### Adicionado

- Barra de título própria: a janela não usa mais a barra nativa do Windows. A faixa superior serve para arrastar a janela; clique duplo nela maximiza ou restaura.
- Botões próprios de **Minimizar**, **Maximizar/Restaurar** e **Fechar** no canto direito da faixa superior, desenhados pelo app e com dica ao passar o mouse. Fechar segue o mesmo fluxo de antes (bandeja).
- Redimensionamento pelas bordas: as laterais, o topo, a base e os cantos da janela têm alça de 6 px; o cursor muda e o clique inicia o redimensionamento do sistema.

### Alterado

- A área das abas passou a ter largura limitada para dar lugar aos botões da janela.

## [1.0.3] - 2026-12-07

### Corrigido

- O menu do botão de opções abria e fechava no mesmo instante: o clique que o abria era lido como "clique fora" e o menu nunca aparecia. Agora ele permanece aberto até você escolher uma opção, clicar fora ou pressionar `Esc`.
- O botão de opções passou a ser desenhado com três pontos pintados diretamente na tela (sem depender da fonte), então nunca aparece como um quadrado vazio, e destaca ao passar o mouse.
- Cliques no botão de opções deixaram de ser interpretados pelo cartão do item (não copiam nem abrem mais o item por engano).

## [1.0.2] - 2026-12-06

### Corrigido

- O botão de opções do item (`…`, no canto direito) não respondia ao clique e aparecia como um quadrado sem função. Agora ele abre o menu **Editar** / **Duplicar** / **Excluir** com um clique; clicar fora, pressionar `Esc` ou escolher uma opção fecha o menu.
- O símbolo do botão usa reticências tipográficas suportadas pela fonte do app, sem depender de glifos ausentes.

## [1.0.1] - 2026-12-06

### Adicionado

- Menu de contexto ao clicar com o botão direito em qualquer item da lista, com as opções **Editar**, **Duplicar** e **Excluir**, sem precisar abrir o editor.

### Alterado

- O botão `⋯` do item agora apenas indica as opções disponíveis; o menu abre com o botão direito em qualquer ponto do cartão.
- Texto de ajuda ao passar o mouse passa a indicar o clique direito.

## [1.0.0] - 2026-12-06

Primeira versão estável do Keeper.

### Adicionado

- Armazenamento local em SQLite, sem conta, nuvem ou telemetria.
- Categorias em abas, com criação, renomeação, reordenação por arrastar e exclusão.
- Itens de texto, tabela, imagem e arquivo.
- Busca por categoria.
- Cópia para a área de transferência com um clique em itens de texto, tabela e imagem.
- Colagem de texto ou imagem da área de transferência (`Ctrl+V`).
- Editor de texto, editor de tabela (linhas/colunas, cópia como TSV) e visualização de imagens.
- Fixação de itens no topo, com ordenação de fixados primeiro.
- Data, horário e tamanho em KB/MB em cada item.
- Arrastar e soltar arquivos na janela para anexá-los.
- Botão **Imagem** para anexar imagens como itens de imagem copiáveis.
- Botão **Arquivo** para anexar qualquer arquivo; imagens anexadas por ele são guardadas como arquivo bruto e oferecem **Abrir** / **Salvar como…**.
- Botão **Colar** para salvar texto ou imagem da área de transferência.
- Exportação e importação de backup `.keeper` em arquivo único (manifesto + banco + imagens + arquivos), com modos **Mesclar** e **Substituir tudo**.
- Backup automático antes de substituir todos os dados; até 10 backups em `KeeperData/backups`.
- Dados portáteis ao lado do executável, com fallback para `%APPDATA%\Keeper`.
- Migração automática de dados entre localizações conhecidas, sem apagar o banco antigo.
- Ícone e menu na bandeja do sistema, com abrir, exportar, importar, iniciar com o Windows e sair.
- Atalho global `Ctrl+Alt+K` para mostrar/ocultar a janela.
- Instância única: abrir o executável novamente apenas mostra a janela existente.
- Tema escuro, tipografia Segoe UI e interface minimalista.
- Inicialização automática com o Windows (opcional).

### Corrigido

- Preservação dos dados do usuário entre atualizações e mudanças de pasta.
- Clique na estrela de fixar não dispara mais a cópia do item.
- Janela oculta na bandeja volta a responder e a ser exibida.
- Janelas de diálogo (Arquivo, Ajustes, editor, confirmação e importação) agora seguem o tema escuro, com contraste correto.
- Imagens anexadas pelo botão **Arquivo** agora podem ser abertas e salvas como arquivo, em vez de apenas copiadas.
- Abrir o executável novamente ou usar o atalho global com a janela oculta agora mostra a janela existente.

### Segurança

- O aplicativo não executa nem modifica arquivos anexados ao armazená-los; **Abrir** usa o programa padrão do Windows e deve ser usado apenas com arquivos confiáveis.
- Os dados ficam em SQLite local sem criptografia; proteja a pasta `KeeperData` em computadores compartilhados.
