with import <nixpkgs> {};
clangStdenv.mkDerivation {
  name = "clang-nix-shell";
  buildInputs = [ pkg-config openssl cmake libclang llvmPackages.libcxxClang clang clang-tools ];

    PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";

    # Needed if using bindgen to wrap C libraries in Rust
    LIBCLANG_PATH = with pkgs; "${libclang.lib}/lib";
    BINDGEN_EXTRA_CLANG_ARGS =
      with pkgs;
      "-isystem ${llvmPackages.libcxxClang}/lib/clang/${lib.versions.major (lib.getVersion clang)}/include";

    NDDSHOME="/home/stefan/rti_connext_dds-7.5.0";

    RTI_CONNEXT_TARGET = "x64Linux4gcc7.3.0";
    RTI_CONNEXT_SDK_DIR="/home/stefan/rti_connext_dds-7.5.0";
}
