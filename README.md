# Clipboard Sanitizer

## Build

### Development Build

Either run:

```bash
cargo update
cargo build
cargo test
```

or:

```bash
./build.sh
```

What this does:

1. Updates the dependency index (`cargo update`).
2. Builds your project (`cargo build`).
3. Runs all tests:
   - Unit tests in `lib.rs`
   - Integration tests in `tests/`
   - Doc-tests from docstrings

### Release Build

#### 1. Build the release binary:

```bash
cargo build --release
```

- This produces an optimized binary.
- Rust puts it in:

```bash
target/release/clipboard-sanitizer
```

The binary is faster and smaller than the debug build (`target/debug/clipboard-sanitizer`).

#### 2. Run the release binary:

```bash
./target/release/clipboard_sanitizer
```

#### 3. Optional: Install globally:

If you want to run it from anywhere:

```bash
sudo cp ./target/release/clipboard_sanitizer /usr/local/bin/clipboard_sanitizer
```

or:

```bash
./make-global.sh
```

Then you can run simply:

```bash
clipboard_sanitizer
```

#### 4. Optional: Combine build & run in one command:

```bash
cargo run --release
```

- This builds the release binary if needed and immediately runs it.
- Handy during testing without manually navigating to `target/release`.

## Usage

Run `clipboard-sanitizer` to instantly sanitize the current clipboard content.
