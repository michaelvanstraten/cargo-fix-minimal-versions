use std::collections::HashMap;
use std::env::current_dir;
use std::sync::Arc;

use cargo::core::compiler::unit_dependencies::build_unit_dependencies;
use cargo::core::compiler::{
    BuildContext, BuildRunner, CompileKind, Executor, RustcTargetData, UnitInterner,
};
use cargo::core::registry::PackageRegistry;
use cargo::core::resolver::{
    CliFeatures, ForceAllTargets, HasDevUnits, RegistryQueryer, VersionPreferences,
};
use cargo::core::{Dependency, Package, PackageId, Workspace};
use cargo::ops::tree::TreeOptions;
use cargo::ops::{create_bcx, resolve_ws_with_opts, tree, CompileOptions, WorkspaceResolve};
use cargo::util::important_paths::find_root_manifest_for_wd;
use cargo::{ops, CargoResult, CliResult, GlobalContext};
use cargo_util::registry;

use crate::tracking_executor::TrackingExecutor;

struct MinimalVersionSolver<'ws, 'gctx> {
    workspace: &'ws mut Workspace<'gctx>,
    build_context: BuildContext<'ws, 'gctx>,
    compiler_options: CompileOptions,
    minimal_versions: WorkspaceResolve<'gctx>,
    interner: UnitInterner,
}

// impl<'ws, 'gctx> MinimalVersionSolver<'ws, 'gctx> {
//     fn try_new(
//         workspace: &'ws mut Workspace<'gctx>,
//         compiler_options: CompileOptions,
//     ) -> CargoResult<Self> {
//         let interner = UnitInterner::new();
//
//         let mut build_context = create_bcx(workspace, &compiler_options, &interner)?;
//
//         Ok(Self {
//             workspace,
//             build_context,
//             compiler_options,
//             interner,
//         })
//     }
// }

pub fn main(gctx: &mut GlobalContext) -> CliResult {
    let manifest_path = find_root_manifest_for_wd(&current_dir()?)?;

    let mut ws = Workspace::new(&manifest_path, &*gctx).unwrap();

    ws.set_ignore_lock(true);

    let compiler_ops = CompileOptions::new(
        gctx,
        cargo::util::command_prelude::CompileMode::Check { test: false },
    )
    .unwrap();

    let build_config = compiler_ops.build_config;
    let mut target_data = RustcTargetData::new(&ws, &build_config.requested_kinds)?;

    let workspace_resolve = ops::resolve_ws_with_opts(
        &ws,
        &mut target_data,
        &build_config.requested_kinds,
        &CliFeatures::new_all(true),
        &[],
        HasDevUnits::Yes,
        ForceAllTargets::No,
    )?;

    let interner = UnitInterner::new();
    let compiler_ops = CompileOptions::new(
        gctx,
        cargo::util::command_prelude::CompileMode::Check { test: false },
    )
    .unwrap();
    let mut build_context = create_bcx(&ws, &compiler_ops, &interner)?;

    let mut version_prefs = VersionPreferences::default();
    let mut registry = PackageRegistry::new(ws.gctx())?;
    let mut registry = RegistryQueryer::new(&mut registry, ws.root_replace(), &version_prefs);

    update_build_context(&mut build_context, workspace_resolve, &ws, &interner)?;

    // let build_runner = BuildRunner::new(&build_context).unwrap();
    // let exec: Arc<dyn Executor> = Arc::new(Execturo {});
    // build_runner.compile(&exec)?;
    //
    Ok(())
}

pub fn getvs<'gctx>(ws: &Workspace<'gctx>, deps: &Dependency) -> CargoResult<()> {
    let mut version_prefs = VersionPreferences::default();
    let mut registry = PackageRegistry::new(ws.gctx())?;
    let mut registry_queryer =
        RegistryQueryer::new(&mut registry, ws.root_replace(), &version_prefs);

    Ok(())
}

pub fn find_real_minimal_versions<'gctx>(
    ws: &Workspace<'gctx>,
    mimimal_resolve: WorkspaceResolve<'gctx>,
    maximal_resolve: WorkspaceResolve<'gctx>,
) -> CargoResult<()> {
    let compiler_ops = CompileOptions::new(
        ws.gctx(),
        cargo::util::command_prelude::CompileMode::Check { test: false },
    )?;
    let interner = UnitInterner::new();
    let mut build_context = create_bcx(&ws, &compiler_ops, &interner)?;

    let version_prefs = VersionPreferences::default();
    let mut registry = PackageRegistry::new(ws.gctx())?;
    let mut registry_queryer =
        RegistryQueryer::new(&mut registry, ws.root_replace(), &version_prefs);

    let executor: Arc<TrackingExecutor> = Arc::new(TrackingExecutor::default());

    while BuildRunner::new(&build_context)?
        .compile(&(executor.clone() as Arc<dyn Executor>))
        .is_err()
    {
        let package_map: HashMap<PackageId, &Package> = mimimal_resolve
            .pkg_set
            .packages()
            .map(|pkg| (pkg.package_id(), pkg))
            .collect();

        let mut graph = tree::build(
            ws,
            &mimimal_resolve.targeted_resolve,
            &mimimal_resolve.resolved_features,
            &[],
            &compiler_ops.cli_features,
            &build_context.target_data,
            &build_context.build_config.requested_kinds,
            package_map,
            &TreeOptions {
                cli_features: todo!(),
                packages: todo!(),
                target: todo!(),
                edge_kinds: todo!(),
                invert: todo!(),
                pkgs_to_prune: todo!(),
                prefix: todo!(),
                no_dedupe: todo!(),
                duplicates: todo!(),
                charset: todo!(),
                format: todo!(),
                graph_features: todo!(),
                max_display_depth: todo!(),
                no_proc_macro: todo!(),
            },
        )?;
        let root_ids = executor
            .failed_packages
            .lock()
            .expect("compiler command exec paniced !?")
            .clone();
        let root_indexes = graph.indexes_from_ids(&root_ids);
    }

    Ok(())
}

pub fn resolve_ws_with_minimal_versions<'gctx>(
    ws: &mut Workspace<'gctx>,
    requested_compile_kinds: &[CompileKind],
) -> CargoResult<WorkspaceResolve<'gctx>> {
    let old_lock_ignore_state = ws.ignore_lock();
    ws.set_ignore_lock(true);

    let mut target_data = RustcTargetData::new(ws, requested_compile_kinds)?;

    let ws_resolve = resolve_ws_with_opts(
        ws,
        &mut target_data,
        requested_compile_kinds,
        &CliFeatures::new_all(true),
        &[],
        HasDevUnits::Yes,
        ForceAllTargets::No,
    );

    ws.set_ignore_lock(old_lock_ignore_state);

    ws_resolve
}

pub fn update_build_context<'a, 'gctx>(
    build_context: &mut BuildContext<'a, 'gctx>,
    workspace_resolve: WorkspaceResolve<'gctx>,
    ws: &'a Workspace<'gctx>,
    interner: &'a UnitInterner,
) -> CargoResult<()> {
    let WorkspaceResolve {
        pkg_set,
        targeted_resolve: resolve,
        resolved_features,
        ..
    } = workspace_resolve;

    build_context.packages = pkg_set;
    build_context.unit_graph = build_unit_dependencies(
        ws,
        &build_context.packages,
        &resolve,
        &resolved_features,
        None,
        &build_context.roots,
        &build_context.scrape_units,
        &Default::default(),
        build_context.build_config.mode,
        &build_context.target_data,
        &build_context.profiles,
        interner,
    )?;

    Ok(())
}
