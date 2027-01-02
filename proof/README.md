# jzombie — portfolio dashboard

**Cross-platform systems engineer specializing in Rust, [CLI/TUI desktop environments](https://github.com/jzombie/term-wm), and high-performance ingestion and scoring pipelines.**

The following info is generated automatically from a [nightly graph build](https://github.com/jzombie/jzombie-graph/blob/main/data/portfolio-graph.json) of my GitHub profile. The pipeline and charts are built with [OxDock](https://github.com/jzombie/rust-oxdock), my custom DSL for [building pipelines and MCP servers](https://github.com/jzombie/rust-oxdock#mcp-hosting), with Rust handling collection.

Additional info at [blog.zenosmosis.com](https://blog.zenosmosis.com).

## Download the tools

Each tag links its release page, where the archives and checksums live — and each entry expands its own install guide.

<p align="center">
  <a href="https://github.com/jzombie/rust-simd-r-drive/releases/tag/v0.18.0-alpha">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="dashboard/charts/cards/jzombie-rust-simd-r-drive-dark-c5f1eed3.svg">
      <source media="(prefers-color-scheme: light)" srcset="dashboard/charts/cards/jzombie-rust-simd-r-drive-light-90b31439.svg">
      <img alt="rust-simd-r-drive v0.18.0-alpha — 5/5 platform legs; download from the release" src="dashboard/charts/cards/jzombie-rust-simd-r-drive-light-90b31439.svg" width="400">
    </picture>
  </a>
  <a href="https://github.com/jzombie/term-wm/releases/tag/v0.10.28-alpha">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="dashboard/charts/cards/jzombie-term-wm-dark-f3550c9e.svg">
      <source media="(prefers-color-scheme: light)" srcset="dashboard/charts/cards/jzombie-term-wm-light-47769bfa.svg">
      <img alt="term-wm v0.10.28-alpha — 5/5 platform legs; download from the release" src="dashboard/charts/cards/jzombie-term-wm-light-47769bfa.svg" width="400">
    </picture>
  </a>
  <a href="https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.2.0">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="dashboard/charts/cards/jzombie-lab-qemu-portable-dark-142fe0a9.svg">
      <source media="(prefers-color-scheme: light)" srcset="dashboard/charts/cards/jzombie-lab-qemu-portable-light-d0bfdb6d.svg">
      <img alt="lab-qemu-portable qemu-v11.2.0 — 5/5 platform legs; download from the release" src="dashboard/charts/cards/jzombie-lab-qemu-portable-light-d0bfdb6d.svg" width="400">
    </picture>
  </a>
  <a href="https://github.com/jzombie/windows-headless/releases/tag/v0.4.0-alpha">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="dashboard/charts/cards/jzombie-windows-headless-dark-77745de6.svg">
      <source media="(prefers-color-scheme: light)" srcset="dashboard/charts/cards/jzombie-windows-headless-light-d22b2178.svg">
      <img alt="windows-headless v0.4.0-alpha — 5/5 platform legs; download from the release" src="dashboard/charts/cards/jzombie-windows-headless-light-d22b2178.svg" width="400">
    </picture>
  </a>
  <a href="https://github.com/jzombie/rust-oxdock/releases/tag/v0.62.0-alpha">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="dashboard/charts/cards/jzombie-rust-oxdock-dark-4353e422.svg">
      <source media="(prefers-color-scheme: light)" srcset="dashboard/charts/cards/jzombie-rust-oxdock-light-66a4b201.svg">
      <img alt="rust-oxdock v0.62.0-alpha — 5/5 platform legs; download from the release" src="dashboard/charts/cards/jzombie-rust-oxdock-light-66a4b201.svg" width="400">
    </picture>
  </a>
  <a href="https://github.com/jzombie/rust-schema-seal/releases/tag/v0.5.0">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="dashboard/charts/cards/jzombie-rust-schema-seal-dark-6782a06f.svg">
      <source media="(prefers-color-scheme: light)" srcset="dashboard/charts/cards/jzombie-rust-schema-seal-light-7ad34d4e.svg">
      <img alt="rust-schema-seal v0.5.0 — 5/5 platform legs; download from the release" src="dashboard/charts/cards/jzombie-rust-schema-seal-light-7ad34d4e.svg" width="400">
    </picture>
  </a>
</p>

### Latest releases

- **[lab-qemu-portable](https://github.com/jzombie/lab-qemu-portable)**: Extract-and-run QEMU + wimlib (WHPX/KVM/HVF, no installer, headless-ready) plus virtio-win drivers.
  - [qemu-v11.2.0](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.2.0) · 2027-01-01 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/lab-qemu-portable/releases) · [atom](https://github.com/jzombie/lab-qemu-portable/releases.atom)
  - also ships: [wimlib-v1.14.5-67](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-67) · [drivers-20261228](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228)

  <details>
  <summary><code>lab-qemu-portable</code> <code>qemu-v11.2.0</code> — install &amp; verify</summary>

  No install guide ships with this release — the archives are on its [release page](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.2.0).

  Verify downloads against the checksums file attached to the release.

  </details>

- **[windows-headless](https://github.com/jzombie/windows-headless)**: A real Windows 11 command line on Apple Silicon or Linux: unattended install from a Windows 11 ISO, then scriptable over SSH.
  - [v0.4.0-alpha](https://github.com/jzombie/windows-headless/releases/tag/v0.4.0-alpha) · 2027-01-01 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/windows-headless/releases) · [atom](https://github.com/jzombie/windows-headless/releases.atom)

  <details>
  <summary><code>windows-headless</code> <code>v0.4.0-alpha</code> — install &amp; verify</summary>

  #### Install windows-headless v0.4.0-alpha

  Supported platforms: Linux (x86_64), Linux (ARM64), macOS (ARM64), Windows (x86_64), and Windows (ARM64).

  ##### Linux and macOS

  ```sh
  curl -fsSL https://github.com/jzombie/windows-headless/releases/download/v0.4.0-alpha/install.sh | bash
  ```

  ##### Windows

  ```sh
  powershell -c "(irm https://github.com/jzombie/windows-headless/releases/download/v0.4.0-alpha/install.ps1) | iex"
  ```

  ##### Cargo

  ```sh
  cargo install --locked windows-headless@0.4.0-alpha
  ```

  Verify downloads against the checksums file attached to the release.

  </details>

- **[rust-docker-embed](https://github.com/jzombie/rust-docker-embed)**: Embed what Docker builds in your Cargo toolchain: build a Dockerfile at compile time, connect its output to embedded services, and ditch Docker at runtime.
  - [v0.2.1-alpha](https://github.com/jzombie/rust-docker-embed/releases/tag/v0.2.1-alpha) · 2026-12-29 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/rust-docker-embed/releases) · [atom](https://github.com/jzombie/rust-docker-embed/releases.atom)
  - also ships: [docker-embed-chat-example](https://github.com/jzombie/rust-docker-embed/releases/tag/v0.2.1-alpha) · [docker-embed-minimal-example](https://github.com/jzombie/rust-docker-embed/releases/tag/v0.2.1-alpha) · [docker-embed-python-example](https://github.com/jzombie/rust-docker-embed/releases/tag/v0.2.1-alpha) · + 1 more

  <details>
  <summary><code>rust-docker-embed</code> <code>v0.2.1-alpha</code> — install &amp; verify</summary>

  #### Install `docker-embed` v0.2.1-alpha (4 other binaries also available)

  Supported platforms: Linux (x86_64), Linux (ARM64), macOS (ARM64), Windows (x86_64), and Windows (ARM64).

  ##### Linux and macOS

  `docker-embed`:

  ```sh
  curl -fsSL https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.sh | bash
  ```

  <details>
  <summary>Also available (4)</summary>

  `docker-embed-chat-example`:

  ```sh
  (export OXDOCK_PRODUCT=docker-embed-chat-example; curl -fsSL https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.sh | bash)
  ```

  `docker-embed-minimal-example`:

  ```sh
  (export OXDOCK_PRODUCT=docker-embed-minimal-example; curl -fsSL https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.sh | bash)
  ```

  `docker-embed-python-example`:

  ```sh
  (export OXDOCK_PRODUCT=docker-embed-python-example; curl -fsSL https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.sh | bash)
  ```

  `docker-embed-vite-react-example`:

  ```sh
  (export OXDOCK_PRODUCT=docker-embed-vite-react-example; curl -fsSL https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.sh | bash)
  ```

  </details>

  ##### Windows

  `docker-embed`:

  ```sh
  powershell -c "(irm https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.ps1) | iex"
  ```

  <details>
  <summary>Also available (4)</summary>

  `docker-embed-chat-example`:

  ```sh
  powershell -c "Set-Item Env:OXDOCK_PRODUCT docker-embed-chat-example; (irm https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.ps1) | iex"
  ```

  `docker-embed-minimal-example`:

  ```sh
  powershell -c "Set-Item Env:OXDOCK_PRODUCT docker-embed-minimal-example; (irm https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.ps1) | iex"
  ```

  `docker-embed-python-example`:

  ```sh
  powershell -c "Set-Item Env:OXDOCK_PRODUCT docker-embed-python-example; (irm https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.ps1) | iex"
  ```

  `docker-embed-vite-react-example`:

  ```sh
  powershell -c "Set-Item Env:OXDOCK_PRODUCT docker-embed-vite-react-example; (irm https://github.com/jzombie/rust-docker-embed/releases/download/v0.2.1-alpha/install.ps1) | iex"
  ```

  </details>

  ##### Cargo

  ```sh
  cargo install --locked docker-embed@0.2.1-alpha
  cargo install --locked docker-embed-chat-example@0.2.1-alpha
  cargo install --locked docker-embed-minimal-example@0.2.1-alpha
  cargo install --locked docker-embed-vite-react-example@0.2.1-alpha
  ```

  Verify downloads against the checksums file attached to the release.

  </details>

- **[rust-oxdock](https://github.com/jzombie/rust-oxdock)**: An experimental DSL used for building embeddable artifacts and orchestrating pipelines.
  - [v0.62.0-alpha](https://github.com/jzombie/rust-oxdock/releases/tag/v0.62.0-alpha) · 2026-12-29 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/rust-oxdock/releases) · [atom](https://github.com/jzombie/rust-oxdock/releases.atom)
  - also ships: [oxdock-render](https://github.com/jzombie/rust-oxdock/releases/tag/v0.62.0-alpha)

  <details>
  <summary><code>rust-oxdock</code> <code>v0.62.0-alpha</code> — install &amp; verify</summary>

  #### Install `oxdock` v0.62.0-alpha (`oxdock-render` also available)

  Supported platforms: Linux (x86_64), Linux (ARM64), macOS (ARM64), Windows (x86_64), and Windows (ARM64).

  ##### Linux and macOS

  `oxdock`:

  ```sh
  curl -fsSL https://github.com/jzombie/rust-oxdock/releases/download/v0.62.0-alpha/install.sh | bash
  ```

  `oxdock-render`:

  ```sh
  (export OXDOCK_PRODUCT=oxdock-render; curl -fsSL https://github.com/jzombie/rust-oxdock/releases/download/v0.62.0-alpha/install.sh | bash)
  ```

  ##### Windows

  `oxdock`:

  ```sh
  powershell -c "(irm https://github.com/jzombie/rust-oxdock/releases/download/v0.62.0-alpha/install.ps1) | iex"
  ```

  `oxdock-render`:

  ```sh
  powershell -c "Set-Item Env:OXDOCK_PRODUCT oxdock-render; (irm https://github.com/jzombie/rust-oxdock/releases/download/v0.62.0-alpha/install.ps1) | iex"
  ```

  ##### Cargo

  ```sh
  cargo install --locked oxdock@0.62.0-alpha
  cargo install --locked oxdock-render@0.62.0-alpha
  ```

  Verify downloads against the checksums file attached to the release.

  </details>

- **[rust-schema-seal](https://github.com/jzombie/rust-schema-seal)**: Versioned data schemas with compatibility diffing, JSON validation, and optional signing.
  - [v0.5.0](https://github.com/jzombie/rust-schema-seal/releases/tag/v0.5.0) · 2026-12-25 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/rust-schema-seal/releases) · [atom](https://github.com/jzombie/rust-schema-seal/releases.atom)

  <details>
  <summary><code>rust-schema-seal</code> <code>v0.5.0</code> — install &amp; verify</summary>

  #### Install schema-seal v0.5.0

  Supported platforms: Linux (x86_64), Linux (ARM64), macOS (ARM64), Windows (x86_64), and Windows (ARM64).

  ##### Linux and macOS

  ```sh
  curl -fsSL https://github.com/jzombie/rust-schema-seal/releases/download/v0.5.0/install.sh | bash
  ```

  ##### Windows

  ```sh
  powershell -c "(irm https://github.com/jzombie/rust-schema-seal/releases/download/v0.5.0/install.ps1) | iex"
  ```

  ##### Cargo

  ```sh
  cargo install --locked schema-seal@0.5.0
  ```

  Verify downloads against the checksums file attached to the release.

  </details>

- **[rust-simd-r-drive](https://github.com/jzombie/rust-simd-r-drive)**: Zero-copy access, schema-less, append-only, SIMD-optimized binary storage engine for Rust.
  - [v0.18.0-alpha](https://github.com/jzombie/rust-simd-r-drive/releases/tag/v0.18.0-alpha) · 2026-12-24 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/rust-simd-r-drive/releases) · [atom](https://github.com/jzombie/rust-simd-r-drive/releases.atom)

  <details>
  <summary><code>rust-simd-r-drive</code> <code>v0.18.0-alpha</code> — install &amp; verify</summary>

  #### Install simd-r-drive v0.18.0-alpha

  Supported platforms: Linux (x86_64), Linux (ARM64), macOS (ARM64), Windows (x86_64), and Windows (ARM64).

  ##### Linux and macOS

  ```sh
  curl -fsSL https://github.com/jzombie/rust-simd-r-drive/releases/download/v0.18.0-alpha/install.sh | bash
  ```

  ##### Windows

  ```sh
  powershell -c "(irm https://github.com/jzombie/rust-simd-r-drive/releases/download/v0.18.0-alpha/install.ps1) | iex"
  ```

  ##### Cargo

  ```sh
  cargo install --locked simd-r-drive@0.18.0-alpha
  ```

  Verify downloads against the checksums file attached to the release.

  </details>

- **[term-wm](https://github.com/jzombie/term-wm)**: Spatial Terminal Desktop Environment for Remote Workspaces
  - [v0.10.28-alpha](https://github.com/jzombie/term-wm/releases/tag/v0.10.28-alpha) · 2026-12-24 · platforms: <img src="dashboard/indicators/os-linux.svg" width="14" align="absmiddle" alt="Linux"> Linux x64/ARM64 · <img src="dashboard/indicators/os-macos.svg" width="14" align="absmiddle" alt="macOS"> macOS ARM64 · <img src="dashboard/indicators/os-windows.svg" width="14" align="absmiddle" alt="Windows"> Windows x64/ARM64
  - [all releases](https://github.com/jzombie/term-wm/releases) · [atom](https://github.com/jzombie/term-wm/releases.atom)

  <details>
  <summary><code>term-wm</code> <code>v0.10.28-alpha</code> — install &amp; verify</summary>

  #### Install term-wm v0.10.28-alpha

  Supported platforms: Linux (x86_64), Linux (ARM64), macOS (ARM64), Windows (x86_64), and Windows (ARM64).

  ##### Linux and macOS

  ```sh
  curl -fsSL https://github.com/jzombie/term-wm/releases/download/v0.10.28-alpha/install.sh | bash
  ```

  ##### Windows

  ```sh
  powershell -c "(irm https://github.com/jzombie/term-wm/releases/download/v0.10.28-alpha/install.ps1) | iex"
  ```

  ##### Cargo

  ```sh
  cargo install --locked term-wm@0.10.28-alpha
  ```

  Verify downloads against the checksums file attached to the release.

  </details>

### Foundation crates

- [rust-line-ending](https://github.com/jzombie/rust-line-ending) — A Rust crate to detect, normalize, and convert line endings across platforms.… ([crates.io](https://crates.io/crates/line-ending))
- [rust-muxio](https://github.com/jzombie/rust-muxio) — Rust toolkit for layered stream multiplexing and schemaless RPC communication. ([crates.io](https://crates.io/crates/muxio))
- [rust-cache-manager](https://github.com/jzombie/rust-cache-manager) — Managed caches, with optional eviction, for Rust project artifacts. ([crates.io](https://crates.io/crates/cache-manager))
- [rust-reqwest-drive](https://github.com/jzombie/rust-reqwest-drive) — Middleware for the Rust `reqwest` crate that provides fast, SIMD-accelerated… ([crates.io](https://crates.io/crates/reqwest-drive))
- [rust-embed-bytes](https://github.com/jzombie/rust-embed-bytes) ([crates.io](https://crates.io/crates/embed-bytes))
- [rust-string-auto-indent](https://github.com/jzombie/rust-string-auto-indent) — A Rust utility for automatically normalizing multi-line string indentation… ([crates.io](https://crates.io/crates/string-auto-indent))

## Top languages

[![languages](dashboard/charts/portfolio-graph-languages.svg?v=202701020041)](https://github.com/jzombie?tab=repositories)

<sub>Share of portfolio repos by detected language; repos without one stay out.</sub>

## Selected work

Ordered by load-bearing reuse first: how many portfolio repos depend on a repo, then external pull (stars and forks), then recent activity, with product repos and documented ones nudged up. It’s a ranking of signal, not a tally of volume. Exact counts, layers, and reuse ride the commit data table below.

Each row carries a shape radar: axes clockwise from top (Commits 30d · Issue traffic · Pull requests · Reuse · Stars · Focus), and each vertex is that repo’s percentile among my active repos.

- **[rust-muxio](https://github.com/jzombie/rust-muxio): Rust toolkit for layered stream multiplexing and schemaless RPC communication.** <a href="https://github.com/jzombie/rust-muxio"><img src="dashboard/charts/radar/jzombie-rust-muxio.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 8th percentile, Issue traffic 78th percentile, Pull requests 67th percentile, Reuse 94th percentile, Stars 97th percentile, Focus 58th percentile"></a><br><sub>[crates.io/crates/muxio](https://crates.io/crates/muxio)</sub><br><sub>└ [#rpc-framework](https://github.com/search?q=user%3Ajzombie+topic%3Arpc-framework&type=repositories) [#wasm-rpc](https://github.com/search?q=user%3Ajzombie+topic%3Awasm-rpc&type=repositories) [#websocket-client](https://github.com/search?q=user%3Ajzombie+topic%3Awebsocket-client&type=repositories) [#websocket-server](https://github.com/search?q=user%3Ajzombie+topic%3Awebsocket-server&type=repositories)</sub><br><sub>layer: `foundation` · Rust · Apache-2.0 · size: 458 KB | focus: +1.19 (#8/83)</sub><br><sub>└ reuse: 4 in-graph dependents · 0 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/steady.svg" width="24" align="absmiddle" alt=""> steady · 1 commit in 30d · ★38 · ⑂2 · 9 open issues</sub><br><sub>PRs (20): 17 merged · 1 open · 2 closed · issues (10): 7 open · 3 closed</sub><br><sub>issues/30d: 4 opened · 2 closed · 7 comments · issue heat: 2.38 (#3/8)</sub><br><sub>└ labels: [enhancement ×5](https://github.com/jzombie/rust-muxio/labels/enhancement) · [needs research ×4](https://github.com/jzombie/rust-muxio/labels/needs%20research)</sub><br><sub>CI/30d: 206.9 min · ubuntu-latest 195.6 min · windows-latest 7.2 min · macos-latest 4.1 min · [actions](https://github.com/jzombie/rust-muxio/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3AMakefile&type=code"><img src="dashboard/indicators/lang-makefile.svg" height="20" align="absmiddle" alt="Makefile language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3AShell&type=repositories"><img src="dashboard/indicators/lang-shell.svg" height="20" align="absmiddle" alt="Shell language"></a></sub><br clear="both"><hr>
- **[rust-simd-r-drive](https://github.com/jzombie/rust-simd-r-drive): Zero-copy access, schema-less, append-only, SIMD-optimized binary storage engine for Rust.** <a href="https://github.com/jzombie/rust-simd-r-drive"><img src="dashboard/charts/radar/jzombie-rust-simd-r-drive.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 8th percentile, Issue traffic 67th percentile, Pull requests 67th percentile, Reuse 94th percentile, Stars 86th percentile, Focus 33rd percentile"></a><br><sub>[releases (1)](https://github.com/jzombie/rust-simd-r-drive/releases): [v0.18.0-alpha](https://github.com/jzombie/rust-simd-r-drive/releases/tag/v0.18.0-alpha) · 10 files</sub><br><sub>[crates.io/crates/simd-r-drive](https://crates.io/crates/simd-r-drive)</sub><br><sub>└ [#append-only](https://github.com/search?q=user%3Ajzombie+topic%3Aappend-only&type=repositories) [#binary-storage](https://github.com/search?q=user%3Ajzombie+topic%3Abinary-storage&type=repositories) [#key-value-store](https://github.com/search?q=user%3Ajzombie+topic%3Akey-value-store&type=repositories) [#mmap](https://github.com/search?q=user%3Ajzombie+topic%3Ammap&type=repositories) +5 more</sub><br><sub>layer: `middleware · application` · Rust · Apache-2.0 · size: 517 KB | focus: +0.40 (#13/83)</sub><br><sub>└ reuse: 4 in-graph dependents · 1 in-graph dependency</sub><br><sub><img src="dashboard/indicators/steady.svg" width="24" align="absmiddle" alt=""> steady · 1 commit in 30d · ★13 · ⑂0 · 9 open issues</sub><br><sub>PRs (20): 14 merged · 4 open · 2 closed · issues (9): 5 open · 4 closed</sub><br><sub>issues/30d: 2 opened · 2 closed · 2 comments · issue heat: 0.67 (#6/8)</sub><br><sub>└ labels: [needs research ×3](https://github.com/jzombie/rust-simd-r-drive/labels/needs%20research) · [enhancement ×2](https://github.com/jzombie/rust-simd-r-drive/labels/enhancement)</sub><br><sub>CI/30d: 457.4 min · macos-latest 378.6 min · ubuntu-latest 46.1 min · windows-latest 32.7 min · [actions](https://github.com/jzombie/rust-simd-r-drive/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3APython&type=repositories"><img src="dashboard/indicators/lang-python.svg" height="20" align="absmiddle" alt="Python language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3AShell&type=repositories"><img src="dashboard/indicators/lang-shell.svg" height="20" align="absmiddle" alt="Shell language"></a></sub><br clear="both"><hr>
- **[rust-oxdock](https://github.com/jzombie/rust-oxdock): An experimental DSL used for building embeddable artifacts and orchestrating pipelines.** <a href="https://github.com/jzombie/rust-oxdock"><img src="dashboard/charts/radar/jzombie-rust-oxdock.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 92nd percentile, Issue traffic 97th percentile, Pull requests 67th percentile, Reuse 78th percentile, Stars 50th percentile, Focus 81st percentile"></a><br><sub>[releases (53)](https://github.com/jzombie/rust-oxdock/releases): [v0.62.0-alpha](https://github.com/jzombie/rust-oxdock/releases/tag/v0.62.0-alpha) · 16 files</sub><br><sub>[crates.io/crates/oxdock](https://crates.io/crates/oxdock)</sub><br><sub>└ [#build-tools](https://github.com/search?q=user%3Ajzombie+topic%3Abuild-tools&type=repositories) [#containerless-build](https://github.com/search?q=user%3Ajzombie+topic%3Acontainerless-build&type=repositories) [#dockerfile-syntax](https://github.com/search?q=user%3Ajzombie+topic%3Adockerfile-syntax&type=repositories) [#dsl](https://github.com/search?q=user%3Ajzombie+topic%3Adsl&type=repositories) +3 more</sub><br><sub>layer: `middleware · application` · Rust · Apache-2.0 · size: 11.4 MB | focus: +2.17 (#4/83)</sub><br><sub>└ reuse: 3 in-graph dependents · 4 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/heating.svg" width="24" align="absmiddle" alt=""> heating · 97 commits in 30d · ★1 · ⑂0 · 104 open issues</sub><br><sub>PRs (20): 20 merged · 0 open · 0 closed · issues (10): 10 open · 0 closed</sub><br><sub>issues/30d: 36 opened · 30 closed · 4 comments · issue heat: 2.67 (#2/8)</sub><br><sub>└ labels: [enhancement ×7](https://github.com/jzombie/rust-oxdock/labels/enhancement) · [github_actions ×2](https://github.com/jzombie/rust-oxdock/labels/github_actions) · [needs research ×2](https://github.com/jzombie/rust-oxdock/labels/needs%20research) · [bug ×1](https://github.com/jzombie/rust-oxdock/labels/bug)</sub><br><sub>CI/30d: 1426.4 min · windows-latest 419.8 min · ubuntu-latest 359.7 min · macos-latest 292.8 min · windows-11-arm 181.2 min · ubuntu-26.04-arm 172.9 min · [actions](https://github.com/jzombie/rust-oxdock/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3A%22Go%20Template%22&type=repositories"><img src="dashboard/indicators/lang-go-template.svg" height="20" align="absmiddle" alt="Go Template language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3APowerShell&type=code"><img src="dashboard/indicators/lang-powershell.svg" height="20" align="absmiddle" alt="PowerShell language"></a></sub><br clear="both"><hr>
- **[rust-schema-seal](https://github.com/jzombie/rust-schema-seal): Versioned data schemas with compatibility diffing, JSON validation, and optional signing.** <a href="https://github.com/jzombie/rust-schema-seal"><img src="dashboard/charts/radar/jzombie-rust-schema-seal.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 53rd percentile, Issue traffic 78th percentile, Pull requests 31st percentile, Reuse 78th percentile, Stars 22nd percentile, Focus 14th percentile"></a><br><sub>[releases (3)](https://github.com/jzombie/rust-schema-seal/releases): [v0.5.0](https://github.com/jzombie/rust-schema-seal/releases/tag/v0.5.0) · 10 files</sub><br><sub>[crates.io/crates/schema-seal](https://crates.io/crates/schema-seal)</sub><br><sub>└ [#compatibility](https://github.com/search?q=user%3Ajzombie+topic%3Acompatibility&type=repositories) [#cryptography](https://github.com/search?q=user%3Ajzombie+topic%3Acryptography&type=repositories) [#data-structures](https://github.com/search?q=user%3Ajzombie+topic%3Adata-structures&type=repositories) [#development-tools](https://github.com/search?q=user%3Ajzombie+topic%3Adevelopment-tools&type=repositories) +4 more</sub><br><sub>layer: `foundation · application` · Rust · Apache-2.0 · size: 238 KB | focus: +0.25 (#16/83)</sub><br><sub>└ reuse: 3 in-graph dependents · 0 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/cooling.svg" width="24" align="absmiddle" alt=""> cooling · 9 commits in 30d · ★0 · ⑂0 · 7 open issues</sub><br><sub>PRs (15): 13 merged · 2 open · 0 closed · issues (6): 5 open · 1 closed</sub><br><sub>issues/30d: 5 opened · 1 closed · 1 comments · issue heat: 0.67 (#5/8)</sub><br><sub>└ labels: [enhancement ×5](https://github.com/jzombie/rust-schema-seal/labels/enhancement) · [needs research ×2](https://github.com/jzombie/rust-schema-seal/labels/needs%20research)</sub><br><sub>CI/30d: 65.0 min · ubuntu-latest 54.0 min · windows-latest 7.4 min · macos-latest 3.6 min · [actions](https://github.com/jzombie/rust-schema-seal/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3A%22Go%20Template%22&type=repositories"><img src="dashboard/indicators/lang-go-template.svg" height="20" align="absmiddle" alt="Go Template language"></a></sub><br clear="both"><hr>
- **[rust-reqwest-drive](https://github.com/jzombie/rust-reqwest-drive): Middleware for the Rust `reqwest` crate that provides fast, SIMD-accelerated caching, throttling, and backoff control within a single-file container.** <a href="https://github.com/jzombie/rust-reqwest-drive"><img src="dashboard/charts/radar/jzombie-rust-reqwest-drive.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 8th percentile, Issue traffic 42nd percentile, Pull requests 67th percentile, Reuse 78th percentile, Stars 67th percentile, Focus 33rd percentile"></a><br><sub>[crates.io/crates/reqwest-drive](https://crates.io/crates/reqwest-drive)</sub><br><sub>└ [#cache-storage](https://github.com/search?q=user%3Ajzombie+topic%3Acache-storage&type=repositories) [#caching-library](https://github.com/search?q=user%3Ajzombie+topic%3Acaching-library&type=repositories) [#http-cache](https://github.com/search?q=user%3Ajzombie+topic%3Ahttp-cache&type=repositories) [#reqwest-middleware](https://github.com/search?q=user%3Ajzombie+topic%3Areqwest-middleware&type=repositories) +3 more</sub><br><sub>layer: `middleware` · Rust · Apache-2.0 · size: 103 KB | focus: +0.40 (#12/83)</sub><br><sub>└ reuse: 3 in-graph dependents · 3 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/steady.svg" width="24" align="absmiddle" alt=""> steady · 1 commit in 30d · ★3 · ⑂1 · 2 open issues</sub><br><sub>PRs (20): 18 merged · 0 open · 2 closed · issues (3): 2 open · 1 closed</sub><br><sub>issues/30d: 1 opened · 0 closed · 0 comments</sub><br><sub>CI/30d: 52.7 min · ubuntu-latest 29.8 min · windows-latest 16.0 min · macos-latest 6.9 min · [actions](https://github.com/jzombie/rust-reqwest-drive/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a></sub><br clear="both"><hr>
- **[term-wm](https://github.com/jzombie/term-wm): Spatial Terminal Desktop Environment for Remote Workspaces** <a href="https://github.com/jzombie/term-wm"><img src="dashboard/charts/radar/jzombie-term-wm.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 86th percentile, Issue traffic 92nd percentile, Pull requests 67th percentile, Reuse 61st percentile, Stars 81st percentile, Focus 75th percentile"></a><br><sub>[releases (8)](https://github.com/jzombie/term-wm/releases): [v0.10.28-alpha](https://github.com/jzombie/term-wm/releases/tag/v0.10.28-alpha) · 10 files</sub><br><sub>[crates.io/crates/term-wm](https://crates.io/crates/term-wm)</sub><br><sub>└ [#gui](https://github.com/search?q=user%3Ajzombie+topic%3Agui&type=repositories) [#spatial-desktop](https://github.com/search?q=user%3Ajzombie+topic%3Aspatial-desktop&type=repositories) [#ssh](https://github.com/search?q=user%3Ajzombie+topic%3Assh&type=repositories) [#terminal-ui](https://github.com/search?q=user%3Ajzombie+topic%3Aterminal-ui&type=repositories) +2 more</sub><br><sub>layer: `middleware · application` · Rust · Apache-2.0 · size: 6.2 MB | focus: +2.07 (#5/83)</sub><br><sub>└ reuse: 1 in-graph dependent · 4 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/steady.svg" width="24" align="absmiddle" alt=""> steady · 31 commits in 30d · ★8 · ⑂2 · 82 open issues</sub><br><sub>PRs (20): 13 merged · 7 open · 0 closed · issues (10): 9 open · 1 closed</sub><br><sub>issues/30d: 17 opened · 13 closed · 7 comments · issue heat: 4.10 (#1/8)</sub><br><sub>└ labels: [enhancement ×5](https://github.com/jzombie/term-wm/labels/enhancement) · [needs research ×4](https://github.com/jzombie/term-wm/labels/needs%20research) · [bug ×3](https://github.com/jzombie/term-wm/labels/bug) · [documentation ×1](https://github.com/jzombie/term-wm/labels/documentation)</sub><br><sub>CI/30d: 111.1 min · ubuntu-latest 54.5 min · windows-latest 29.9 min · macos-latest 26.7 min · [actions](https://github.com/jzombie/term-wm/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3AMakefile&type=code"><img src="dashboard/indicators/lang-makefile.svg" height="20" align="absmiddle" alt="Makefile language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3ADockerfile&type=repositories"><img src="dashboard/indicators/lang-dockerfile.svg" height="20" align="absmiddle" alt="Dockerfile language"></a></sub><br clear="both"><hr>
- **[docker-mqtt-mosquitto-cloudflare-tunnel](https://github.com/jzombie/docker-mqtt-mosquitto-cloudflare-tunnel): MQTT Broker via Cloudflare Tunnels, using Docker.** <a href="https://github.com/jzombie/docker-mqtt-mosquitto-cloudflare-tunnel"><img src="dashboard/charts/radar/jzombie-docker-mqtt-mosquitto-cloudflare-tunnel.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 22nd percentile, Issue traffic 14th percentile, Pull requests 67th percentile, Reuse 28th percentile, Stars 92nd percentile, Focus 22nd percentile"></a><br><sub>[docs.docker-mqtt-mosquitto-cloudflare-tunnel.zenosmosis.com](https://docs.docker-mqtt-mosquitto-cloudflare-tunnel.zenosmosis.com/)</sub><br><sub>└ [#cloudflared](https://github.com/search?q=user%3Ajzombie+topic%3Acloudflared&type=repositories) [#docker](https://github.com/search?q=user%3Ajzombie+topic%3Adocker&type=repositories) [#docker-compose](https://github.com/search?q=user%3Ajzombie+topic%3Adocker-compose&type=repositories) [#mosquitto-mqtt-broker](https://github.com/search?q=user%3Ajzombie+topic%3Amosquitto-mqtt-broker&type=repositories) +1 more</sub><br><sub>layer: `isolated` · size: 951 KB | focus: +0.37 (#14/83)</sub><br><sub>└ reuse: 0 in-graph dependents · 0 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/steady.svg" width="24" align="absmiddle" alt=""> steady · 2 commits in 30d · ★31 · ⑂6 · 3 open issues</sub><br><sub>PRs (20): 16 merged · 1 open · 3 closed · issues (8): 2 open · 6 closed</sub><br><sub>issues/30d: 0 opened · 0 closed · 0 comments</sub><br><sub>└ labels: [enhancement ×2](https://github.com/jzombie/docker-mqtt-mosquitto-cloudflare-tunnel/labels/enhancement)</sub><br><sub>CI/30d: 8.1 min · ubuntu-latest 8.1 min · [actions](https://github.com/jzombie/docker-mqtt-mosquitto-cloudflare-tunnel/actions)</sub><br clear="both"><hr>
- **[windows-headless](https://github.com/jzombie/windows-headless): A real Windows 11 command line on Apple Silicon or Linux: unattended install from a Windows 11 ISO, then scriptable over SSH.** <a href="https://github.com/jzombie/windows-headless"><img src="dashboard/charts/radar/jzombie-windows-headless.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 42nd percentile, Issue traffic 86th percentile, Pull requests 67th percentile, Reuse 28th percentile, Stars 67th percentile, Focus 86th percentile"></a><br><sub>[releases (2)](https://github.com/jzombie/windows-headless/releases): [v0.4.0-alpha](https://github.com/jzombie/windows-headless/releases/tag/v0.4.0-alpha) · 10 files</sub><br><sub>[crates.io/crates/windows-headless](https://crates.io/crates/windows-headless)</sub><br><sub>└ [#command-line-utilities](https://github.com/search?q=user%3Ajzombie+topic%3Acommand-line-utilities&type=repositories) [#headless](https://github.com/search?q=user%3Ajzombie+topic%3Aheadless&type=repositories) [#provisioning](https://github.com/search?q=user%3Ajzombie+topic%3Aprovisioning&type=repositories) [#ssh](https://github.com/search?q=user%3Ajzombie+topic%3Assh&type=repositories) +4 more</sub><br><sub>layer: `application` · Rust · Apache-2.0 · size: 5.7 MB | focus: +2.22 (#3/83)</sub><br><sub>└ reuse: 0 in-graph dependents · 2 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/heating.svg" width="24" align="absmiddle" alt=""> heating · 6 commits in 30d · ★3 · ⑂0 · 5 open issues</sub><br><sub>PRs (20): 17 merged · 0 open · 3 closed · issues (7): 5 open · 2 closed</sub><br><sub>issues/30d: 5 opened · 2 closed · 1 comments · issue heat: 0.00 (#8/8)</sub><br><sub>└ labels: [enhancement ×3](https://github.com/jzombie/windows-headless/labels/enhancement) · [bug ×1](https://github.com/jzombie/windows-headless/labels/bug)</sub><br><sub>CI/30d: 53.7 min · ubuntu-latest 29.7 min · windows-latest 10.6 min · windows-11-arm 4.7 min · ubuntu-26.04-arm 4.6 min · macos-latest 4.1 min · [actions](https://github.com/jzombie/windows-headless/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3ARust&type=repositories"><img src="dashboard/indicators/lang-rust.svg" height="20" align="absmiddle" alt="Rust language"></a></sub><br clear="both"><hr>
- **[lab-qemu-portable](https://github.com/jzombie/lab-qemu-portable): Extract-and-run QEMU + wimlib (WHPX/KVM/HVF, no installer, headless-ready) plus virtio-win drivers.** <a href="https://github.com/jzombie/lab-qemu-portable"><img src="dashboard/charts/radar/jzombie-lab-qemu-portable.svg?v=202701020041" width="220" align="right" alt="Radar chart of percentiles among my active repos: Commits 30d 72nd percentile, Issue traffic 58th percentile, Pull requests 25th percentile, Reuse 28th percentile, Stars 75th percentile, Focus 53rd percentile"></a><br><sub>[releases (37)](https://github.com/jzombie/lab-qemu-portable/releases): [qemu-v11.2.0](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.2.0) · [wimlib-v1.14.5-67](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-67) · [drivers-20261228](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228)</sub><br><sub>[#emulation](https://github.com/search?q=user%3Ajzombie+topic%3Aemulation&type=repositories) [#headless](https://github.com/search?q=user%3Ajzombie+topic%3Aheadless&type=repositories) [#hvf](https://github.com/search?q=user%3Ajzombie+topic%3Ahvf&type=repositories) [#kvm](https://github.com/search?q=user%3Ajzombie+topic%3Akvm&type=repositories) +8 more</sub><br><sub>layer: `isolated` · Shell · size: 522 KB | focus: +1.12 (#9/83)</sub><br><sub>└ reuse: 0 in-graph dependents · 0 in-graph dependencies</sub><br><sub><img src="dashboard/indicators/steady.svg" width="24" align="absmiddle" alt=""> steady · 26 commits in 30d · ★6 · ⑂0 · 2 open issues</sub><br><sub>PRs (13): 13 merged · 0 open · 0 closed · issues (3): 2 open · 1 closed</sub><br><sub>issues/30d: 2 opened · 0 closed · 8 comments · issue heat: 0.92 (#4/8)</sub><br><sub>CI/30d: 907.7 min · windows-11-arm 471.7 min · windows-latest 226.1 min · ubuntu-24.04 72.7 min · ubuntu-24.04-arm 72.1 min · macos-15 56.5 min · ubuntu-latest 8.6 min · [actions](https://github.com/jzombie/lab-qemu-portable/actions)</sub><br><sub><a href="https://github.com/search?q=user%3Ajzombie+language%3AShell&type=repositories"><img src="dashboard/indicators/lang-shell.svg" height="20" align="absmiddle" alt="Shell language"></a> <a href="https://github.com/search?q=user%3Ajzombie+language%3APython&type=repositories"><img src="dashboard/indicators/lang-python.svg" height="20" align="absmiddle" alt="Python language"></a></sub><br clear="both">

## Portfolio cluster

Repos are in this chart through interconnectedness: each one builds on, is used by, or documents another repo here.

<sub>Diagram: closeness means the repos work together. Screen readers: the block below uses braille characters for lines and is noisy, so it is hidden; the table below names every repo in text.</sub>

<pre aria-hidden="true">







                               [<a href="https://github.com/jzombie/jzombie-graph">jzombie-graph</a>]    [<a href="https://github.com/jzombie/lab-qemu-portable">lab-qemu-portable</a>]
                                ⣀⠤⠔⠊⠉ ⡇⠈⠢⡀ [<a href="https://github.com/jzombie/rust-schema-seal">schema-seal</a>]  ⡔⠁
                     [<a href="https://github.com/jzombie/rust-reqwest-drive">reqwest-drive</a>] ⢸   ⠈⠢⣀⣀⣀⣀⢸[<a href="https://github.com/jzombie/windows-headless">windows-headless</a>]
           [<a href="https://github.com/jzombie/rust-sec-fetcher">sec-fetcher</a>]⠁⡠⢺[<a href="https://github.com/jzombie/reqwest-middleware">reqwest-middleware</a>]⠑⣍⣩⣭⠝⠛⠙⢅
                  ⢇    ⡠⠊  ⠙⢍⠉⠉⠉⠉⠉⠉⠉[<a href="https://github.com/jzombie/rust-cache-manager">cache-manager</a>]⠑⢄  ⠑⢄
                  ⠘⡄ ⡠⠊      ⣱⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⡠⠊ ⠈⠢⣀⣀⣀⣀⣀⣀⣀⣑⣄⣀⣀⣑⣄
                   ⠸⡀⡪      ⢸[<a href="https://github.com/jzombie/temp-hello-world-autorelease">temp-hello-world-autorelease</a>]⡇
         [<a href="https://github.com/jzombie/rust-llkv">llkv</a>]⡀    ⢣⡪     [<a href="https://github.com/jzombie/rust-triplets">triplets</a>] [<a href="https://github.com/jzombie/rust-oxdock">oxdock</a>]⡩⡩⡩⡩⡩⡩⡩⡩⡩⡩⡩⡩⠋
              [<a href="https://github.com/jzombie/rust-simd-r-drive">simd-r-drive</a>]     ⠣⡀    ⡠⠒⠩⡏⢆
                      ⠈⠑⠢⢄⡀       ⠈⢆⢀⠤⠊  ⡨⡇⠈⢆
                          ⠈⠑⠢⢄⡀   ⣀⠔⠱⡀ ⡠⠊⢀⠇  ⢣
                             [<a href="https://github.com/jzombie/rust-muxio">muxio</a>]⣀⣨⣪  ⢸    ⢣
                                 ⢇ ⡠⠊ ⠈⠙⢍⢹⠒[<a href="https://github.com/jzombie/term-wm">term-wm</a>]⢄⢄⢄
                                 ⠸⣸[<a href="https://github.com/jzombie/rust-line-ending">line-ending</a>]⠱⡀     ⠑⢄
                                  ⢣⠑⢄⢀⠤⠊⠁⢕[<a href="https://github.com/jzombie/term-wm-vt100">term-wm-vt100</a>]⡇
                            [<a href="https://github.com/jzombie/rust-docker-embed">docker-embed</a>]⠉⠉⠑⢄      ⢀⠔⠉⠉⠉
                                              ⠑⢄  ⢀⠔⠁
                                            [<a href="https://github.com/jzombie/rust-argtuner">argtuner</a>]

</pre>
<sub>Repos quiet for over a year are left out unless something current uses them; forks show up only after diverging or being renamed.</sub>

## Developer focus

Developer focus is a heuristic of what's being planned and developed right now. Scores blend recent commit and issue-comment activity against a trailing 30-day baseline, then discount idle months. A signal with no baseline sits out.

It's a relative measure, not a tally of volume: each repo is scored against its own trailing-month pace, so heavy output that is simply normal for that project reads as steady. What climbs is a repo doing more than it usually does; what pulls it back down is having gone quiet.

[![developer focus](dashboard/charts/portfolio-graph-developer-focus.svg?v=202701020041)](https://github.com/jzombie?tab=repositories)

## Commit share

Each slice is a repo's share of every commit pushed in the trailing five days, across my own public repos — a fork only counts once it has diverged. Repos with nothing in that window drop out; the busiest are named and the rest roll into Other.

[![share](dashboard/charts/portfolio-graph-share.svg?v=202701020041)](https://github.com/jzombie?tab=repositories)

[![flame](dashboard/charts/portfolio-graph-flame.svg?v=202701020041)](https://github.com/jzombie?tab=repositories)

## Commit data

Updated 2027-01-02 00:41 UTC — 18 repos, 385 commits in the last 30 days across all branches; a commit on more than one branch counts once.

|  repo                                                                                                     | about                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | ci/30d                                                                                                                                                                                                                                | commits/30d                                 | heat                                                                                         | layer                    | reuse (portfolio)                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| --------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------- | -------------------------------------------------------------------------------------------- | ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [rust-docker-embed](https://github.com/jzombie/rust-docker-embed)<br><sub>★ 0</sub>                       | Embed what Docker builds in your Cargo toolchain: build a Dockerfile at compile… <sub>[#assets](https://github.com/search?q=user%3Ajzombie+topic%3Aassets&type=repositories) [#cargo](https://github.com/search?q=user%3Ajzombie+topic%3Acargo&type=repositories) [#compile-time](https://github.com/search?q=user%3Ajzombie+topic%3Acompile-time&type=repositories) [#development-tools](https://github.com/search?q=user%3Ajzombie+topic%3Adevelopment-tools&type=repositories) +4</sub>                                   | macos-latest 19.4 · ubuntu-latest 212.1 · unlabeled 0.0 · windows-latest 27.3<br><sub>258.8 min · 111 jobs · 10 runs</sub>                                                                                                            | 109<br><sub>deduped across 2 branches</sub> | <div align="center">![heating](dashboard/indicators/heating.svg)<br><sub>heating</sub></div> | application              | <sub>uses</sub><br>[rust-line-ending](https://github.com/jzombie/rust-line-ending), [rust-muxio](https://github.com/jzombie/rust-muxio), [rust-oxdock](https://github.com/jzombie/rust-oxdock)                                                                                                                                                                                                                                                                                         |
| [rust-oxdock](https://github.com/jzombie/rust-oxdock)<br><sub>★ 1</sub>                                   | An experimental DSL used for building embeddable artifacts and orchestrating pi… <sub>[#build-tools](https://github.com/search?q=user%3Ajzombie+topic%3Abuild-tools&type=repositories) [#containerless-build](https://github.com/search?q=user%3Ajzombie+topic%3Acontainerless-build&type=repositories) [#dockerfile-syntax](https://github.com/search?q=user%3Ajzombie+topic%3Adockerfile-syntax&type=repositories) [#dsl](https://github.com/search?q=user%3Ajzombie+topic%3Adsl&type=repositories) +3</sub>               | macos-latest 292.8 · ubuntu-26.04-arm 172.9 · ubuntu-latest 359.7 · windows-11-arm 181.2 · windows-latest 419.8<br><sub>1426.4 min · 277 jobs · 10 runs</sub>                                                                         | 97<br><sub>deduped across 5 branches</sub>  | <div align="center">![heating](dashboard/indicators/heating.svg)<br><sub>heating</sub></div> | middleware · application | <sub>used by</sub><br>[jzombie-graph](https://github.com/jzombie/jzombie-graph), [rust-docker-embed](https://github.com/jzombie/rust-docker-embed), [term-wm](https://github.com/jzombie/term-wm)<br><hr><sub>uses</sub><br>[rust-cache-manager](https://github.com/jzombie/rust-cache-manager), [rust-line-ending](https://github.com/jzombie/rust-line-ending), [rust-muxio](https://github.com/jzombie/rust-muxio), [rust-schema-seal](https://github.com/jzombie/rust-schema-seal) |
| [term-wm](https://github.com/jzombie/term-wm)<br><sub>★ 8</sub>                                           | Spatial Terminal Desktop Environment for Remote Workspaces <sub>[#gui](https://github.com/search?q=user%3Ajzombie+topic%3Agui&type=repositories) [#spatial-desktop](https://github.com/search?q=user%3Ajzombie+topic%3Aspatial-desktop&type=repositories) [#ssh](https://github.com/search?q=user%3Ajzombie+topic%3Assh&type=repositories) [#terminal-ui](https://github.com/search?q=user%3Ajzombie+topic%3Aterminal-ui&type=repositories) +2</sub>                                                                         | macos-latest 26.7 · ubuntu-latest 54.5 · windows-latest 29.9<br><sub>111.1 min · 30 jobs · 10 runs</sub>                                                                                                                              | 31<br><sub>deduped across 12 branches</sub> | <div align="center">![steady](dashboard/indicators/steady.svg)<br><sub>steady</sub></div>    | middleware · application | <sub>used by</sub><br>[rust-argtuner](https://github.com/jzombie/rust-argtuner)<br><hr><sub>uses</sub><br>[rust-line-ending](https://github.com/jzombie/rust-line-ending), [rust-muxio](https://github.com/jzombie/rust-muxio), [rust-oxdock](https://github.com/jzombie/rust-oxdock), [term-wm-vt100](https://github.com/jzombie/term-wm-vt100)                                                                                                                                       |
| [zenosmosis-website](https://github.com/jzombie/zenosmosis-website)<br><sub>★ 0</sub>                     | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | ubuntu-latest 9.8<br><sub>9.8 min · 17 jobs · 10 runs</sub>                                                                                                                                                                           | 30<br><sub>deduped across 4 branches</sub>  | <div align="center">![steady](dashboard/indicators/steady.svg)<br><sub>steady</sub></div>    | isolated                 | —                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| [lab-qemu-portable](https://github.com/jzombie/lab-qemu-portable)<br><sub>★ 6</sub>                       | Extract-and-run QEMU + wimlib (WHPX/KVM/HVF, no installer, headless-ready) plus… <sub>[#emulation](https://github.com/search?q=user%3Ajzombie+topic%3Aemulation&type=repositories) [#headless](https://github.com/search?q=user%3Ajzombie+topic%3Aheadless&type=repositories) [#hvf](https://github.com/search?q=user%3Ajzombie+topic%3Ahvf&type=repositories) [#kvm](https://github.com/search?q=user%3Ajzombie+topic%3Akvm&type=repositories) +8</sub>                                                                     | macos-15 56.5 · ubuntu-24.04 72.7 · ubuntu-24.04-arm 72.1 · ubuntu-latest 8.6 · windows-11-arm 471.7 · windows-latest 226.1<br><sub>907.7 min · 54 jobs · 10 runs</sub>                                                               | 26<br><sub>deduped across 3 branches</sub>  | <div align="center">![steady](dashboard/indicators/steady.svg)<br><sub>steady</sub></div>    | isolated                 | —                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| [temp-hello-world-autorelease](https://github.com/jzombie/temp-hello-world-autorelease)<br><sub>★ 0</sub> | Temporary testing of OxDock autorelease pipeline.                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | macos-26-intel 2.8 · macos-latest 45.0 · ubuntu-24.04 1.4 · ubuntu-24.04-arm 1.6 · ubuntu-26.04-arm 11.7 · ubuntu-latest 69.5 · unlabeled 0.0 · windows-11-arm 25.7 · windows-latest 27.3<br><sub>185.0 min · 85 jobs · 10 runs</sub> | 26<br><sub>single branch</sub>              | <div align="center">![steady](dashboard/indicators/steady.svg)<br><sub>steady</sub></div>    | application · isolated   | —                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| [zenosmosis-blog](https://github.com/jzombie/zenosmosis-blog)<br><sub>★ 0</sub>                           | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | ubuntu-latest 17.6<br><sub>17.6 min · 25 jobs · 10 runs</sub>                                                                                                                                                                         | 19<br><sub>single branch</sub>              | <div align="center">![heating](dashboard/indicators/heating.svg)<br><sub>heating</sub></div> | isolated                 | —                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| [jzombie-graph](https://github.com/jzombie/jzombie-graph)<br><sub>★ 0</sub>                               | Nightly map of my GitHub portfolio: real dependency edges plus a self-normalize… <sub>[#automation](https://github.com/search?q=user%3Ajzombie+topic%3Aautomation&type=repositories) [#command-line](https://github.com/search?q=user%3Ajzombie+topic%3Acommand-line&type=repositories) [#data-visualization](https://github.com/search?q=user%3Ajzombie+topic%3Adata-visualization&type=repositories) [#dependency-graph](https://github.com/search?q=user%3Ajzombie+topic%3Adependency-graph&type=repositories) +8</sub>   | ubuntu-latest 73.0<br><sub>73.0 min · 15 jobs · 10 runs</sub>                                                                                                                                                                         | 11<br><sub>deduped across 3 branches</sub>  | <div align="center">![heating](dashboard/indicators/heating.svg)<br><sub>heating</sub></div> | application              | <sub>uses</sub><br>[reqwest-middleware](https://github.com/jzombie/reqwest-middleware), [rust-oxdock](https://github.com/jzombie/rust-oxdock), [rust-reqwest-drive](https://github.com/jzombie/rust-reqwest-drive), [rust-schema-seal](https://github.com/jzombie/rust-schema-seal)                                                                                                                                                                                                    |
| [rust-schema-seal](https://github.com/jzombie/rust-schema-seal)<br><sub>★ 0</sub>                         | Versioned data schemas with compatibility diffing, JSON validation, and optiona… <sub>[#compatibility](https://github.com/search?q=user%3Ajzombie+topic%3Acompatibility&type=repositories) [#cryptography](https://github.com/search?q=user%3Ajzombie+topic%3Acryptography&type=repositories) [#data-structures](https://github.com/search?q=user%3Ajzombie+topic%3Adata-structures&type=repositories) [#development-tools](https://github.com/search?q=user%3Ajzombie+topic%3Adevelopment-tools&type=repositories) +4</sub> | macos-latest 3.6 · ubuntu-latest 54.0 · windows-latest 7.4<br><sub>65.0 min · 31 jobs · 10 runs</sub>                                                                                                                                 | 9<br><sub>deduped across 3 branches</sub>   | <div align="center">![cooling](dashboard/indicators/cooling.svg)<br><sub>cooling</sub></div> | foundation · application | <sub>used by</sub><br>[jzombie-graph](https://github.com/jzombie/jzombie-graph), [rust-oxdock](https://github.com/jzombie/rust-oxdock), [windows-headless](https://github.com/jzombie/windows-headless)                                                                                                                                                                                                                                                                                |
| [StoreString](https://github.com/jzombie/StoreString)<br><sub>★ 0</sub>                                   | Cross-language, sandbox-safe Smalltalk-80 #storeString wire and streaming chunk… <sub>[#file-format](https://github.com/search?q=user%3Ajzombie+topic%3Afile-format&type=repositories) [#parser](https://github.com/search?q=user%3Ajzombie+topic%3Aparser&type=repositories) [#serialization](https://github.com/search?q=user%3Ajzombie+topic%3Aserialization&type=repositories) [#smalltalk](https://github.com/search?q=user%3Ajzombie+topic%3Asmalltalk&type=repositories) +1</sub>                                     | ubuntu-latest 2.1<br><sub>2.1 min · 11 jobs · 3 runs</sub>                                                                                                                                                                            | 7<br><sub>deduped across 2 branches</sub>   | <div align="center">![heating](dashboard/indicators/heating.svg)<br><sub>heating</sub></div> | isolated                 | —                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |

<!-- +8 more below top-10 (20 commits/30d combined): windows-headless, rust-sec-fetcher, term-wm-vt100, docker-mqtt-mosquitto-cloudflare-tunnel, reqwest-middleware, rust-muxio, rust-reqwest-drive, rust-simd-r-drive -->

<sub>Charts rendered with [OxDock](https://github.com/jzombie/rust-oxdock); data generated by [jzombie-graph](https://github.com/jzombie/jzombie-graph) · updated 2027-01-02T00:41Z.</sub>
