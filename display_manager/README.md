# Display Manager

Aplicativo Tauri 2, React/TypeScript, Rust e Bash para detectar monitores Hyprland e gerar regras Lua Extend/Mirror. Ele não aplica configurações, não chama `hyprctl eval` e não lê nem modifica `hyprland.lua`.

## Requisitos e execução

Requer Hyprland com `hyprctl`, Bash, Python 3, Node.js/npm e Rust.

```sh
npm install
npm run tauri dev
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
bash scripts/test-display-mode.sh
```

## Uso

Instale o executável e `display-mode.sh` juntos em `~/hypr/scripts/`. O backend obtém o caminho do próprio executável e usa esse diretório para localizar o script e gravar `display-manager.lua`; o diretório de trabalho não importa. O script precisa ter permissão de execução.

O Bash consulta `hyprctl -j monitors all`; Rust entrega identificadores, conexão, resolução e frequência ao React. Selecione Extend ou Mirror e a origem. O Bash gera Lua determinístico usando `preferred`, `auto` e `auto`, substituindo o arquivo por rename atômico. Após a geração, Rust executa `hyprctl reload`. A geração e o reload são reportados separadamente: erro de reload inclui o caminho do arquivo já gerado e não afirma que o compositor aplicou a configuração.

Atalhos: ↑/↓ ou J/K navegam pelos monitores; ←/→ alternam o modo; Enter/Espaço geram; Esc fecha a janela. Teclas são deixadas ao controle dos campos editáveis.

Exemplo de integração manual na configuração Lua principal, após a DSL `hl` existir:

```lua
dofile("/caminho/escolhido/display-manager.lua")
```

O usuário é responsável por importar o arquivo gerado. O aplicativo não altera a configuração principal nem garante que ela importe o arquivo; `hyprctl reload` só carrega a mudança se a configuração principal já importar esse arquivo.

## Testes de sessão

Os testes unitários Rust usam dados simulados. A detecção real requer uma sessão Hyprland; a geração usa `hyprctl` e pode ser exercitada com um mock desse comando no `PATH`.
