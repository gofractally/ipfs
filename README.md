# Files

Keep files and folders on the network, and share them by a link.

The IPFS service underpins app hosting. Use a disposable chain to try storage limits, file operations and site updates.

## Work in PsiDE

1. In **Open from GitHub**, choose **gofractally/ipfs** on `main` or open this directory. Use the SDK version in [pside.lock](pside.lock).
2. In **Tests**, run all cases, filter by suite, or rerun a single case. Tests are discovered from [tests/pside.json](tests/pside.json) in this checkout. They run in a browser with local fixtures.
3. Review the pinned service interfaces in **Dependencies**. Build the web view and the Rust targets in [pside.json](pside.json) together. A successful build includes the service schemas, documentation, source snapshot and module digests.
4. Use a disposable development chain for integration tests. Review @ipfs and all its companion accounts in [network.json](network.json) before approving installation.

## Reproduce the build

Set `PSIDE_SDK` to the directory containing the matching kit’s `pside.mjs`. Choose a fresh output directory outside the checkout.

```sh
node "$PSIDE_SDK/pside.mjs" deps check .
node "$PSIDE_SDK/pside.mjs" build . --out ../ipfs-build
node "$PSIDE_SDK/pside.mjs" verify ../ipfs-build
```

## Source and maintenance

* [API and service documentation](docs/API.md)
* [Browser development](tools/README.md)
* [Rust service and client sources](rust)
* [App Store listing](appstore/listing.md)

Make changes and run the tests in this repository. A platform release selects a reviewed commit and package digest independently of the latest development branch.

## Compatibility for this branch

The [next platform revision](https://github.com/gofractally/psibase/tree/070cd62c8f1491d6291600ae4a40209cf19d70ac) supplies the publication interfaces in [dependencies.lock](dependencies.lock). The existing `pside-extended` kit can run the browser tests. Its build catalog predates the five-argument `setCode`, so its dependency check blocks a complete build. Use the platform workspace for native builds until the matching SDK is released. Verify the refreshed SDK and update [pside.lock](pside.lock) before distributing a standalone release.

## Psibase workspace

This repository owns the app sources and tests. Psibase pins a checkout at
`packages/user/Ipfs/app`. Edit shared files here and update the pin
after testing. The `platform/` directory holds workspace-specific entry points,
tests and implementation files that depend on the host version or layout.
Paths in those files are relative to their locations in `packages/user/Ipfs`.

The workspace aliases its service crate as `ipfs-types` for the shared plugin. Its integration test reads the real Supervisor vector. The standalone kit carries a fixture for the same wire format. Vitest runs the browser cases with the same host substitutions as PsiDE.

Run `yarn build` and `yarn test` from
`packages/user/Ipfs/ui` in a configured Psibase checkout to check the
workspace integration. Use PsiDE’s Tests panel for the standalone project.
