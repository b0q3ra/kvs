use clap::Arg;
use clap::Command;
use kvs::KvStore;

fn main() {
    let matches = parse_args().get_matches();
    let mut store = KvStore::new();

    match matches.subcommand() {
        Some(("set", args)) => {
            let key = args.get_one::<String>("key").unwrap();
            let value = args.get_one::<String>("value").unwrap();
            println!("set {key} = {value}");

            store.set(key.to_string(), value.to_string());
            panic!("unimplemented");
        }
        Some(("get", args)) => {
            println!("get {}", args.get_one::<String>("key").unwrap());
            let key = args.get_one::<String>("key").unwrap();
            store.get(key.to_string());
            panic!("unimplemented");
        }
        Some(("rm", args)) => {
            println!("remove {}", args.get_one::<String>("key").unwrap());
            let key = args.get_one::<String>("key").unwrap();
            store.remove(key.to_string());
            panic!("unimplemented");
        }
        _ => unreachable!(),
    }
}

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
            Command::new("rm")
                .about("Elimina una clave")
                .arg(Arg::new("key").required(true)),
        )
}
