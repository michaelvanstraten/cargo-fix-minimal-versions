use std::sync::Mutex;

use cargo::core::{compiler, PackageId};
use cargo_util::ProcessBuilder;

#[derive(Debug, Default)]
pub struct TrackingExecutor {
    pub failed_packages: Mutex<Vec<PackageId>>,
}

impl compiler::Executor for TrackingExecutor {
    fn exec(
        &self,
        cmd: &ProcessBuilder,
        id: PackageId,
        _: &cargo::core::Target,
        _: compiler::CompileMode,
        _: &mut dyn FnMut(&str) -> cargo::CargoResult<()>,
        _: &mut dyn FnMut(&str) -> cargo::CargoResult<()>,
    ) -> cargo::CargoResult<()> {
        if cmd.exec_with_output().is_err() {
            self.failed_packages
                .lock()
                .expect("compiler command exec paniced !?")
                .push(id);
        }

        Ok(())
    }
}
