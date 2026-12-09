# RPG Weave CLI

A proof of concept for editing RPG Weave Markdown from the terminal. It supports descriptions for worlds, adventures, events, factions, locations, NPCs, and species, as well as note content.

## Install

Have a valid rust toolchain installed on your sytem then install the `fzf` command via your preferred method.

Once that is done you can run

```sh
cargo install --locked --path .
```

To install the package locally on your system.

This is the only installation method for now. Once the project is more fleshed out I will investigate packaging in popular repositories if desired.

## Run locally

With the RPG Weave test server running on port 8000:

```sh
export RPGWEAVE_API_KEY='your-local-api-key' # if it isn't already set
export RPGWEAVE_API_URL='http://localhost:8000'
export EDITOR="<nvim/code/emacs/etc...>" # optional if you want to override whatever editor is set by default.
cargo run
```

