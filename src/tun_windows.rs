//! Windows stand-in for the TUN module.
//!
//! The upstream kernel only speaks Linux TUN (`/dev/net/tun`, ioctl TUNSETIFF,
//! `ip route`/`ip rule`), so TUN mode and the TPROXY listeners are not
//! available on Windows. Everything else in the core — HTTP/SOCKS/mixed
//! inbounds, DNS, rules, proxy groups and the REST API — runs unchanged.
//!
//! Keeping the same public surface (`Tun::{update, close}`) lets the rest of
//! the code compile without touching it: enabling `tun:` on Windows logs a
//! clear warning once instead of failing at link time.

use std::net::SocketAddr;
use std::sync::Arc;

use tracing::warn;

use crate::conn::ConnectionManager;
use crate::config::MiemieConfig;

/// The TUN of the core. On Windows there is none.
#[derive(Default)]
pub struct Tun {
    warned: bool,
}

impl Tun {
    /// Have the TUN `config` asks for, or none. On Windows a requested TUN is
    /// logged and skipped: there is no `/dev/net/tun` to open.
    pub async fn update(&mut self, config: &MiemieConfig, _conn_manager: &Arc<ConnectionManager>) {
        if config.tun.enable && !self.warned {
            self.warned = true;
            warn!(
                "tun.enable is not supported on Windows in this fork; \
                 use the mixed/http/socks ports instead"
            );
        }
    }

    /// Take the TUN down. Nothing to do on Windows.
    pub async fn close(&mut self) {}
}

/// TPROXY UDP listener stand-in: Windows has no `IP_RECVORIGDSTADDR`.
pub async fn run_tproxy_udp_listener(
    _addr: SocketAddr,
    _conn_manager: Arc<ConnectionManager>,
) -> anyhow::Result<()> {
    Err(anyhow::anyhow!(
        "tproxy/redir UDP listeners are not supported on Windows"
    ))
}
