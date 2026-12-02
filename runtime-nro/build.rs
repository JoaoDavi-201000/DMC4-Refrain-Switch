/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
#[path = "build-support/cadence-texture.rs"]
mod cadence_texture;
use cargo_license::{get_dependencies_from_cargo_lock, GetDependenciesOpt};
use std::fmt::Write;
use std::path::{Path, PathBuf};

fn rerun_if_changed(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.to_str().unwrap());
}

fn generate_hotfix_features(out: &Path) {
    let path=Path::new("src/cpu/dynarmic_wrapper/hotfix008r1_features.hpp");
    rerun_if_changed(path);
    let header=std::fs::read_to_string(path).unwrap();
    let names=["SPARSE_JIT","JIT_COMPILE_HOOK","CHANGEFRAME_HOOK","HUD_HIDE","MENU_CONTROLS","PERF008_SAFE"];
    let labels=["sparse_jit","jit_compile_hook","changeframe_hook","hud_hide","menu_controls","perf008_safe"];
    let mut generated=String::from("// Generated from canonical C++ feature header.\n");
    let mut line=String::from("HOTFIX008R1_FEATURES:");
    for (name,label) in names.into_iter().zip(labels) {
        let prefix=format!("#define DMC4_R1_{name} ");
        let values:Vec<_>=header.lines().filter_map(|l|l.strip_prefix(&prefix)).collect();
        assert_eq!(values.len(),1);let value=values[0].trim();assert!(value=="0" || value=="1");
        writeln!(&mut generated,"pub const {name}:bool={};",value=="1").unwrap();
        write!(&mut line," {label}={value}").unwrap();
    }
    writeln!(&mut generated,"pub const FEATURE_LINE:&str={line:?};").unwrap();
    std::fs::write(out.join("hotfix008r1_features.rs"),generated).unwrap();
}

pub fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "horizon" {
        // Public builds select their patched portlibs without a private drive path.
        println!("cargo:rerun-if-env-changed=DMC4_SWITCH_PORTLIBS");
        if let Ok(portlibs) = std::env::var("DMC4_SWITCH_PORTLIBS") {
            println!("cargo:rustc-link-search=native={portlibs}/lib");
        }
        cc::Build::new().file("src/switch_early_log.c").file("src/switch_input.c").file("src/switch_account100.c")
            .compiler("aarch64-none-elf-gcc").pic(true).std("gnu17").define("__SWITCH__", None)
            .include("/opt/devkitpro/libnx/include")
            .warnings(true).compile("switch_early_log");
        println!("cargo:rerun-if-changed=src/switch_early_log.c");
        println!("cargo:rerun-if-changed=src/switch_input.c");
        println!("cargo:rerun-if-changed=src/switch_account100.c");
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    generate_hotfix_features(&out_dir);
    let package_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "horizon" {
        for path in ["build-support/cadence-texture.rs", "touchHLE_fonts/LiberationSerif-Bold.ttf", "touchHLE_fonts/LiberationSans-Regular.ttf"] {
            rerun_if_changed(&package_root.join(path));
        }
        cadence_texture::generate(package_root,&out_dir);
    }


    // Generate a list of dependencies with license and author information.
    // This is used in license.rs

    let deps = get_dependencies_from_cargo_lock(
        Default::default(),
        GetDependenciesOpt {
            // The goal is to get a list of dependencies which are used in the
            // final binary, so we can comply with license terms for binary
            // distribution. Therefore, dev- and build-time dependencies don't
            // matter.
            avoid_dev_deps: true,
            avoid_build_deps: true,
            direct_deps_only: false,
            root_only: false,
        },
    )
    .unwrap();
    let mut deps_string = String::new();
    for dep in deps {
        // Exclude internal packages, they all use the same license and are
        // handled specially.
        if dep.name.starts_with("touchHLE") {
            continue;
        }

        write!(&mut deps_string, "- {} version {}", dep.name, dep.version).unwrap();
        if let Some(authors) = dep.authors {
            let authors: Vec<&str> = authors.split('|').collect();
            write!(&mut deps_string, " by {}", authors.join(", ")).unwrap();
        } else {
            write!(&mut deps_string, " (author unspecified)").unwrap();
        }
        if let Some(license) = dep.license {
            write!(&mut deps_string, ", licensed under {license}").unwrap();
        } else {
            panic!("Dependency {} has an unspecified license!", dep.name);
        }
        writeln!(&mut deps_string).unwrap();
    }

    std::fs::write(out_dir.join("rust_dependencies.txt"), deps_string).unwrap();

    rerun_if_changed(&package_root.join("Cargo.lock"));

    // Summarise the licensing of Dynarmic

    let dynarmic_readme_path = package_root.join("vendor/dynarmic/README.md");
    let dynarmic_readme = std::fs::read_to_string(&dynarmic_readme_path).unwrap();
    rerun_if_changed(&dynarmic_readme_path);
    let dynarmic_license_path = package_root.join("vendor/dynarmic/LICENSE.txt");
    let dynarmic_license = std::fs::read_to_string(&dynarmic_license_path).unwrap();
    rerun_if_changed(&dynarmic_license_path);

    // Attempt to support Windows where git autocrlf may confuse things.
    let dynarmic_readme = dynarmic_readme.replace("\r\n", "\n");
    let (_, dynarmic_legal) = dynarmic_readme.split_once("\nLegal\n-----\n").unwrap();
    // Strip out the code block start and end lines. They're visual noise when
    // displayed in ASCII and there's one of these that ends up as its own page
    // in the license text viewer!
    let dynarmic_legal = dynarmic_legal.replace("\n```\n", "\n");
    let dynarmic_license_oneline =
        "dynarmic is under a 0BSD license. See LICENSE.txt for more details.";
    assert!(dynarmic_legal.contains(dynarmic_license_oneline));
    let dynarmic_summary = dynarmic_legal.replace(dynarmic_license_oneline, &dynarmic_license);
    std::fs::write(out_dir.join("dynarmic_license.txt"), dynarmic_summary).unwrap();

    // libc++_shared.so has to be copied into the APK. See README of cargo-ndk.
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "android" {
        println!("cargo:rustc-link-lib=c++_shared");
        let sysroot_libs_path =
            PathBuf::from(std::env::var_os("CARGO_NDK_SYSROOT_LIBS_PATH").unwrap());
        let lib_path = sysroot_libs_path.join("libc++_shared.so");
        std::fs::copy(
            lib_path,
            // cargo-ndk as invoked by cargo-ndk-android-gradle actually
            // copies from the target directory, using this hacky path
            // concatenation approach. :(
            package_root
                .join("target")
                .join(std::env::var("TARGET").unwrap())
                .join(std::env::var("PROFILE").unwrap())
                .join("libc++_shared.so"),
        )
        .unwrap();
    }

    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        // Rust removed link to advapi32 here https://github.com/rust-lang/rust/pull/138233
        // but sdl2 still depends on it
        println!("cargo::rustc-link-lib=advapi32")
    }
}
