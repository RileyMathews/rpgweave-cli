# RPG Weave CLI

A proof of concept for editing RPG Weave worlds from the terminal. Worlds are the entity type currently exposed by the API.

## Run locally

Install [mise](https://mise.jdx.dev/) and ensure `fzf` is on your `PATH`. With the RPG Weave test server running on port 8000:

```sh
mise trust
mise install
export RPGWEAVE_API_KEY='your-local-api-key' # if it isn't already set
export EDITOR='nvim'                       # or, for example, 'code --wait'
mise exec -- cargo run
```

To install the `rpgw` executable, run `mise exec -- cargo install --locked --path .`.

Use `RPGWEAVE_API_URL` to override the default `http://localhost:8000`.

Pick a world with `fzf` and edit the downloaded Markdown file. Keep the original `id` in the YAML frontmatter. Save and close your editor to push changes. An unchanged file is skipped, and pressing Esc in `fzf` cancels the selection.

If the editor fails or the upload is rejected, the CLI prints the path to the local draft. When a newer version exists on the server, rerun the CLI and merge your changes into the fresh download.
