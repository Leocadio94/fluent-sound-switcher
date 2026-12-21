# 0002 — Refinar o app em Tauri e observar o WinUI 3 em Rust

- **Status:** proposta
- **Data:** 2026-12-21
- **Complementa:** [0001](0001-manter-tauri-em-vez-de-gpui.md), que continua valendo

## Contexto

O objetivo é um app mais nativo do Windows 11. Desde a 0001 mudaram três coisas:

- O GPUI ganhou repositório próprio, a versão 0.3.0 e acessibilidade via AccessKit.
  Discord e o app do Xbox para PC têm versões de teste feitas nele.
- A Microsoft publicou o [`windows-reactor`](https://crates.io/crates/windows-reactor),
  WinUI 3 declarativo em Rust. O backend atual poderia ser reaproveitado.
- O engasgo na abertura dos menus da bandeja parecia ser do WebView. Não era: a
  janela era redimensionada depois de mostrada ([janela-material.md](../janela-material.md)).

## O que foi medido

Duas POCs descartáveis (uma janela com quatro aparelhos e um botão), build de
release, na máquina do desenvolvedor (Windows 11, build 26300). O app é a 0.9.2
instalada, ociosa na bandeja, com quatro webviews. **Não é a mesma carga:** as
POCs não têm nada do app além da tela.

| | App (Tauri) | WinUI 3 (`windows-reactor` 0.101) | GPUI 0.3.0 |
|---|---|---|---|
| Memória privada residente | 90 MB | 28 MB | 17 MB |
| Memória privada reservada | ~316 MB | 136 MB | 126 MB |
| Executável | 5,5 MB | 1,6 MB + Windows App Runtime | 6,5 MB |
| Processo → janela | não medido | ~275 ms | ~260 ms |
| Menus, chamada no backend → visível | 10 a 17 ms (build de debug) | não medido | não medido |
| Controles do Windows 11 | imitados (Fluent web) | os do sistema | desenhados à mão |

## Decisão

Ficar no Tauri e gastar o esforço nos detalhes que denunciam a web. Não migrar
para nenhum dos dois agora.

## Por quê

- **GPUI não aproxima do Windows.** Ele desenha cada pixel; não há controle Fluent.
  Ganha em memória, mas a cara nativa seria reconstruída à mão. Discord e Xbox têm
  linguagem visual própria e partiram de apps muito mais pesados. No Windows ainda
  há falhas abertas que nos atingem: o Acrílico
  ([gpui#221](https://github.com/zed-industries/gpui/issues/221), que não se repetiu
  na POC) e o "clicar" do leitor de tela
  ([gpui#826](https://github.com/zed-industries/gpui/issues/826)).
- **WinUI 3 é o destino certo, cedo demais.** A POC saiu com os controles do
  sistema em ~40 linhas de tela, e o crate já tem ícone e menu de bandeja. Mas é
  uma prévia: a 0.101 não expõe janela sempre no topo (só a `master`) nem janela
  sem moldura, e há um travamento aberto ao fechar com `ContentDialog` e `TitleBar`
  ([windows-rs#5440](https://github.com/microsoft/windows-rs/issues/5440)).
- **O custo é a interface inteira.** São ~7,2 mil linhas de TypeScript a reescrever.
  As ~6,5 mil de Rust se aproveitam em parte: áudio e Bluetooth sim; bandeja,
  atalhos, atualizador, config e janelas dependem do Tauri.
- **O JavaScript não é o gargalo.** O trabalho pesado já é Rust, e os menus aparecem
  em um ou dois quadros.

## Quando reavaliar

Fazer uma POC de verdade do WinUI (troca rápida e menu, com áudio real, sobre um
jogo em tela cheia) quando uma versão publicada do `windows-reactor` tiver janela
sempre no topo e sem moldura, e o travamento acima estiver resolvido.

## Consequências

- O app segue com as armadilhas do WebView2 listadas no `CLAUDE.md`.
- Os próximos passos visuais são os de [pendencias.md](../pendencias.md).
