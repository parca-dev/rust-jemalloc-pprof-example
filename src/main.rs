use axum::{Router, http::StatusCode, response::IntoResponse, routing::get};
use std::thread;
use std::time::Duration;
use tokio::runtime::Runtime;

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[cfg(not(target_env = "msvc"))]
#[unsafe(export_name = "malloc_conf")]
pub static malloc_conf: &[u8] = b"prof:true,prof_active:true,lg_prof_sample:19\0";

fn leak(nb: usize) {
    let mut buf = vec![0u8; nb];
    let mut i = 0;
    while i < nb {
        buf[i] = 42;
        i += 4096;
    }
    std::mem::forget(buf);
}

fn a() {
    leak(1000000);
}

fn b() {
    leak(500000);
    a();
}

fn c() {
    leak(250000);
    b();
}

fn d() {
    leak(125000);
    c();
}

async fn handle_get_heap() -> Result<impl IntoResponse, (StatusCode, String)> {
    let mut prof_ctl = jemalloc_pprof::PROF_CTL
        .as_ref()
        .ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "Profiling not available".to_string(),
        ))?
        .lock()
        .await;

    let pprof = prof_ctl
        .dump_pprof()
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    Ok(pprof)
}

fn main() {
    let app = Router::new().route("/debug/pprof/heap", get(handle_get_heap));

    let rt = Runtime::new().unwrap();

    rt.spawn(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
            .await
            .expect("Failed to bind to port 3000");
        axum::serve(listener, app).await.expect("Server failed");
    });

    loop {
        d();
        thread::sleep(Duration::from_secs(1));
    }
}
