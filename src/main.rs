use cargo::{core::Shell, GlobalContext};

mod cli;
mod tracking_executor;

fn main() {
    let mut gctx = match GlobalContext::default() {
        Ok(gctx) => gctx,
        Err(e) => {
            let mut shell = Shell::new();
            cargo::exit_with_error(e.into(), &mut shell)
        }
    };

    gctx.configure(
        0,
        true,
        None,
        false,
        false,
        false,
        &None,
        &["minimal-versions".to_owned()],
        &[],
    )
    .unwrap();

    if let Err(cli_error) = cli::main(&mut gctx) {
        cargo::exit_with_error(cli_error, &mut gctx.shell())
    }
}
