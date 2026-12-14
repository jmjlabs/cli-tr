use assert_cmd::Command;

#[test]
fn translates_and_squeezes_via_stdin() {
    Command::cargo_bin("cli-tr")
        .unwrap()
        .args(["a-z", "A-Z"])
        .write_stdin("rust cli\n")
        .assert()
        .success()
        .stdout("RUST CLI\n");

    Command::cargo_bin("cli-tr")
        .unwrap()
        .args(["-s", " "])
        .write_stdin("too    many   spaces\n")
        .assert()
        .success()
        .stdout("too many spaces\n");
}
