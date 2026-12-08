use super::*;

#[derive(Debug)]
pub(crate) enum Event {
  Notification(lsp_server::Notification),
  Request(lsp_server::Request),
  Response(lsp_server::Response),
  Task(Outgoing),
}

impl From<lsp_server::Message> for Event {
  fn from(message: lsp_server::Message) -> Self {
    match message {
      lsp_server::Message::Notification(notification) => {
        Self::Notification(notification)
      }
      lsp_server::Message::Request(request) => Self::Request(request),
      lsp_server::Message::Response(response) => Self::Response(response),
    }
  }
}
