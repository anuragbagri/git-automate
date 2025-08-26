use names::Generator;
use std::process::{Command, exit};

fn update_commit_push() {
    let add_command = Command::new("git")
        .arg("add")
        .args(-A)
        .output()
        .expect("failed to execute the git add command ");

    if !add_command.status.success() {
        eprintln!("Error : Failed to add files to git repo");
        exit(1);
    }

    let commit_command = Command::new("git")
        .arg("commit")
        .arg("-m")
        .arg(name_generator())
        .output()
        .expect("failed to execute the git command");

    if !commit_command.status.success() {
        eprintln!("Error : failed to commit the changes");
        exit(1);
    }

    let push_command = Command::new("git")
        .arg("push")
        .arg("origin")
        .arg("master")
        .output()
        .expect("Error : failed to execute the git push command");

    if !push_command.status.success() {
        eprintln!("Error : failed to push changes");
        exit(1);
    };
    println!("sucessfully added , commit and push changes");
}

fn name_generator() -> String {
    let mut generator = Generator::default();
    generatpr.next().unwrap();
}

fn main() {
    update_commit_push();
}
