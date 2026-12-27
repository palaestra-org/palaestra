<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/palaestra-org/.github/main/profile/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/palaestra-org/.github/main/profile/logo-light.svg" alt="Palaestra logo" width="140">
  </picture>
</p>

<h1 align="center">Palaestra</h1>

<p align="center">
  An open-source dedicated server for T6, written in Rust.
</p>

---

## Status

The project is at a **very early stage**. There is nothing to download or run yet.

## Layout

This is a monorepo. It will hold:

| Directory    | Content                                          |
|--------------|--------------------------------------------------|
| `server/`    | the dedicated server, written in Rust            |
| `api/`       | the management API                               |
| `webapp/`    | the web interface                                |
| `contracts/` | the contracts between the server and the API     |
| `docs/`      | specifications, architecture and project docs    |
| `docker/`    | container images and Compose files               |

## Contributing

Development follows a trunk-based workflow: short-lived branches, small pull
requests squash-merged into `main`, releases tagged from `main`. See
[CONTRIBUTING.md](https://github.com/palaestra-org/.github/blob/main/CONTRIBUTING.md).
**Never contribute game files**: the project contains no third-party game content.

The server needs Rust, installed with [rustup](https://rustup.rs), and a C
compiler such as GCC on Linux. Run its tests with `cargo test` in `server/`. They
need no game file and no other service.

The maintainers plan with the BMad Method, which is why the repository holds its
files. We recommend its quick flow (`bmad-build`) for anything beyond a small
fix: it plans, builds, reviews and checks the change. It is not required. With or
without it, fill in the pull request template: it is the record of your change.

To report a security issue, see [SECURITY.md](https://github.com/palaestra-org/.github/blob/main/SECURITY.md).

## License

Palaestra is licensed under the [GNU Affero General Public License v3.0](LICENSE).

## Disclaimer

Palaestra is an independent community project. It is **not affiliated with,
endorsed by, or sponsored by Activision Publishing, Inc.**, any of its
subsidiaries or licensors, or the Plutonium project. All trademarks and game names
mentioned belong to their respective owners and are used here only to describe
compatibility. Palaestra contains and distributes no game files. Hosts must supply
them from their own lawfully acquired copy of the game.
