# RPG Weave CLI

A proof of concept for editing RPG Weave entities from the terminal. It supports worlds, adventures, events, factions, locations, NPCs, species, notes, calendars, months, and weekdays.

## Run locally

Install [mise](https://mise.jdx.dev/) and ensure `fzf` is on your `PATH`. With the RPG Weave test server running on port 8000:

```sh
mise trust
mise install
export RPGWEAVE_API_KEY='your-local-api-key' # if it isn't already set
export EDITOR='nvim'                       # or, for example, 'code --wait'
RPGWEAVE_API_URL=http://localhost:8000 mise exec -- cargo run
```

To install the `rpgw` executable, run `mise exec -- cargo install --locked --path .`.

The default API URL is `https://rpgweave.com`. Set `RPGWEAVE_API_URL` to use a different server.

Pick an entity with `fzf`. You can search the list by entity name, type, or world name. Edit the downloaded Markdown file and keep the original IDs in the YAML frontmatter. Save and close your editor to push changes. An unchanged file is skipped, and pressing Esc in `fzf` cancels the selection.

If the editor fails or the upload is rejected, the CLI prints the path to the local draft. When a newer version exists on the server, rerun the CLI and merge your changes into the fresh download.
