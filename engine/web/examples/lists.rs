//! Writes the word lists a browser fetches when it needs them: cargo run -p warren-web --example lists -- <folder>
fn main() { let to = std::env::args().nth(1).expect("a folder"); std::fs::create_dir_all(&to).expect("a folder"); for id in warren_core::lists::LISTS { std::fs::write(format!("{to}/{id}.bin"), warren_core::lists::file(id).expect(id)).expect("written"); } }
