## CLI

The application supports administrative commands through its executable.

### Create an administrator

```bash
cargo run -- create admin --email "admin@example.com"
```

You'll be prompted for a username and password. Password input is hidden and must be confirmed.

The command creates the account in PostgreSQL using Argon2 password hashing.

### Start the server

```bash
cargo run
```

### Help

```bash
cargo run -- --help
cargo run -- create --help
cargo run -- create admin --help
```
