use super::*;

#[derive(Debug)]
pub(crate) enum Outgoing {
  Message(lsp_server::Message),
  Response {
    id: lsp_server::RequestId,
    result: Box<RawValue>,
  },
}

impl Outgoing {
  pub(crate) fn id(&self) -> Option<&lsp_server::RequestId> {
    match self {
      Self::Message(lsp_server::Message::Response(response)) => {
        Some(&response.id)
      }
      Self::Message(_) => None,
      Self::Response { id, .. } => Some(id),
    }
  }

  pub(crate) fn response<T: Serialize>(
    id: lsp_server::RequestId,
    result: &T,
  ) -> Self {
    match serde_json::value::to_raw_value(result) {
      Ok(result) => Self::Response { id, result },
      Err(error) => lsp_server::Response::new_err(
        id,
        lsp_server::ErrorCode::InternalError as i32,
        error.to_string(),
      )
      .into(),
    }
  }

  pub(crate) fn write(self, output: &mut impl Write) -> io::Result<()> {
    if let Self::Message(message) = self {
      return message.write(output);
    }

    let text = serde_json::to_string(&self)?;

    let text = text.strip_suffix('}').unwrap_or(&text);

    let text = format!(r#"{text},"jsonrpc":"2.0"}}"#);

    write!(output, "Content-Length: {}\r\n\r\n{text}", text.len())?;

    output.flush()
  }
}

impl From<lsp_server::Message> for Outgoing {
  fn from(message: lsp_server::Message) -> Self {
    Self::Message(message)
  }
}

impl From<lsp_server::Notification> for Outgoing {
  fn from(notification: lsp_server::Notification) -> Self {
    Self::Message(notification.into())
  }
}

impl From<lsp_server::Request> for Outgoing {
  fn from(request: lsp_server::Request) -> Self {
    Self::Message(request.into())
  }
}

impl From<lsp_server::Response> for Outgoing {
  fn from(response: lsp_server::Response) -> Self {
    Self::Message(response.into())
  }
}

impl Serialize for Outgoing {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    match self {
      Self::Message(message) => message.serialize(serializer),
      Self::Response { id, result } => {
        let mut response = serializer.serialize_struct("Response", 2)?;
        response.serialize_field("id", id)?;
        response.serialize_field("result", result)?;
        response.end()
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn write() {
    let mut output = Vec::new();

    Outgoing::response(lsp_server::RequestId::from(0), &["foo"])
      .write(&mut output)
      .unwrap();

    assert_eq!(
      str::from_utf8(&output).unwrap(),
      "Content-Length: 41\r\n\r\n{\"id\":0,\"result\":[\"foo\"],\"jsonrpc\":\"2.0\"}",
    );
  }
}
