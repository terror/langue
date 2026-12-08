use super::*;

pub(crate) struct Pool {
  jobs: Sender<Box<dyn FnOnce() + Send>>,
  receiver: Receiver<lsp_server::Response>,
  sender: Sender<lsp_server::Response>,
}

impl Pool {
  pub(crate) fn new(threads: usize) -> Self {
    let (jobs, queue) =
      crossbeam_channel::unbounded::<Box<dyn FnOnce() + Send>>();

    for _ in 0..threads {
      let queue = queue.clone();

      thread::spawn(move || {
        for job in queue {
          job();
        }
      });
    }

    let (sender, receiver) = crossbeam_channel::unbounded();

    Self {
      jobs,
      receiver,
      sender,
    }
  }

  pub(crate) fn receiver(&self) -> &Receiver<lsp_server::Response> {
    &self.receiver
  }

  pub(crate) fn spawn(
    &self,
    id: lsp_server::RequestId,
    task: impl FnOnce() -> lsp_server::Response + Send + 'static,
  ) {
    let sender = self.sender.clone();

    let job = move || {
      let response = panic::catch_unwind(AssertUnwindSafe(task))
        .unwrap_or_else(|_| {
          lsp_server::Response::new_err(
            id,
            lsp_server::ErrorCode::InternalError as i32,
            "request handler panicked".into(),
          )
        });

      sender.send(response).ok();
    };

    self.jobs.send(Box::new(job)).ok();
  }
}
