# Manual de kvs

## Estructura

- `src/lib.rs` — la librería (`kvs`): aquí vive `KvStore` y la lógica.
- `src/bin/kvs.rs` — el binario ejecutable (`kvs`): el CLI que usa la librería.
- Cargo compila automáticamente todo lo de `src/bin/` como ejecutable.

## Ejecutar el CLI

Todo lo que va después de `--` se pasa al binario:

```powershell
cargo run -- set key1 val1
cargo run -- get key1
cargo run -- remove key1
cargo run --bin kvs -- set k1 v1   # explícito por nombre de bin
```

Para release (más rápido, ejecutable en `target/release/kvs.exe`):

```powershell
cargo build --release
.\target\release\kvs.exe set k1 v1
```

## El CLI con clap

El binario usa [clap](https://docs.rs/clap) con la **API de builder** (`clap::Command`) para definir el CLI. Los conceptos clave:

- **Comando**: el programa en sí (`kvs`). Con `.version()` y `.about()`.
- **Subcomandos**: cada acción del programa (`set`, `get`, `remove`). Se añaden con `.subcommand(...)`. Cuando el usuario escribe `kvs set ...`, clap hace *match* y entrega el subcomando con sus argumentos.
- **Argumentos**: valores posicionales (`<KEY> <VALUE>`) definidos con `Arg::new("key").required(true)`. Se acceden por nombre con `matches.get_one::<String>("key")`.
- **Match de comandos**: `matches.subcommand()` devuelve `Option<(&str, &ArgMatches)>`; se hace match con `(Some("set"), Some(args)) => ...`.

Ejemplo (adaptado a kvs):

```rust
use clap::{Arg, Command};

fn parse_args() -> Command {
    Command::new("kvs")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Almacén clave-valor por línea de comandos")
        .subcommand(
            Command::new("set")
                .about("Guarda el valor de una clave")
                .arg(Arg::new("key").required(true))
                .arg(Arg::new("value").required(true)),
        )
        .subcommand(
            Command::new("get")
                .about("Obtiene el valor de una clave")
                .arg(Arg::new("key").required(true)),
        )
        .subcommand(
            Command::new("remove")
                .about("Elimina una clave")
                .arg(Arg::new("key").required(true)),
        )
}

fn main() {
    let matches = parse_args().get_matches();

    match matches.subcommand() {
        Some(("set", args)) => {
            let key = args.get_one::<String>("key").unwrap();
            let value = args.get_one::<String>("value").unwrap();
            println!("set {key} = {value}");
        }
        Some(("get", args)) => {
            println!("get {}", args.get_one::<String>("key").unwrap());
        }
        Some(("remove", args)) => {
            println!("remove {}", args.get_one::<String>("key").unwrap());
        }
        _ => unreachable!(),
    }
}
```

Comportamiento resultante — clap genera automáticamente la ayuda, los errores de uso y los mensajes `-h/--version`:

```text
$ kvs set k1 v1     # subcomando "set" con key=k1, value=v1
$ kvs get k1        # subcomando "get" con key=k1
$ kvs remove k1     # subcomando "remove" con key=k1
$ kvs get           # ERROR: falta el argumento <KEY> (por required(true))
$ kvs set           # ERROR: faltan <KEY> <VALUE>
$ kvs --help        # lista de subcomandos y su about
$ kvs set --help    # ayuda de un subcomando concreto
$ kvs --version     # usa env!("CARGO_PKG_VERSION") del Cargo.toml
```

Nota: `env!("CARGO_PKG_VERSION")` es una macro que inserta la versión definida en `Cargo.toml` en tiempo de compilación, así no hay que mantenerla a mano.

## Tests

```powershell
cargo test                          # todos
cargo test kv                       # solo tests cuyo nombre contenga "kv"
cargo test --lib                    # solo tests de la librería
cargo test --test integration       # solo tests de integración (tests/)
cargo test -- --nocapture           # mostrar prints/stdout
cargo test -- --test-threads=1      # secuencial (útil si comparten estado)
```

Nota: al correr `cargo test`, lo que va después de `--` se pasa al binario de test (por eso aquí no hay `cargo run`).

## Otros comandos útiles

```powershell
cargo check        # compilar sin generar binario (rápido, para verificar errores)
cargo doc --open   # generar y abrir la documentación (comentarios /// y //!)
cargo fmt          # formatear el código
cargo clippy       # linter
```
