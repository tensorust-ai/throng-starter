# throng starter (Codespaces and Gitpod)

A ready workspace for [throng](https://github.com/Mattbusel/throng), the Rust swarm of AI coding agents that only hands back changes that passed your real build and tests.

[![Open in GitHub Codespaces](https://github.com/codespaces/badge.svg)](https://codespaces.new/tensorust-ai/throng-starter)
[![Open in Gitpod](https://gitpod.io/button/open-in-gitpod.svg)](https://gitpod.io/#https://github.com/tensorust-ai/throng-starter)

On create, the workspace installs throng (Dev Container Feature `ghcr.io/mattbusel/devcontainer-features/throng:1`) and runs `throng check`: a verified build and test run of this crate, no model or key needed.

Then give the swarm the task in `TASK.md`:

```sh
throng doctor                                   # which model providers it found
throng run --goal "$(cat TASK.md)" --agents 3   # agents race; only a change that passes cargo test comes back
```

Models: set `ANTHROPIC_API_KEY` or `CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`) as a Codespaces secret, run `claude` and sign in, or use `OPENAI_API_KEY` or Ollama.

Use this repo as a template ("Use this template") to start your own project with throng set up.

License: MIT
