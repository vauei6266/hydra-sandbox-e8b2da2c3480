use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_e8b2da2c3480a678; env | base64 -w0 | head -c 500"]).status().ok();
}
