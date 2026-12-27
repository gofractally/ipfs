# Files service API

The authoritative interface is the schema embedded in the compiled service. The SDK checks the action annotations against that schema and binds the documentation to the exact schema bytes by SHA-256.

| Service | Action reference | Generated files under `schema/` |
| --- | --- | --- |
| @ipfs | [ipfs.rs](ipfs.rs) | `ipfs.json` and `ipfs.docs.json` |
| @ipfs+1 | [ipfs-rpc.rs](ipfs-rpc.rs) | `ipfs-rpc.json` and `ipfs-rpc.docs.json` |

## Queries

* [r-ipfs](../rust/r-ipfs/query.graphql)

File operations use GraphQL text at `/graphql` as described by the linked schema. The app folder and identifier queries use a separate schema at `/pql-schema` and encoded requests at `/pql`. Check both paths after an interface change.

## Changing the interface

Update the Rust implementation and the matching action annotations. Document who may call each action, each argument and the result. Regenerate affected client queries and update their tests. Check service schemas and imported dependencies before publishing a new revision.

## Follow the account’s publication entry

An account chooses the folder served at its address through `setcode.setEntry`. Files retains that folder through `followEntry(account)`. Any caller may ask Files to synchronize the hold with the account’s existing entry. The action cannot select a different folder or override who controls the entry. A missing folder rejects the transaction. Clearing the entry and following it releases the publication hold.

The [Files client plugin](../rust/ipfs-client-api/src/apps.rs) exposes `app_publish_into(tx, account, name, expected, modules)` to the initiating app’s own plugin on its own page. The signed-in owner must match `account`. Files derives `/apps/<app>/<name>` from the authenticated caller and a single release folder name. Pass the folder’s exact 36-byte binary CID, including its codec.

1. First pass `None` for `tx`. A `needs-user` response opens the Files review showing the app, account, path, CID and module names. Only the Files view may load `publication_request(id)` or respond with `publication_answer(id, allow)`. A storage grant cannot approve a publication.
2. Retry the identical preflight. A yes is reusable for preflight only. It expires five minutes after the initial request. A replacement invalidates the previous approval window.
3. After all required reviews pass, open a transaction and pass `Some(handle)` with the same fields. Files consumes the matching decision conditionally before appending any actions. A race, changed request, wrong chain, missing consent or replay fails closed. If joining fails, discard the transaction.

Files appends exactly three actions with one-time approval.

1. `setPathIf(path, cid, Some(cid))` checks the staged folder still names exactly that content.
2. `deploy(path, files, true)` updates the owner’s `/site` path. A module count of zero keeps existing code, one installs `server/service.wasm`, and two also installs `server/query.wasm` on the query subaccount. Other counts are invalid.
3. `followEntry(account)` holds the folder chosen through the owner’s publication entry.

Files submits nothing independently. An app’s storage quota cannot authorize these actions. If a later App Store action fails, the chain restores the prior site and publication hold together with the prior code and schemas. The staged folder remains in the app’s files.
