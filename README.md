# Quickstart Rune

[![Release](https://github.com/fastforgedev/quickstart-rune/actions/workflows/release.yml/badge.svg)](https://github.com/fastforgedev/quickstart-rune/actions/workflows/release.yml)

Minimal [Rune](https://github.com/anomalyco/rune) (Rust) desktop quickstart template preconfigured for building, packaging, and publishing with [Fastforge](https://fastforge.dev).

## What's Included

- Minimal Rune desktop app (`Cargo.toml` + `src/main.rs`)
- [`rune.toml`](rune.toml) bundle metadata (automatically reused by Fastforge) and non-GTK [`.fastforge/packaging/linux/deb/control`](.fastforge/packaging/linux/deb/control)
- [`.github/workflows/release.yml`](.github/workflows/release.yml) GitHub Actions workflow using `fastforgedev/actions/setup@main`, `fastforgedev/actions/package@main`, and `fastforgedev/actions/publish@main`

## Local Usage

```sh
# macOS
fastforge package --targets dmg

# Windows
fastforge package --targets exe,zip

# Linux
fastforge package --targets deb,appimage
```

## CI/CD with GitHub Actions

- Every push to `main` and pull request builds and packages macOS (`dmg`), Windows (`exe`, `zip`), and Linux (`deb`, `appimage`).
- Pushing a version tag (`git tag v0.1.0 && git push origin v0.1.0`) automatically publishes all packaged artifacts to GitHub Releases.

## Documentation

- [Fastforge Cargo Builder Guide](https://github.com/fastforgedev/fastforge/blob/main/docs/en/builders/cargo.md)
- [Fastforge GitHub Actions](https://github.com/fastforgedev/actions)

## License

[MIT](LICENSE)
