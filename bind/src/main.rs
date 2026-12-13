use std::env;
use std::error::Error;
use std::process::ExitCode;
use wasm_bindgen_cli_support::Bindgen;

fn main() -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
        let args: Vec<String> = env::args().skip(1).collect();
        let [input, out] = args.as_slice() else {
            return Err("usage: bind INPUT.wasm OUT_DIR".into());
        };
        Ok(Bindgen::new()
            .input_path(input)
            .web(true)?
            .typescript(false)
            .remove_name_section(true)
            .remove_producers_section(true)
            .generate(out)?)
    })();
    ran.map_or_else(
        |e| {
            eprintln!("bind: {e}");
            ExitCode::FAILURE
        },
        |()| ExitCode::SUCCESS,
    )
}
