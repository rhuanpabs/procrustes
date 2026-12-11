<div align="center">

<img src="assets/procrustes.png" width="112" alt="Ícone do Procrustes: um leito grego apertado por duas setas">

# Procrustes

**Encolhe vídeos até caberem no limite de upload do Discord.**<br>
Arraste o vídeo para a janela e pronto: ele sai no tamanho certo, com o mesmo nome e no mesmo lugar.

[![Última versão](https://img.shields.io/github/v/release/rhuanpabs/procrustes?style=flat-square&label=vers%C3%A3o&color=E68D52)](https://github.com/rhuanpabs/procrustes/releases/latest)
[![Windows 10 e 11](https://img.shields.io/badge/Windows-10%20%7C%2011-2C231E?style=flat-square)](#como-usar)
[![Feito em Rust](https://img.shields.io/badge/feito%20em-Rust-2C231E?style=flat-square&logo=rust)](#como-compilar)
[![H.264 + AAC](https://img.shields.io/badge/sa%C3%ADda-H.264%20%2B%20AAC-2C231E?style=flat-square)](#como-funciona)

[**Baixar para Windows**](https://github.com/rhuanpabs/procrustes/releases/latest) ·
[Como usar](#como-usar) ·
[Como funciona](#como-funciona) ·
[Como compilar](#como-compilar) ·
[Novidades](CHANGELOG.md)

<br>

<img src="docs/img/comprimindo.png" width="760" alt="Janela do Procrustes comprimindo um vídeo, com barra de progresso, tempo restante e a fila de vídeos">

</div>

<br>

## Por que "Procrustes"?

Na mitologia grega, Procrustes era um bandido que obrigava todo viajante a caber
exatamente na sua cama: esticava quem era baixo e cortava quem era alto. O
programa faz a mesma coisa com vídeos, só que sem violência: o vídeo **tem** que
caber no limite, e o Procrustes ajusta bitrate, resolução e taxa de quadros até
caber, perdendo o mínimo possível de qualidade.

## O que ele faz

- **Comprime para o limite que você escolher.** Tem atalhos para 10, 25, 50, 100
  e 500 MB, ou você digita qualquer valor entre 1 e 2000 MB.
- **Troca o original pelo comprimido.** O original vai para a **Lixeira** (dá para
  recuperar) e o vídeo comprimido fica no mesmo lugar, com o mesmo nome e a
  mesma data de modificação.
- **Nunca estraga o original.** Se der erro, se você cancelar ou se fechar a
  janela no meio, o original continua intacto e o arquivo temporário é apagado.
- **Não mexe no que já cabe.** Vídeos abaixo do limite são só conferidos e
  ficam como estão.
- **Cabe num `.exe` só.** O FFmpeg vem embutido: não precisa instalar nada nem
  configurar o PATH.
- **Pensado para gravações de jogos.** Mistura num só o áudio que vem em faixas
  separadas (jogo e microfone, como o NVIDIA App grava), converte vídeos HDR
  para SDR e respeita vídeos verticais ou girados.
- **Gera arquivos que tocam direto no Discord.** H.264 + AAC em MP4, o formato
  que abre no navegador, no app e no celular.

## Prints

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/img/tela-inicial.png" alt="Tela inicial com a área para soltar vídeos e os atalhos de limite"><br>
      <sub><b>Tela inicial.</b> Arraste os vídeos ou clique para escolher.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/img/soltar.png" alt="Janela coberta pelo aviso 'Solte para comprimir' enquanto arquivos são arrastados"><br>
      <sub><b>Arrastando arquivos.</b> A janela inteira vira área de soltar.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/img/comprimindo.png" alt="Vídeo sendo comprimido com tempo restante estimado"><br>
      <sub><b>Comprimindo.</b> Progresso, tempo restante e a fila.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/img/concluido.png" alt="Fila concluída mostrando a redução de cada vídeo e o total economizado"><br>
      <sub><b>Pronto.</b> Quanto cada vídeo encolheu e o total economizado.</sub>
    </td>
  </tr>
</table>

## Como usar

1. **Baixe** o `procrustes.exe` na [página de versões](https://github.com/rhuanpabs/procrustes/releases/latest).
   É um arquivo só, sem instalador. Junto vem o `SHA256SUMS.txt`, caso você
   queira conferir a integridade do download.
2. **Abra o programa.** Na primeira vez ele prepara o FFmpeg embutido, o que leva
   alguns segundos (a barra de baixo mostra "Preparando o FFmpeg…"). Nas
   próximas vezes abre na hora.
3. **Escolha o limite** em "Limite por vídeo": clique num dos atalhos ou arraste
   o campo para os lados (clique duas vezes nele para digitar). O valor fica
   salvo para a próxima vez.
4. **Coloque os vídeos na fila** de um destes jeitos:
   - arraste os arquivos para a janela;
   - clique na área tracejada (ou aperte <kbd>Ctrl</kbd>+<kbd>O</kbd>) e escolha os vídeos;
   - arraste os vídeos para cima do ícone do `procrustes.exe`, mesmo com ele fechado.
5. **Espere.** Os vídeos são comprimidos um de cada vez. O título da janela
   mostra o progresso e, se a janela estiver em segundo plano, o ícone pisca na
   barra de tarefas quando a fila termina.

### O que aparece em cada vídeo

| Na tela | O que quer dizer |
| --- | --- |
| `na fila` | Esperando a vez. |
| `analisando…` | Lendo duração, resolução e faixas de áudio do vídeo. |
| `comprimindo 23% · 1ª passada` | Primeira passada: o encoder estuda o vídeo para distribuir bem os bits. |
| `comprimindo 71% · faltam ~2 min` | Segunda passada, que grava o arquivo, com o tempo estimado. |
| `567,8 MB → 9,6 MB` `−98%` | Pronto: tamanho antes, depois e quanto encolheu. |
| `já cabe no limite, não mexi` | O vídeo já estava abaixo do limite. |
| mensagem em vermelho | Deu erro; o texto explica o motivo e o original não foi alterado. |
| `cancelado` | Você cancelou; o original não foi alterado. |

Os botões à direita de cada vídeo:

| Botão | Ação |
| :---: | --- |
| **✕** | Cancela o vídeo em andamento, tira da fila ou tira da lista. |
| **↻** | Tenta de novo um vídeo que deu erro ou foi cancelado. |
| **pasta** | Abre a pasta no Explorer com o vídeo comprimido selecionado. |

O botão **Limpar concluídos** tira da lista tudo o que já terminou, e a barra de
baixo soma quantos MB você economizou.

> [!TIP]
> Aqui "MB" é contado como o Windows e o Discord contam: 1 MB = 1024 × 1024
> bytes. Um vídeo de "10 MB" no Procrustes aparece como 10 MB no Explorer.

> [!NOTE]
> Quanto mais longo o vídeo e menor o limite, menor fica a resolução final. Se
> nem com a menor resolução sobrarem pelo menos 100 kbit/s para o vídeo, o
> Procrustes avisa que o vídeo é "longo demais" para aquele limite, em vez de
> entregar algo inassistível.

## Como funciona

```mermaid
%%{init: {"theme": "base", "themeVariables": {"primaryColor": "#2C231E", "primaryTextColor": "#F4E6CB", "primaryBorderColor": "#E68D52", "lineColor": "#7E6E60", "textColor": "#7E6E60", "edgeLabelBackground": "#2C231E", "tertiaryTextColor": "#F4E6CB"}}}%%
flowchart TD
    A([Vídeo]) --> B[ffprobe lê duração,<br>resolução e faixas de áudio]
    B --> C{Já cabe<br>no limite?}
    C -- sim --> D([Fica como está])
    C -- não --> E[Calcula bitrate,<br>resolução e fps]
    E --> F[x264 em duas passadas]
    F --> G{Coube e está<br>inteiro?}
    G -- passou do limite --> E
    G -- sim --> H([Original vai para a Lixeira,<br>comprimido fica no lugar])
```

1. **Análise.** O `ffprobe` lê a duração, a resolução (já considerando a
   rotação), a taxa de quadros, se o vídeo é HDR e quais faixas de áudio
   existem. Capas embutidas são ignoradas, e um arquivo que não é vídeo para
   aqui com o aviso "não é um vídeo".
2. **Plano.** O tamanho do limite (com 4% de folga para o contêiner) é dividido
   pela duração para achar o bitrate total. O áudio fica com 128 kbit/s e desce
   para 96 ou 64 quando passaria de 15% do total; o resto fica para o vídeo.
3. **Resolução e fps.** O programa testa os degraus 1440p, 1080p, 900p, 720p,
   630p, 540p, 480p e 360p (sem nunca aumentar o vídeo) e fica com o maior em
   que sobrem pelo menos 0,035 bit por pixel. Se faltar orçamento e o vídeo
   tiver mais de 30 fps, ele tenta 30 fps antes de baixar a resolução. Esse
   limiar foi calibrado medindo a qualidade com VMAF.
4. **Compressão.** Usa o x264 em duas passadas no preset `veryslow`, com
   `aq-mode=3` (protege cenas escuras e degradês, que viram blocos quando falta
   bitrate) e quadros-chave a cada 10 segundos. A escala é feita com Lanczos e
   com a cor tão precisa quanto o brilho. Vídeos HDR (PQ/HLG) são convertidos
   para SDR BT.709, senão ficariam desbotados.
5. **Conferência.** O resultado é analisado de novo: se a duração não bater, o
   arquivo é descartado como corrompido; se passou do limite, o programa
   recalcula o bitrate e tenta de novo, até 3 vezes.
6. **Troca segura.** O vídeo é escrito como `nome.procrustes-tmp.mp4` na mesma
   pasta. Só no final o original vai para a Lixeira e o temporário é renomeado.
   Se o Explorer, o antivírus ou o OneDrive estiverem segurando o arquivo, o
   programa insiste por alguns segundos antes de desistir.

**Nome do arquivo final:** `.mp4` e `.mov` mantêm o nome exato. Outros formatos
(`.mkv`, `.avi`, `.webm`…) viram `.mp4` com o mesmo nome. Se já existir outro
arquivo com esse nome, o Procrustes avisa e não sobrescreve nada.

**Áudio:** faixas separadas (por exemplo, jogo e microfone) são misturadas numa
só, porque o Discord só toca uma. Se as faixas forem dublagens em idiomas
diferentes, fica só a primeira.

<details>
<summary><b>Onde o programa guarda as coisas</b></summary>

<br>

| O quê | Onde |
| --- | --- |
| Limite escolhido | `%APPDATA%\procrustes\config.json` |
| FFmpeg embutido, depois de extraído | `%LOCALAPPDATA%\procrustes\ffmpeg\<hash>` (versões antigas são apagadas sozinhas) |
| Logs das duas passadas | Pasta temporária do Windows, apagados ao terminar |
| Vídeo em produção | Ao lado do original, como `nome.procrustes-tmp.mp4` |

Se o programa for fechado à força (pelo Gerenciador de Tarefas, por exemplo), o
Windows encerra o FFmpeg junto, para ele não ficar rodando sozinho com a CPU a
100%.

</details>

## Como compilar

### Requisitos

| Ferramenta | Para quê |
| --- | --- |
| Windows 10 ou 11, 64 bits | O programa é feito para Windows. |
| [Git](https://git-scm.com/) | Baixar o código. |
| [Rust via rustup](https://rustup.rs/) | Compilar. A versão exata do Rust está fixada em [`rust-toolchain.toml`](rust-toolchain.toml) e o rustup baixa sozinho na primeira build. |
| [Visual Studio Build Tools](https://visualstudio.microsoft.com/pt-br/visual-cpp-build-tools/) com a carga de trabalho **"Desenvolvimento para desktop com C++"** | O linker da Microsoft, o compilador C (usado pela biblioteca zstd) e o Windows SDK (que grava o ícone e a versão no `.exe`). |

Git e rustup também podem ser instalados pelo terminal:

```powershell
winget install Git.Git
winget install Rustlang.Rustup
```

### Build simples (sem FFmpeg embutido)

É o jeito mais rápido de compilar e serve bem para desenvolver:

```powershell
git clone https://github.com/rhuanpabs/procrustes.git
cd procrustes
cargo build --release
```

O executável fica em `target\release\procrustes.exe`. Sem o FFmpeg embutido, o
programa procura o `ffmpeg.exe` e o `ffprobe.exe` **na mesma pasta do `.exe`** e,
se não achar, **no PATH**.

Para rodar direto do código, use `cargo run`. Na build de desenvolvimento o
Windows abre também um console junto com a janela: se acontecer um erro interno
(um *panic*), a mensagem aparece lá.

> [!NOTE]
> A primeira build baixa as dependências e demora alguns minutos. A build de
> release usa LTO para gerar um executável menor e mais rápido, por isso
> demora mais que a de desenvolvimento.

### Build completa (com o FFmpeg embutido, igual à versão publicada)

1. Baixe um build do FFmpeg para Windows em
   [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds/releases). A versão
   publicada usa o arquivo `ffmpeg-nX.Y-latest-win64-gpl-shared-X.Y.zip` mais
   recente. Precisa ser um build **GPL**, porque o programa usa o encoder
   `libx264` e o filtro `zscale`.
2. Extraia o zip. Para conferir se o FFmpeg tem o necessário, rode na pasta
   `bin` (os dois comandos devem mostrar uma linha cada):

   ```powershell
   .\ffmpeg.exe -hide_banner -encoders | findstr libx264
   .\ffmpeg.exe -hide_banner -filters | findstr zscale
   ```

3. Aponte a variável `PROCRUSTES_FFMPEG_DIR` para essa pasta `bin` e compile:

   ```powershell
   $env:PROCRUSTES_FFMPEG_DIR = "C:\ffmpeg\bin"
   cargo build --release
   ```

O [`build.rs`](build.rs) empacota tudo o que está na pasta (o `ffmpeg.exe`, o
`ffprobe.exe` e as DLLs; o `ffplay` fica de fora) num arquivo `tar` comprimido
com zstd e embute no executável. Na primeira execução, o programa extrai esse
pacote para `%LOCALAPPDATA%\procrustes\ffmpeg\<hash>` e reaproveita nas próximas.

### Testes e verificações

```powershell
cargo test
cargo clippy --all-targets
cargo fmt --check
```

### No Linux (para desenvolver)

O programa também compila e roda no Linux, usando o FFmpeg do sistema. O que é
exclusivo do Windows (Lixeira do Windows, Explorer, Job Object) é trocado por
equivalentes ou desligado. No Ubuntu:

```bash
sudo apt install ffmpeg libxkbcommon-x11-0
cargo run
```

### Ícone

O ícone (`assets/procrustes.ico` e `assets/procrustes.png`) é desenhado por
código, no estilo dos vasos gregos de figuras negras. Para gerar de novo, rode
no Windows:

```powershell
powershell -File assets\icon.ps1
```

## Versões e publicação

Cada push na `main` dispara o workflow [`release.yml`](.github/workflows/release.yml),
que:

1. calcula a próxima versão a partir das mensagens de commit, com o
   [git-cliff](https://git-cliff.org/);
2. compila o `.exe` no Windows com o FFmpeg embutido;
3. atualiza o [`CHANGELOG.md`](CHANGELOG.md) e a versão no `Cargo.toml`, cria a tag e
   publica a versão com o `.exe` e o `SHA256SUMS.txt`.

Por isso as mensagens de commit seguem o padrão
[Conventional Commits](https://www.conventionalcommits.org/pt-br/v1.0.0/):

| Começo do commit | Exemplo | Efeito na versão |
| --- | --- | --- |
| `feat:` | `feat: atalho para escolher vídeos` | Nova versão *minor* (1.**1**.0) |
| `fix:` ou `perf:` | `fix: vídeo vertical saía deitado` | Nova versão *patch* (1.0.**1**) |
| `feat!:` ou `BREAKING CHANGE:` | `feat!: novo formato de configuração` | Nova versão *major* (**2**.0.0) |
| `docs:`, `chore:`, `ci:`, `test:`, `refactor:`, `style:`, `build:` | `docs: explica a build` | Não gera versão |

A primeira linha do commit vira o item do changelog, então vale escrever pensando
em quem vai ler a lista de novidades. Os testes rodam no seu PC antes do push,
não no CI.

## Estrutura do projeto

```text
procrustes/
├── src/
│   ├── main.rs           Ponto de entrada
│   ├── lib.rs            Declara os módulos do programa
│   ├── gui.rs            Janela: área de soltar, fila, barra de status
│   ├── theme.rs          Cores e fontes
│   ├── widgets.rs        Peças desenhadas: ícones, meandro, barra de progresso
│   ├── queue.rs          Estado da fila, independente da interface
│   ├── job.rs            Um vídeo de ponta a ponta: analisa, comprime, confere, troca
│   ├── probe.rs          Leitura do vídeo com o ffprobe
│   ├── plan.rs           Escolha de bitrate, resolução e fps
│   ├── encode.rs         x264 em duas passadas, com progresso e cancelamento
│   ├── replace.rs        Troca segura: original para a Lixeira, resultado no lugar
│   ├── paths.rs          Nome do arquivo final e do temporário
│   ├── eta.rs            Estimativa do tempo restante
│   ├── tools.rs          Localiza o FFmpeg (embutido, ao lado do .exe ou no PATH)
│   ├── embedded.rs       Extrai o FFmpeg embutido
│   ├── kill_on_exit.rs   Encerra o FFmpeg junto com o programa
│   ├── reveal.rs         "Mostrar na pasta"
│   ├── config.rs         Limite salvo entre execuções
│   └── size.rs           Conversão e formatação de MB
├── assets/               Ícone e fontes
├── docs/img/             Prints deste README
├── build.rs              Ícone no .exe e FFmpeg embutido
└── .github/              Workflow de release e scripts de versão
```

## Créditos

- [FFmpeg](https://ffmpeg.org/) e [x264](https://www.videolan.org/developers/x264.html)
  fazem a compressão. O executável publicado embute um build GPL do FFmpeg
  feito por [BtbN](https://github.com/BtbN/FFmpeg-Builds).
- [egui/eframe](https://github.com/emilk/egui) desenha a interface.
- A fonte [Inter](https://rsms.me/inter/) é distribuída sob a SIL Open Font
  License 1.1 (veja [`assets/fonts`](assets/fonts)).
- [rfd](https://github.com/PolyMeilex/rfd) abre a janela de escolher arquivos e
  [trash](https://github.com/Byron/trash-rs) manda o original para a Lixeira.
