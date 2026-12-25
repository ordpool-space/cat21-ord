// CAT-21 😺 - START
//! Concurrency limit and request timeout for the public HTTP server.
//!
//! Every index read in ord's handlers runs synchronously inside
//! `task::block_in_place`, so each request in flight holds a thread, and
//! without a bound a burst of expensive requests grows the runtime's thread
//! pool until thread creation fails. This layer bounds that:
//!
//! - At most `max_concurrent` requests run at a time and at most `max_queued`
//!   wait for a slot; every request beyond that is refused at once with
//!   `503 Service Unavailable` and `Retry-After`, so an overloaded server
//!   answers instead of holding connections open.
//! - A request not answered within `timeout`, waiting time included, gets
//!   `504 Gateway Timeout`.
//!
//! tower's `Timeout` cannot do the second part: it polls the inner future,
//! and a handler inside `block_in_place` does not return from that poll until
//! its synchronous work is done, so the deadline is only checked after the
//! slow response is already there. The handler therefore runs in its own
//! task, and the connection waits on that task with the deadline. A timed-out
//! handler is aborted; synchronous work that is already running cannot be
//! interrupted and finishes in the background, still holding its slot, so the
//! bound on concurrent work holds even for requests whose client got a 504.
//! A handler that goes over many items asks its request's `Cancelled` between
//! them and stops, so its slot is free again soon after the 504.

use {
  super::*,
  axum::{extract::State, middleware::Next},
  tokio::sync::Semaphore,
};

/// Request timeout with `--index-cat21` when `--request-timeout` is not
/// given. cat21-indexer, the consumer that reads this server most, aborts its
/// ord requests after 30 s (`FETCH_TIMEOUT_MS` in its `ord-client.service.ts`);
/// answering 504 well before that gives it a status to log instead of an
/// aborted connection.
pub(super) const CAT21_DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Concurrency limit with `--index-cat21` when `--max-concurrent-requests` is
/// not given: twice the CPU cores this process may use. Each running request
/// holds a thread doing an index read; the second slot per core keeps every
/// core busy while some reads wait on disk, because the index is larger than
/// the page cache the production host leaves it.
pub(super) fn cat21_default_max_concurrent_requests() -> usize {
  2 * thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

#[derive(Clone, Debug)]
pub(super) struct LoadLimit {
  admitted: Arc<Semaphore>,
  running: Arc<Semaphore>,
  timeout: Duration,
}

impl LoadLimit {
  /// `max_queued` defaults to `max_concurrent`, so the server admits
  /// `2 * max_concurrent` requests. cat21-indexer's sync fetches 50 cats in
  /// parallel (`BATCH_SIZE` in its `sync.service.ts`) and stops its pass at
  /// the first failed lookup; on the production host (32 running, 64 admitted)
  /// a whole batch is admitted with room left for other traffic.
  pub(super) fn new(max_concurrent: usize, max_queued: usize, timeout: Duration) -> Self {
    Self {
      admitted: Arc::new(Semaphore::new(max_concurrent.saturating_add(max_queued))),
      running: Arc::new(Semaphore::new(max_concurrent)),
      timeout,
    }
  }

  /// `(running slots, admitted requests, timeout)`, for the flag tests.
  #[cfg(test)]
  pub(super) fn limits(&self) -> (usize, usize, Duration) {
    (
      self.running.available_permits(),
      self.admitted.available_permits(),
      self.timeout,
    )
  }

  /// `Retry-After` for a 503, in whole seconds: every request admitted at the
  /// moment of refusal is answered within the timeout.
  fn retry_after(&self) -> u64 {
    let seconds = self.timeout.as_secs() + u64::from(self.timeout.subsec_nanos() > 0);
    seconds.max(1)
  }
}

/// Whether nobody waits for the answer to a request any more, because it got
/// its 504 or its client disconnected. Every request that passes the load limit
/// carries one as an extension; without a load limit it stays unset.
#[derive(Clone, Debug, Default)]
pub(super) struct Cancelled(Arc<AtomicBool>);

impl Cancelled {
  pub(super) fn is_set(&self) -> bool {
    self.0.load(atomic::Ordering::Relaxed)
  }

  fn set(&self) {
    self.0.store(true, atomic::Ordering::Relaxed);
  }

  #[cfg(test)]
  pub(super) fn already_set() -> Self {
    let cancelled = Self::default();
    cancelled.set();
    cancelled
  }

  /// Fails once the request is cancelled. A handler returns this error instead
  /// of a partial answer.
  pub(super) fn check(&self) -> ServerResult<()> {
    if self.is_set() {
      Err(ServerError::Cancelled)
    } else {
      Ok(())
    }
  }
}

/// Aborts the handler task when the connection's future is dropped: after a
/// timeout, and when the client disconnects. A task still waiting for a slot
/// gives up its place in the waiting room right away, and a handler that goes
/// over many items sees its `Cancelled` set.
struct AbortOnDrop(task::JoinHandle<Response>, Cancelled);

impl Drop for AbortOnDrop {
  fn drop(&mut self) {
    self.1.set();
    self.0.abort();
  }
}

pub(super) async fn load_limit(
  State(limit): State<LoadLimit>,
  mut request: http::Request<axum::body::Body>,
  next: Next,
) -> Response {
  let Ok(admission) = limit.admitted.clone().try_acquire_owned() else {
    let mut response = refusal(StatusCode::SERVICE_UNAVAILABLE, "server busy, retry later");
    response
      .headers_mut()
      .insert(header::RETRY_AFTER, HeaderValue::from(limit.retry_after()));
    return response;
  };

  let running = limit.running.clone();

  let cancelled = Cancelled::default();
  request.extensions_mut().insert(cancelled.clone());

  let mut handler = AbortOnDrop(
    tokio::spawn(async move {
      let _admission = admission;
      let _running = running
        .acquire_owned()
        .await
        .expect("the load limit never closes its semaphore");
      next.run(request).await
    }),
    cancelled,
  );

  match tokio::time::timeout(limit.timeout, &mut handler.0).await {
    Ok(Ok(response)) => response,
    // The task is aborted only after this function has returned, so a join
    // error here is a panic in the handler: re-raise it, as an inline
    // handler's panic would have been.
    Ok(Err(error)) => std::panic::resume_unwind(error.into_panic()),
    Err(_elapsed) => timed_out(),
  }
}

pub(super) fn timed_out() -> Response {
  refusal(StatusCode::GATEWAY_TIMEOUT, "request timed out")
}

/// The 503 and 504 carry `Access-Control-Allow-Origin: *`: they are built
/// before the router's CORS layers, and without the header a browser hides
/// the status from the page. The body holds no data, so any origin may read
/// it.
fn refusal(status: StatusCode, message: &'static str) -> Response {
  (
    status,
    [(
      header::ACCESS_CONTROL_ALLOW_ORIGIN,
      HeaderValue::from_static("*"),
    )],
    message,
  )
    .into_response()
}
// CAT-21 😺 - END
