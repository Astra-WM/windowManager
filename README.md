# windowManager
replaces Astra-Window-Manager repository
!!! THIS PART WAS JUST A WARNNG ITS GONNA BE REMOVED N A WHILE !!!

# ✨ Astra-WM

**A modern, lightweight desktop shell for Hyprland, built with Rust and Material Design 3.**

Astra-WM is an experimental desktop shell project focused on bringing a clean, modern and intuitive desktop experience to Linux.

Built with Rust and [Iced](https://github.com/iced-rs/iced), Astra aims to provide a beautiful interface inspired by Google's Material Design 3 (M3), while working alongside the [Hyprland](https://hypr.land/) Wayland compositor.

> 🚧 **Status: In Development**
>
> Astra-WM is currently under active development. Features, appearance and functionality are subject to change.

---

## 🌌 Overview

Astra-WM aims to provide a modern desktop experience without sacrificing performance, flexibility or simplicity.

Designed with a focus on aesthetics and usability, Astra combines the flexibility of the Linux desktop ecosystem with the visual language of Material Design 3.

The project is written in Rust, making use of the Iced GUI framework to build its interface.

## ✨ Goals

- **Material Design 3:** A modern and consistent visual design.
- **Lightweight:** Keep resource usage and unnecessary complexity low.
- **Rust-powered:** Take advantage of Rust's performance and memory safety.
- **Hyprland integration:** Designed to work alongside the Hyprland compositor.
- **Modern interface:** Build a clean, intuitive and cohesive desktop experience.
- **Open source:** Encourage experimentation, contributions and community development.

## 🛠️ Technology

Astra-WM currently uses:

| Technology | Purpose |
|---|---|
| [Rust](https://www.rust-lang.org/) | Primary programming language |
| [Iced](https://github.com/iced-rs/iced) | GUI framework |
| [Tokio](https://tokio.rs/) | Asynchronous runtime utilities |
| [Serde](https://serde.rs/) | Serialization and deserialization |
| [Chrono](https://github.com/chronotope/chrono) | Date and time handling |
| [Hyprland](https://hypr.land/) | Wayland compositor environment |

## 📋 Requirements

The project is intended for Linux systems running Hyprland.

You will need:

- A Linux distribution.
- Hyprland.
- Rust and Cargo.
- A working Wayland environment.
- System dependencies required by Iced.

For Rust installation instructions, visit:

https://www.rust-lang.org/tools/install

## 🚀 Getting Started

### 1. Clone the repository

```bash
git clone https://github.com/Astra-WM/windowManager.git
```

### 2. Enter the project directory

```bash
cd windowManager
```

### 3. Build the project

```bash
cargo build
```

### 4. Run Astra-WM

```bash
cargo run
```

For an optimized release build:

```bash
cargo build --release
```

> Note: Build and runtime requirements may change as development progresses.

## 📁 Project Structure

```text
windowManager/
├── src/
│   └── ...
├── Cargo.toml
├── LICENSE
└── README.md
```

## 🗺️ Roadmap

Astra-WM is still evolving. The following are project goals rather than promises of implemented functionality.

- [ ] Establish the core desktop shell.
- [ ] Develop a consistent Material Design 3 interface.
- [ ] Improve integration with Hyprland.
- [ ] Implement configurable desktop components.
- [ ] Introduce theming and customization.
- [ ] Improve performance and resource efficiency.
- [ ] Expand documentation.

## 🤝 Contributing

Contributions, suggestions and feedback are welcome!

If you would like to contribute:

1. Fork the repository.
2. Create a new branch for your changes.
3. Make your changes and test them.
4. Commit your changes with a descriptive message.
5. Open a pull request.

For larger changes, consider opening an issue first to discuss your ideas.

## 🐛 Issues & Suggestions

Found a bug or have an idea for a new feature?

Please open an issue:

[**Astra-WM Issues**](https://github.com/Astra-WM/windowManager/issues)

## 📜 License

Astra-WM is distributed under the **MIT License**.

See [LICENSE](LICENSE) for more information.

---

<div align="center">

**Astra-WM**

*Bringing a modern desktop experience to Linux.*

Made with ❤️ and Rust.

</div>
