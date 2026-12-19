# Grade — protótipo da grade (Fase 3)

**Objetivo:** provar que dá para abrir e rolar CSVs grandes com uma grade de aparência discreta, em Rust/egui.
**Dentro:** abrir CSV (argumento ou arrastar), grade virtualizada, cabeçalhos e números de linha fixos, seleção por mouse e teclado (setas, Shift, Home/End, PgUp/PgDn), tema escuro, métricas (tempo de abertura, memória, tempo de quadro).
**Fora:** edição, fórmulas, xlsx, ordenar/filtrar, desfazer.
**Anti-objetivo:** copiar cores/logo do Univer ou Grist. Cores aqui são provisórias.
**Abordagens:** (1) TableBuilder do egui_extras — rápido, mas pouco controle de seleção/pintura; (2) pintura própria só das células visíveis — escolhida; (3) Slint — adiado.
**Memória:** todo o texto em um único `String` + um `u32` de fim por célula (sem `String` por célula).
**Limite conhecido:** f32 perde precisão de rolagem perto de ~16M px (≈700 mil linhas de 24 px); medir em 1M.
**Medição:** `gen` cria CSVs de 100k/1M linhas; `grade --bench arquivo` imprime tempo de carga e RSS sem abrir janela.
