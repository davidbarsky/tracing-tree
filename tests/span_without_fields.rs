use std::{
    io, str,
    sync::{Arc, Mutex},
};

use tracing::{info, info_span, subscriber::with_default};
use tracing_subscriber::{layer::SubscriberExt, registry};

use tracing_tree::HierarchicalLayer;

#[derive(Clone, Default)]
struct BufWriter(Arc<Mutex<Vec<u8>>>);

impl io::Write for BufWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A span without fields should not leave a trailing space after its name.
#[test]
fn span_without_fields_has_no_trailing_space() {
    let writer = BufWriter::default();
    let make_writer = {
        let writer = writer.clone();
        move || writer.clone()
    };
    let subscriber = registry().with(HierarchicalLayer::new(2).with_writer(make_writer));

    with_default(subscriber, || {
        let _no_fields = info_span!("no_fields").entered();
        let _with_fields = info_span!("with_fields", answer = 42).entered();
        info!("hello");
    });

    let output = writer.0.lock().unwrap();
    let output = str::from_utf8(&output).unwrap();
    assert!(output.contains("no_fields\n"), "{:?}", output);
    assert!(output.contains("with_fields answer=42\n"), "{:?}", output);
    for line in output.lines() {
        assert!(!line.ends_with(' '), "trailing space in {:?}", line);
    }
}
