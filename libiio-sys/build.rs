// libiio-sys/build.rs
//
// The builder for the Linux Industrial I/O wrapper crate.
//
// Copyright (c) 2018-2022, Frank Pagliughi
//
// Licensed under the MIT license:
//   <LICENSE or http://opensource.org/licenses/MIT>
// This file may not be copied, modified, or distributed except according
// to those terms.
//

use std::env;

fn config_macos() {
    // Homebrew libiio is a dylib, not a framework.
    // Use pkg-config if available, else fall back to known paths.
    if std::process::Command::new("pkg-config")
        .args(["--exists", "libiio"])
        .status()
        .is_ok()
    {
        println!("cargo:rustc-link-lib=iio");
        if let Ok(libdir) = std::process::Command::new("pkg-config")
            .args(["--variable=libdir", "libiio"])
            .output()
        {
            let dir = String::from_utf8_lossy(&libdir.stdout).trim().to_string();
            if !dir.is_empty() {
                println!("cargo:rustc-link-search=native={dir}");
            }
        }
        return;
    }
    // Fallback: Homebrew dylib path
    println!("cargo:rustc-link-search=native=/opt/homebrew/lib");
    println!("cargo:rustc-link-lib=iio");
}

fn main() {
    // TODO: We should eventually find or regenerate the
    //      bindings file for the specific target.
    let tgt = env::var("TARGET").unwrap();
    println!("debug: Building for target: '{}'", tgt);

    #[cfg(feature = "libiio_v0_25")]
    println!("debug: Using bindings for libiio v0.25");

    #[cfg(feature = "libiio_v0_24")]
    println!("debug: Using bindings for libiio v0.24");

    #[cfg(feature = "libiio_v0_23")]
    println!("debug: Using bindings for libiio v0.23");

    #[cfg(feature = "libiio_v0_21")]
    println!("debug: Using bindings for libiio v0.21");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();

    if target_os == "linux" {
        println!("cargo:rustc-link-lib=iio");
    }
    else if target_os == "macos" {
        config_macos();
    }
}
