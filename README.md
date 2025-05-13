# Lazyshortcut [WIP]

Lazyshortcut is a TUI for interacting with the shortcut project management software. It's inspired by [lazygit](https://github.com/jesseduffield/lazygit).
For now this is just scratching my own itch. The shortcut api client itself is generated with the openapi-generator cli and has some patches on top since some structs were not correctly deserialized.

The TUI itself is built with ratatui and right now I just wanted something working so half of it is LLM generated and I haven't really cleaned it up.

## Features

- Built in rust with [ratatui](https://github.com/ratatui-org/ratatui)
- Easily manage your work from the keyboard without leaving the terminal!
- Vim key bindings

## Development

## API Client Generation

This project uses [OpenAPI Generator](https://github.com/OpenAPITools/openapi-generator) to generate a Rust client for the [Shortcut API](https://developer.shortcut.com/api/rest/v3).

### Prerequisites

1. Install Nix using [Determinate Systems Nix Installer](https://github.com/DeterminateSystems/nix-installer) and enable flakes
2. Install [direnv](https://direnv.net/) (optional but recommended)

### Setup

1. Clone the repository
2. Enter the development environment:

   ```bash
   nix develop
   # or if using direnv
   direnv allow
   ```

3. Generate the API client:

   ```bash
   just generate-api
   ```

