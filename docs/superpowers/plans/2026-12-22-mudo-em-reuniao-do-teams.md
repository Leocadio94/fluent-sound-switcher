# Mudo só do Teams em reunião: plano de implementação

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** em reunião do Teams, o atalho de mudo muta só o Teams, e o app mostra o estado real da reunião.

**Architecture:** uma thread (`teams.rs`) descobre a reunião e lê o botão de microfone do Teams. `mute.rs` guarda os estados do Windows e do Teams separados e mostra "mudo" se qualquer um estiver mudo. `callmute.rs` vira uma fila com um alvo, que envia Win+Alt+K e confere o resultado no botão.

**Tech Stack:** Rust, Tauri v2, crate `windows` 0.58 (Core Audio, UI Automation, `SendInput`), React 19, i18next.

**Spec:** `docs/decisions/0003-em-reuniao-mutar-so-o-teams.md`

## Global Constraints

- Nenhuma dependência nova. As features da crate `windows` já estão todas no `Cargo.toml`.
- Chave da config: `micMuteCallShortcut`, a mesma de hoje, desligada por padrão.
- Tempos: procurar a reunião a cada 1 s; ler o botão a cada 150 ms; confirmar em até 1,5 s; esperar as teclas soltarem por até 5 s.
- Fora de reunião nunca sai Win+Alt+K. Na dúvida ao mutar, muta no Windows.
- O CLI não muda.
- Release usa `panic = "abort"`: nada de `unwrap`/`expect` nas threads novas.
- Log só com `log::`. Não registrar nome de janela, título de reunião nem texto lido do Teams.
- Comentários em inglês e curtos; raciocínio longo em `docs/`. Commits sem metadados de IA.
- Cada tarefa termina com `cargo fmt --check`, `cargo clippy -D warnings` e `cargo test` passando.

## Review Focus

1. Trocar de headset no meio da reunião: a sessão de captura cai e volta; o app não pode achar que a reunião acabou (Tarefa 1).
2. Teams em outro idioma: o botão não é entendido e o atalho volta a mutar o Windows (Tarefa 1).
3. O usuário muda o botão do Teams enquanto o envio espera as teclas: não pode sair um Win+Alt+K que desfaça a escolha (Tarefa 3).
4. A reunião acaba com um pedido de mudo pendente: o microfone fica mudo no Windows (Tarefa 3).
5. Duas chamadas, uma em espera: só dá para conferir em reunião real (Tarefa 5).

---

### Task 1: Detectar a reunião e ler o botão

**Files:**
- Create: `src-tauri/src/audio/sessions.rs`, `src-tauri/src/teams.rs`
- Modify: `src-tauri/src/audio/mod.rs`, `src-tauri/src/lib.rs` (`mod teams;` e `teams::start(handle)` logo depois de `mute::refresh(handle)`)

**Interfaces:**
- Consumes: `config::mic_mute_call_shortcut(&AppHandle) -> bool`, `audio::ensure_com()`
- Produces: `audio::is_capturing(exe: &str) -> windows::core::Result<bool>`; `teams::start(app: &AppHandle)`

- [ ] **Step 1: Testes do nome do processo, em `sessions.rs`**

```rust
#[test]
fn matches_only_the_file_name_ignoring_case() {
    assert!(is_exe(r"C:\Apps\MS-Teams.exe", "ms-teams.exe"));
    assert!(!is_exe(r"C:\ms-teams.exe\other.exe", "ms-teams.exe"));
    assert!(!is_exe(r"C:\Apps\not-ms-teams.exe", "ms-teams.exe"));
}
```

- [ ] **Step 2: Testes do botão e do rastreador, em `teams.rs`**

