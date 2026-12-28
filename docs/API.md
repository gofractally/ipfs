# Files service API

Each compiled service publishes a schema beside its Wasm. Verify the service identity and schema bytes before using action annotations. The optional generated documentation must match the SHA-256 of the exact schema.

| Service | Action reference | Deployment schema |
| --- | --- | --- |
| @ipfs | [ipfs.rs](ipfs.rs) | `server/ipfs.schema.json` |
| @ipfs+1 | [ipfs-rpc.rs](ipfs-rpc.rs) | `server/ipfs-query.schema.json` |

## Queries

* [r-ipfs](../rust/r-ipfs/query.graphql)

File operations use GraphQL text at `/graphql` as described by the linked schema. The app folder and identifier queries use a separate schema at `/pql-schema` and encoded requests at `/pql`. Check both paths after an interface change.

## Changing the interface

Update the Rust implementation and the matching action annotations. Document who may call each action, each argument and the result. Regenerate affected client queries and update their tests. Check service schemas and imported dependencies before publishing a new revision.
