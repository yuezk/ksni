#![cfg(all(feature = "blocking", feature = "async-io"))]

use ksni::blocking::TrayMethods;
use std::time::Duration;

struct Probe;

impl ksni::Tray for Probe {
    fn id(&self) -> String {
        "ksni-blocking-runtime-test".into()
    }
}

#[test]
#[ignore = "requires a session D-Bus with a StatusNotifierWatcher"]
fn blocking_shutdown_inside_tokio_does_not_panic_on_the_service_thread() {
    const CHILD: &str = "KSNI_BLOCKING_RUNTIME_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "blocking_shutdown_inside_tokio_does_not_panic_on_the_service_thread",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }

    // A detached worker's panic must fail the test process too.
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        report(panic);
        std::process::exit(101);
    }));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        for _ in 0..20 {
            let handle = Probe.spawn().expect("tray startup");
            handle.shutdown().wait();
        }
        // The shutdown acknowledgement precedes the worker's signal-stream drop.
        std::thread::sleep(Duration::from_millis(100));
    });
}
