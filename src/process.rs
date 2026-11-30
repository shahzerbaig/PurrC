use std::io;
use std::process::{Child, Command, ExitStatus};
use std::thread;
use std::time::Duration;
pub struct ManagedChild {
    pub child: Child,
}

impl ManagedChild {
    pub fn id(&self) -> u32 {
        self.child.id()
    }
    pub fn sleep(&self, secs: u64) {
        thread::sleep(Duration::from_secs(secs));
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        self.child.wait()
    }
}
pub fn spawn_process() -> io::Result<ManagedChild> {
    let child = Command::new("echo")
        .arg("Child Process")
        .spawn()
        .expect("spawn failed");

    // println!("child pid = {}", child.id());

    // thread::sleep(Duration::from_secs(1));

    // let status = child.wait().expect("wait failed");
    // println!("child exited: {status}");

    Ok(ManagedChild { child })
}
