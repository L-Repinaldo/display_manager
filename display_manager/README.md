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

O Bash consulta `hyprctl -j monitors all`; Rust valida o JSON e entrega identificadores, conexão, resolução e frequência ao React. Selecione Extend ou Mirror, escolha a origem no Mirror e informe o caminho do arquivo de saída. O Bash valida os monitores, gera Lua determinístico usando `preferred`, `auto` e `auto` e substitui o arquivo por rename atômico. O diretório de saída precisa existir. O caminho inicial é `display-manager.lua` no diretório de trabalho do aplicativo.

Exemplo de integração manual na configuração Lua principal, após a DSL `hl` existir:

```lua
dofile("/caminho/escolhido/display-manager.lua")
```

O usuário é responsável por importar o arquivo gerado. O aplicativo não altera a configuração principal nem sincroniza o arquivo com o compositor.

## Testes de sessão

Os testes unitários Rust usam dados simulados. A detecção real requer uma sessão Hyprland; a geração usa `hyprctl` e pode ser exercitada com um mock desse comando no `PATH`.
