// For a PyO3 extension built by maturin, no custom Python setup is needed here.
// maturin/PyO3 handle Python interpreter detection and extension-module linker settings.

fn main() {
    println!("cargo:rerun-if-env-changed=PYO3_PYTHON");
    println!("cargo:rerun-if-env-changed=PYTHON");
}
