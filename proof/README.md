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

### Foundation

Repos in this portfolio that other repos depend on. These are the projects underneath the releases above, linked to crates.io where published there.

- [rust-line-ending](https://github.com/jzombie/rust-line-ending) — A Rust crate to detect, normalize, and convert line endings across platforms.… ([crates.io](https://crates.io/crates/line-ending))
- [rust-muxio](https://github.com/jzombie/rust-muxio) — Rust toolkit for layered stream multiplexing and schemaless RPC communication. ([crates.io](https://crates.io/crates/muxio))
- [rust-cache-manager](https://github.com/jzombie/rust-cache-manager) — Managed caches, with optional eviction, for Rust project artifacts. ([crates.io](https://crates.io/crates/cache-manager))
- [rust-reqwest-drive](https://github.com/jzombie/rust-reqwest-drive) — Middleware for the Rust `reqwest` crate that provides fast, SIMD-accelerated… ([crates.io](https://crates.io/crates/reqwest-drive))
- [rust-embed-bytes](https://github.com/jzombie/rust-embed-bytes) ([crates.io](https://crates.io/crates/embed-bytes))
- [rust-string-auto-indent](https://github.com/jzombie/rust-string-auto-indent) — A Rust utility for automatically normalizing multi-line string indentation… ([crates.io](https://crates.io/crates/string-auto-indent))

## Top languages

[![languages](dashboard/charts/portfolio-graph-languages.svg?v=202701020041)](https://github.com/jzombie?tab=repositories)

<sub>Share of portfolio repos by detected language; repos without one stay out.</sub>

<sub>Charts rendered with [OxDock](https://github.com/jzombie/rust-oxdock); data generated by [jzombie-graph](https://github.com/jzombie/jzombie-graph) · updated 2027-01-02T00:41Z.</sub>