```rust
#[test]
fn the_button_offers_the_opposite_of_the_state() {
    assert_eq!(parse_button("Ativar\u{a0}mudo do\u{a0}microfone"), Some(false));
    assert_eq!(parse_button("Desativar\u{a0}mudo do\u{a0}microfone"), Some(true));
    assert_eq!(parse_button("Mute mic"), Some(false));
    assert_eq!(parse_button("Unmute mic"), Some(true));
}

#[test]
fn an_empty_or_unknown_name_is_not_a_state() {
    for name in ["", "Muted", "Ativar câmera", "Mikrofon stummschalten"] {
        assert_eq!(parse_button(name), None, "{name}");
    }
}

#[test]
fn a_meeting_needs_both_signals() {
    let t = Instant::now();
    assert_eq!(Tracker::default().observe(t, true, None), None);
    assert_eq!(Tracker::default().observe(t, false, Some(true)), None);
    assert_eq!(Tracker::default().observe(t, true, Some(true)), Some(true));
}

#[test]
fn losing_one_signal_is_tolerated_for_two_seconds() {
    let t = Instant::now();
    let mut headset_swap = Tracker::default();
    headset_swap.observe(t, true, Some(true));
    let s = |ms| t + Duration::from_millis(ms);
    assert_eq!(headset_swap.observe(s(100), false, Some(true)), Some(true));
    assert_eq!(headset_swap.observe(s(1900), true, Some(true)), Some(true));
    // The grace restarts after a recovery, and the last state is kept.
    assert_eq!(headset_swap.observe(s(3000), true, None), Some(true));
    assert_eq!(headset_swap.observe(s(4900), true, None), Some(true));
    assert_eq!(headset_swap.observe(s(5100), true, None), None);
}

#[test]
fn losing_both_signals_ends_the_meeting_at_once() {
    let t = Instant::now();
    let mut tracker = Tracker::default();
    tracker.observe(t, true, Some(true));
    assert_eq!(tracker.observe(t, false, None), None);
}
```

- [ ] **Step 3: Rodar e ver falhar**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: não compila; `is_exe`, `parse_button` e `Tracker` não existem.

- [ ] **Step 4: Implementar `sessions.rs`**

- `fn is_exe(path: &str, exe: &str) -> bool`: compara o nome do arquivo, sem diferenciar maiúsculas.
- `pub fn is_capturing(exe: &str) -> windows::core::Result<bool>`: percorre os endpoints de captura ativos, `IAudioSessionManager2` → `GetSessionEnumerator`, e procura uma sessão `AudioSessionStateActive` cujo processo (`IAudioSessionControl2::GetProcessId` + `QueryFullProcessImageNameW` com `PROCESS_QUERY_LIMITED_INFORMATION`) seja `exe`. Endpoint ou processo que falhar é pulado; feche o handle do processo.

- [ ] **Step 5: Implementar a parte pura de `teams.rs`**

- `fn parse_button(name: &str) -> Option<bool>` (`true` = mudo): compara **palavras inteiras** no começo, em minúsculas, com `split_whitespace` (que já trata U+00A0). `desativar mudo` e `unmute` = mudo; `ativar mudo` e `mute` = aberto. Nunca `contains`: "desativar" contém "ativar".
- `#[derive(Default)] struct Tracker` com `fn observe(&mut self, now: Instant, capturing: bool, button: Option<bool>) -> Option<bool>`: entra com os dois sinais, sai na hora sem nenhum, tolera a falta de um por `LOST_GRACE = 2 s` e mantém o último estado do botão enquanto ele não puder ser lido.

- [ ] **Step 6: Implementar o leitor e a thread**

- `pub fn start(app: &AppHandle)`: thread `"teams-meeting"`, no molde de `gamepad::start`.
- Opção desligada: descarta o que tiver, dorme 1 s e não cria nada de UI Automation.
- Sem captura do Teams: dorme 1 s. A UI Automation só é criada com `is_capturing("ms-teams.exe")` verdadeiro, porque ligá-la faz o Teams manter a árvore de acessibilidade.
- Com captura: `CUIAutomation8` via `IUIAutomation2`, com `SetConnectionTimeout` e `SetTransactionTimeout` em 1000 ms, para um Teams travado não prender a thread.
- Busca: `FindWindowExW` em laço pela classe `TeamsWebView`, `ElementFromHandle`, `FindFirst(TreeScope_Descendants)` com `UIA_AutomationIdPropertyId == "microphone-button"`. No máximo uma busca por segundo enquanto não achar.
- Guarda o elemento e lê `CurrentName` a cada 150 ms. Erro ou nome não entendido: descarta o elemento, busca de novo e confere a sessão na hora. Com leitura boa, a sessão é conferida a cada 1 s.
- Nesta tarefa, só registra no log a entrada (`Teams meeting detected`), a saída (`Teams meeting ended`) e, uma vez por reunião, captura ativa sem botão legível por mais de 10 s (`warn`).

