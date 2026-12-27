use crate::logger::Logger;

#[derive(Debug, PartialEq)]
#[non_exhaustive]
#[must_use]
pub(super) struct TestLogger {
    log: Vec<String>,
}

impl TestLogger {
    pub(super) const fn new() -> Self {
        Self { log: vec![] }
    }

    #[must_use]
    pub(super) fn log(&self) -> &[String] {
        &self.log
    }
}

impl Logger for TestLogger {
    fn write(&mut self, msg: &str) {
        self.log.push(msg.to_owned());
    }
}
