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

The maintainers plan with the BMad Method, which is why the repository holds its
files. You do not need it: code, tests and a clear pull request are enough.

To report a security issue, see [SECURITY.md](https://github.com/palaestra-org/.github/blob/main/SECURITY.md).

## License

Palaestra is licensed under the [GNU Affero General Public License v3.0](LICENSE).

## Disclaimer

Palaestra is an independent community project. It is **not affiliated with,
endorsed by, or sponsored by Activision Publishing, Inc.** or any of its
subsidiaries or licensors. All trademarks and game names mentioned belong to their
respective owners and are used here only to describe compatibility. Palaestra
does not contain, distribute, or require any copyrighted game assets other than
what players already own through their own copy of the game.