- [ ] **Step 7: Rodar os checks**

Run: `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
Expected: tudo passa.

- [ ] **Step 8: Commit**

`git commit -m "feat(mudo): detectar reunião do Teams"`

---

### Task 2: Mostrar o estado real da reunião

**Files:**
- Modify: `src-tauri/src/mute.rs`, `src-tauri/src/teams.rs`, `src-tauri/src/commands.rs:223` e `:253`

**Interfaces:**
- Consumes: o `Option<bool>` de `Tracker::observe` (Tarefa 1)
- Produces, em `mute.rs`:
  - `#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct MicState { pub windows: bool, pub teams: Option<bool> }` com `pub fn shown(self) -> bool`
  - `pub fn mic_state(app: &AppHandle) -> MicState`
  - `pub fn current(app: &AppHandle) -> bool` (continua existindo; devolve `shown()`)
  - `pub fn apply_windows(app: &AppHandle, muted: bool)` (substitui `apply`; sempre publica)
  - `pub fn observe_windows(app: &AppHandle, muted: bool)` e `pub fn set_teams(app: &AppHandle, teams: Option<bool>)` (só publicam se `shown()` mudar)

- [ ] **Step 1: Teste, em `mute.rs`**

```rust
#[test]
fn shows_muted_when_either_side_is() {
    let shown = |windows, teams| MicState { windows, teams }.shown();
    assert!(!shown(false, None));
    assert!(shown(true, None));
    assert!(!shown(false, Some(false)));
    assert!(shown(false, Some(true)));
    assert!(shown(true, Some(false)));
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --manifest-path src-tauri/Cargo.toml shows_muted`
Expected: não compila; `MicState` não existe.

- [ ] **Step 3: Implementar**

- `MuteState.mic` passa a ser `Mutex<MicState>`. Solte a trava antes de publicar, e recupere-a se estiver envenenada (`unwrap_or_else(PoisonError::into_inner)`).
- Publicar continua sendo ícone, overlay e `mic-mute-changed`, sempre com `shown()`.
- `refresh` e `toggle_device_mute` (`commands.rs:223`) usam `apply_windows`.
- `sync_arrived_mic` usa `mic_state(app).windows`, com comentário curto: o mudo do Teams não pode vazar para um microfone que acabou de chegar.
- `get_mic_muted` recebe `app` e devolve `mute::current(&app)`. Hoje lê o Windows direto, e a janela abriria mostrando "aberto" com o Teams mudo.
- `teams.rs` chama `set_teams` a cada mudança e, em reunião, `observe_windows(is_mic_muted())` a cada 1 s, para o mudo feito pelo CLI ou pelo Windows aparecer. Ao desligar a opção, `set_teams(app, None)`.

- [ ] **Step 4: Rodar os checks** (mesmo comando da Tarefa 1). Expected: tudo passa.

- [ ] **Step 5: Commit**

`git commit -m "feat(mudo): mostrar o mudo do Teams na bandeja e no indicador"`

---

### Task 3: O atalho muta só o Teams

**Files:**
- Modify: `src-tauri/src/callmute.rs`, `src-tauri/src/mute.rs`, `src-tauri/src/teams.rs`

**Interfaces:**
- Consumes: `MicState`, `mic_state`, `current`, `apply_windows`, `set_teams` (Tarefa 2)
- Produces:
  - `callmute::toggle(app: &AppHandle, shown: bool)`, `callmute::hand_over(app: &AppHandle)`, `callmute::is_busy() -> bool`
  - `mute::set_windows(app: &AppHandle, muted: bool) -> windows::core::Result<()>`: respeita `micMuteAllDevices` e chama `apply_windows`

- [ ] **Step 1: Testes, em `callmute.rs`**

