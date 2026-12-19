# display_manager
- Estender e espelhar monitores. - Gerenciar resolução e frequência. - Configurar escala (scaling). - Ajustar posicionamento relativo. - Criar perfis para diferentes monitores. - Salvar configurações por dispositivo. - Detectar conexão e desconexão de monitores. - Gerenciar configurações específicas do Hyprland.


src/
├── main.rs
├── lib.rs
├── error.rs
│
├── domain/
│   ├── mod.rs
│   ├── monitor.rs
│   ├── resolution.rs
│   ├── display_mode.rs
│   └── layout.rs
│
├── application/
│   ├── mod.rs
│   └── ports/
│       ├── mod.rs
│       └── display_backend.rs
│
└── infrastructure/
    ├── mod.rs
    └── backends/
        ├── mod.rs
        └── hyprland/
            └── mod.rs