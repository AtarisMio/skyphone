use std::future::Future;

#[cfg(unix)]
pub(crate) async fn sigterm_future() -> std::io::Result<impl Future<Output = ()> + Send> {
    let mut sig = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    Ok(async move {
        let _ = sig.recv().await;
    })
}

#[cfg(not(unix))]
pub(crate) async fn sigterm_future() -> std::io::Result<impl Future<Output = ()> + Send> {
    Ok(std::future::pending::<()>())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShutdownKind {
    SigInt,
    SigTerm,
}

pub(crate) async fn shutdown_future() -> std::io::Result<impl Future<Output = ShutdownKind> + Send>
{
    let mut sigint = Box::pin(tokio::signal::ctrl_c());
    std::future::poll_fn(|cx| {
        let _ = sigint.as_mut().poll(cx);
        std::task::Poll::Ready(())
    })
    .await;
    let mut sigterm = Box::pin(sigterm_future().await?);
    Ok(async move {
        tokio::select! {
            _ = &mut sigint => ShutdownKind::SigInt,
            _ = &mut sigterm => ShutdownKind::SigTerm,
        }
    })
}
