use std::{
  io::Write,
  process::{Command, Stdio},
  str,
};

#[test]
fn serve() {
  let mut child = Command::new(env!("CARGO_BIN_EXE_langue-wasi"))
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();

  let messages = [
    r#"{"jsonrpc":"2.0","id":0,"method":"shutdown"}"#,
    r#"{"jsonrpc":"2.0","method":"exit"}"#,
  ];

  let mut stdin = child.stdin.take().unwrap();

  for message in messages {
    write!(stdin, "Content-Length: {}\r\n\r\n{message}", message.len())
      .unwrap();
  }

  let output = child.wait_with_output().unwrap();

  assert_eq!(
    str::from_utf8(&output.stdout).unwrap(),
    concat!(
      "Content-Length: 83\r\n\r\n",
      r#"{"jsonrpc":"2.0","id":0,"error":{"code":-32002,"message":"Server not initialized"}}"#,
    ),
  );

  assert!(output.status.success());
}
