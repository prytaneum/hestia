use super::Envelope;

pub trait Upload {
    const PATH: &'static str;
    type Response: Envelope;

    fn path(&self) -> String;
}
