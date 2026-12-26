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
