use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let out_path = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR env variable should be set!"));
    let sdk_dir = PathBuf::from(
        env::var("RTI_CONNEXT_SDK_DIR").expect("RTI_CONNEXT_SDK_DIR env variable should be set!"),
    );
    let target = PathBuf::from(
        env::var("RTI_CONNEXT_TARGET").expect("RTI_CONNEXT_TARGET env variable should be set!"),
    );
    println!("cargo:rerun-if-env-changed=RTI_CONNEXT_SDK_DIR");
    println!("cargo:rerun-if-env-changed=RTI_CONNEXT_TARGET");

    let profile = std::env::var("PROFILE").unwrap();
    let suffix = match profile.as_str() {
        "debug" => "d",
        _ => "",
    };
    println!(
        "cargo:rustc-link-search={:}",
        sdk_dir.join("lib").join(target).to_str().unwrap()
    );
    println!("cargo:rustc-link-lib=nddscz{suffix}");
    println!("cargo:rustc-link-lib=nddscorez{suffix}");

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.
    let bindings = bindgen::Builder::default()
        // The input header we would like to generate
        // bindings for.
        .header(
            sdk_dir
                .join("include")
                .join("ndds")
                .join("ndds_c.h")
                .to_str()
                .expect("Could not cast to string!"),
        )
        // Tell cargo to invalidate the built crate whenever any of the
        // included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .impl_debug(true)
        .derive_default(true)
        .derive_copy(true)
        .prepend_enum_name(false)
        .generate_comments(true)
        .layout_tests(true)
        .allowlist_item("N?DDS_.*")
        .allowlist_item("RTI.*")
        .allowlist_item("MIG.*")
        .allowlist_item("PRES.*")
        .clang_args([
            "-I",
            sdk_dir
                .join("include")
                .join("ndds")
                .to_str()
                .expect("Could not cast to string!"),
            "-I",
            sdk_dir
                .join("include")
                .to_str()
                .expect("Could not cast to string!"),
            "-DRTI_STATIC",
            "-DRTI_UNIX",
            "-DRTI_LINUX",
            "-DRTI_64BIT",
        ])
        // Finish the builder and generate the bindings.
        .generate()
        // Unwrap the Result and panic on failure.
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file.
    fs::write(out_path.join("bindings.rs"), bindings.to_string())
        .expect("Couldn't write bindings!");
}
