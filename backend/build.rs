fn main() {
    // Rebuild when a migration is added: they are embedded by `sqlx::migrate!`.
    println!("cargo:rerun-if-changed=migrations");
}
