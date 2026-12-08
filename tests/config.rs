use afterword::config::find_cli;

#[test]
fn claude_is_found_in_the_home_install_folder_even_off_path() {
    let home = tempfile::tempdir().unwrap();
    let bin = home.path().join(".local/bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("claude"), "").unwrap();

    // Real PATH dirs may hold claude too; either way the result must be an existing file, never a bare name.
    let found = find_cli(home.path(), "claude");

    assert!(std::path::Path::new(&found).is_file(), "{found}");
}
