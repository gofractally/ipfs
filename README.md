# Files

Keep files and folders on the network, and share them by a link.

The IPFS service underpins app hosting. Use a disposable chain to try storage limits, file operations and site updates.

## Work in PsiDE

1. In **Open from GitHub**, choose **gofractally/ipfs** on `main` or open this directory. Use the SDK version in [pside.lock](pside.lock).
2. In **Tests**, run all cases, filter by suite, or rerun a single case. Tests are discovered from [tests/suite.json](tests/suite.json) in this checkout. They run in a browser with local fixtures.
3. Review the pinned service interfaces in **Dependencies**. Build the web view and the Rust targets in [app.toml](app.toml) together. A successful build includes the service schemas, documentation, source snapshot and module digests.
4. Use a disposable development chain for integration tests. Review @ipfs and all its companion accounts in [network.json](network.json) before approving installation.

## Reproduce the build

Run these commands from the checkout with the matching [PsiSDK](https://github.com/gofractally/psisdk) on your PATH. [app.toml](app.toml) names the build targets. Use the kit pinned by [pside.lock](pside.lock) and a fresh output directory outside your checkout.

```sh
psidk deps check .
psidk test .
psidk build . --release --out ../ipfs-release
psidk verify ../ipfs-release --report json
```

## Runtime requirements

Files and App Store must provide compatible release actions. Only @appstore may invoke `ipfs.releaseSite`. Files verifies the owner's exact `appstore.release` action, the folder and the approved CID within the same transaction.

A folder contains raw Wasm. The address of a file describes its contents, while `setcode.authCode` authorizes the stored Brotli stream. Compute the authorized digest with `psibase::app_deploy::deployed_code_hash(module)`. Keep raw file digests for the folder CID.

## Source and maintenance

* [API and service documentation](docs/API.md)
* [Browser development](tools/README.md)
* [Rust service and client sources](rust)
* [App Store listing](appstore/listing.md)

Make changes and run the tests in this repository. A platform release selects a reviewed commit and package digest independently of the latest development branch.
