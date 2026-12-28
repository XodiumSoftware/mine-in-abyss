## Contributing

Contributions are what make the open source community such an amazing place to learn, inspire, and create. Any
contributions you make are **greatly appreciated**.

If you have a suggestion that would make this better, please fork the repo and create a pull request. You can also open
an issue with the tag "enhancement".
Remember to give the project a star! Thanks again!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## Local validation

Run `just validate` before opening a pull request. It checks formatting, pedantic Clippy lints,
host-target unit tests, rustdoc warnings, dependency policies and advisories, and the release
WASM build.

Besides Git and a Rust installation managed by [rustup](https://rustup.rs/), install:

- [`just`](https://github.com/casey/just) to run the validation recipes.
- [`sccache`](https://github.com/mozilla/sccache) for the configured compiler cache.
- [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) for dependency checks. CI pins its
  version in `.github/workflows/general.yml`; using that version locally avoids tool drift.

`rust-toolchain.toml` selects Rust `1.101.0` and the `wasm32-wasip3` target. If the target is
missing, run `rustup target add wasm32-wasip3 --toolchain 1.101.0`. Start the compiler cache
with `sccache --start-server` if a build reports that it cannot connect.

The wiki workflow additionally uses Node.js and npm to install the pinned `markdownlint-cli2`
version; these are not needed for `just validate`.
