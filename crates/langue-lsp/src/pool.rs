use super::*;

type Job = Box<dyn FnOnce() + Send>;

enum Workers {
  Inline,
  Threads(Sender<Job>),
}

pub(crate) struct Pool {
  receiver: Receiver<lsp_server::Response>,
  sender: Sender<lsp_server::Response>,
  workers: Workers,
}

impl Pool {
  pub(crate) fn inline() -> Self {
    Self::with_workers(Workers::Inline)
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

    match &self.workers {
      Workers::Inline => job(),
      Workers::Threads(jobs) => {
        jobs.send(Box::new(job)).ok();
      }
    }
  }

  pub(crate) fn threads(threads: usize) -> Self {
    let (jobs, queue) = crossbeam_channel::unbounded::<Job>();

    for _ in 0..threads {
      let queue = queue.clone();

      thread::spawn(move || {
        for job in queue {
          job();
        }
      });
    }

    Self::with_workers(Workers::Threads(jobs))
  }

  fn with_workers(workers: Workers) -> Self {
    let (sender, receiver) = crossbeam_channel::unbounded();

    Self {
      receiver,
      sender,
      workers,
    }
  }
}