```rust
fn state(windows: bool, teams: Option<bool>) -> MicState {
    MicState { windows, teams }
}

#[test]
fn muting_in_a_meeting_touches_only_teams() {
    assert_eq!(next_step(true, state(false, Some(false))), Step::SendChord);
    assert_eq!(next_step(true, state(false, Some(true))), Step::Done);
}

#[test]
fn windows_reopens_only_after_teams_confirms_the_mute() {
    assert_eq!(next_step(true, state(true, Some(false))), Step::SendChord);
    assert_eq!(next_step(true, state(true, Some(true))), Step::OpenWindows);
}

#[test]
fn opening_clears_both_sides() {
    assert_eq!(next_step(false, state(true, Some(true))), Step::OpenWindows);
    assert_eq!(next_step(false, state(false, Some(true))), Step::SendChord);
    assert_eq!(next_step(false, state(false, Some(false))), Step::Done);
}

#[test]
fn without_a_meeting_no_chord_goes_out() {
    assert_eq!(next_step(true, state(false, None)), Step::MuteWindows);
    assert_eq!(next_step(true, state(true, None)), Step::Done);
    assert_eq!(next_step(false, state(true, None)), Step::OpenWindows);
    assert_eq!(next_step(false, state(false, None)), Step::Done);
}

#[test]
fn quick_presses_only_change_the_target() {
    let mut queue = Queue::default();
    assert!(queue.toggle(false)); // starts the worker, target: muted
    assert!(!queue.toggle(false)); // still waiting: back to open
    assert!(!queue.toggle(false)); // and muted again
    assert_eq!(queue.target(), Some(true));
}

#[test]
fn a_press_during_the_last_step_keeps_the_worker_going() {
    let mut queue = Queue::default();
    queue.toggle(false);
    queue.toggle(false);
    assert!(!queue.finish(true)); // the target became open meanwhile
    assert!(queue.finish(false));
    assert_eq!(queue.target(), None);
}

#[test]
fn a_hand_over_never_overrides_a_press() {
    let mut queue = Queue::default();
    queue.toggle(true); // target: open
    assert!(!queue.hand_over());
    assert_eq!(queue.target(), Some(false));
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --manifest-path src-tauri/Cargo.toml callmute`
Expected: não compila; `next_step`, `Step` e `Queue` não existem.

- [ ] **Step 3: Implementar a parte pura**

- `fn next_step(target: bool, state: MicState) -> Step`, com `enum Step { Done, SendChord, OpenWindows, MuteWindows }`.
- `#[derive(Default)] struct Queue`, guardada em um `static Mutex<Queue>`:
  - `toggle(&mut self, shown: bool) -> bool`: alvo = inverso do alvo pendente ou, sem pendente, de `shown`. Devolve se é preciso iniciar o trabalhador.
  - `hand_over(&mut self) -> bool`: alvo = mudo, só se não houver pendente. Mesmo retorno.
  - `target(&self) -> Option<bool>`.
  - `finish(&mut self, done: bool) -> bool`: limpa e devolve `true` só se o alvo ainda for `done`.

- [ ] **Step 4: Implementar o trabalhador**

Um só `spawn_blocking` por vez, em laço, relendo alvo e `mic_state` a cada volta:

- `Done`: `finish`; se devolver `false`, continua.
- `OpenWindows` / `MuteWindows`: `mute::set_windows`. Em erro, registra e encerra com `finish`.
- `SendChord`: espera as teclas soltarem (`RELEASE_TIMEOUT = 5 s`), **recalcula** `next_step` e só envia se ainda for `SendChord`. Depois espera `teams == Some(alvo enviado)` por até `CONFIRM_TIMEOUT = 1500 ms`.
- Teclas presas ou sem confirmação: `log::warn!` e, se o alvo atual for mudo, `mute::set_windows(app, true)`; se for abrir, não mexe em nada. Encerra com `finish`; se o alvo mudou nesse meio-tempo, continua.

`trigger` sai do arquivo. Atualize o comentário do topo: o estado agora é lido do botão do Teams.

- [ ] **Step 5: Ligar em `mute.rs` e `teams.rs`**

- `toggle_mic`: com `mic_state(app).teams.is_some()`, atualiza o Windows com `observe_windows(is_mic_muted()?)`, chama `callmute::toggle(app, current(app))` e devolve `current(app)`. Devolver o alvo faria a janela mostrar um estado que ainda não é real; o evento `mic-mute-changed` traz a mudança. Sem reunião, fica como hoje, sem Win+Alt+K.
- `teams.rs`: ao passar de fora para dentro de uma reunião com o Windows mudo, `callmute::hand_over(app)`. A leitura periódica do Windows é pulada enquanto `callmute::is_busy()`, para não gravar por cima um valor antigo.

- [ ] **Step 6: Rodar os checks** (mesmo comando da Tarefa 1). Expected: tudo passa.

- [ ] **Step 7: Commit**

`git commit -m "feat(mudo): em reunião do Teams, mutar só o Teams"`

---

### Task 4: Textos e documentação

**Files:**
- Modify: `src/i18n/locales/pt-BR.json:80-81`, `src/i18n/locales/en.json:80-81`, `src/hooks/useMicMute.ts` (comentário), `src-tauri/src/config.rs` (comentário de `mic_mute_call_shortcut`), `docs/mic-mute-scope.md`, `CLAUDE.md`, `README.md:74`, `README.pt-BR.md:76`, `CHANGELOG.md`

- [ ] **Step 1: Trocar os textos da opção**

| Chave | pt-BR | en |
|---|---|---|
| `callShortcut` | Em reunião do Teams, mutar só o Teams | In a Teams meeting, mute only Teams |
| `callShortcutHint` | O atalho aciona o mudo do próprio Teams (Win+Alt+K) e o app mostra o estado real da reunião. Outros apps continuam ouvindo o microfone. Fora de reunião, muta no Windows. Funciona com o Teams para desktop em português ou inglês. | The shortcut uses Teams' own mute (Win+Alt+K) and the app shows the real meeting state. Other apps can still hear the microphone. Outside a meeting, it mutes in Windows. Works with the Teams desktop app in Portuguese or English. |

- [ ] **Step 2: Atualizar os documentos**

- `mic-mute-scope.md`: reescrever a seção "Mudo de chamada do Windows" com o novo comportamento, link para a ADR 0003, e corrigir "Não existe mudo dentro do Teams". Registrar o medido em 22/12/2026: com tudo minimizado, o botão continuou legível e acompanhou 4 mudanças; também com a janela compacta aberta (3) e com outra janela em primeiro plano (2); a captura seguiu ativa em 84 s de mudo.
- `CLAUDE.md`: layout (`teams.rs`, `callmute.rs`, `audio/sessions.rs`, que hoje consta como "not built yet") e a nota "Mic mute scope": dois estados, `current` = qualquer um mudo, `sync_arrived_mic` usa o do Windows, botão lido por palavra inteira.
- READMEs: a linha do mudo nos dois. No pt-BR, tirar o "em inglês" do link: o documento está em português.
- `CHANGELOG.md`: criar `## [Unreleased]` com `### Changed` (novo comportamento da opção, avisando quem já a usa que fora de reunião não sai mais Win+Alt+K e que outros apps continuam ouvindo) e `### Fixed` (mudo do Teams e do app divergindo).

- [ ] **Step 3: Rodar** `pnpm lint && pnpm test`. Expected: passa, inclusive a paridade dos locales.

- [ ] **Step 4: Commit**

`git commit -m "docs(mudo): descrever o mudo em reunião do Teams"`

---

### Task 5: Reunião real e PR

- [ ] **Step 1: Os cinco checks** do `CLAUDE.md`. Expected: todos passam.

- [ ] **Step 2: Roteiro com o usuário**, app em `pnpm tauri:dev`, com o app instalado fechado (os dois disputam o mesmo atalho)

1. Mutar e abrir pelo atalho: só o Teams muda; bandeja e indicador acompanham.
2. Mutar pelo botão do Teams: o app mostra mudo; o próximo toque abre.
3. Vários toques rápidos e um toque longo: app e Teams terminam iguais.
4. **Entrar com o Windows já mudo**: o Teams fica mudo, o Windows reabre e nada volta a abrir sozinho nos 30 s seguintes.
5. Trocar de headset durante a reunião, com o Teams mudo.
6. `fluent-sound-switcher mute` pelo terminal durante a reunião: o app mostra mudo.
7. Tela de entrada, sala de espera e duas chamadas (uma em espera).
8. Desligar a opção no meio da reunião.
9. Teams em inglês: conferir o texto real do botão e ajustar `parse_button` se for outro.
10. Sair mudo: volta a valer o Windows.

- [ ] **Step 3: Anotar em `mic-mute-scope.md`** o que o roteiro mostrou, inclusive o que não foi testado.

- [ ] **Step 4: Remover este plano** (`git rm`), dar push, abrir o PR e revisar com `/code-review`. Merge e release só com confirmação do usuário.
