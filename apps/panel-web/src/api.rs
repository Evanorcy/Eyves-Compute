// SPDX-License-Identifier: Apache-2.0

//! View models and the data layer.
//!
//! The panel talks to two API generations at once: 331 legacy routes
//! (`internal/server/server.go:116 setupRoutes`, 341 `HandleFunc` registrations)
//! and 222 v2 routes (`internal/api/apiv2_routes.rs` equivalent,
//! `registerV2` → `v2Routes` map). `contracts/route-table-v2.csv` is the machine
//! readable copy and the OpenAPI document at `GET /api/v2/openapi.json`
//! (`internal/api/apiv2_openapi.go:457`) is generated from the same table, so the
//! request/response types below are meant to be generated, not hand-written.
//! Until RT-12 (docs cover only 20 of 222 endpoints) is closed, `mock` is the
//! default so the shell can be developed and screenshotted without a backend.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstanceStatus {
    Running,
    Stopped,
    Starting,
    Building,
    Error,
}

impl InstanceStatus {
    pub fn pill_class(self) -> &'static str {
        match self {
            Self::Running => "pill ok",
            Self::Stopped => "pill idle",
            Self::Starting => "pill info",
            Self::Building => "pill warn",
            Self::Error => "pill err",
        }
    }

    /// i18n key. Statuses are the one enum the legacy UI renders through
    /// `i18n.ts`, so the mapping has to stay exhaustive.
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Running => "st.running",
            Self::Stopped => "st.stopped",
            Self::Starting => "st.starting",
            Self::Building => "st.building",
            Self::Error => "st.error",
        }
    }

    /// Statuses that must animate (a live dot) rather than sit static.
    pub fn is_transitional(self) -> bool {
        matches!(self, Self::Starting | Self::Building)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub status: InstanceStatus,
    pub virt: Virt,
    pub node: String,
    pub ipv4: String,
    pub vcpu: f64,
    pub ram_mb: u32,
    pub disk_gb: u32,
    pub cpu_pct: f64,
    pub mem_pct: f64,
    pub created_us: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Virt {
    Lxc,
    Kvm,
}

impl Virt {
    pub fn label(self) -> &'static str {
        match self {
            Self::Lxc => "LXC",
            Self::Kvm => "KVM",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskRow {
    pub id: String,
    pub kind: String,
    pub target: String,
    pub progress: u8,
    pub status: InstanceStatus,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kpi {
    pub label_key: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub decimals: u8,
    pub delta_pct: f64,
    pub series: Vec<f64>,
}

/// The data source the pages talk to.
pub trait DataSource {
    fn instances(&self) -> Vec<Instance>;
    fn tasks(&self) -> Vec<TaskRow>;
    fn kpis(&self) -> Vec<Kpi>;
    fn series_for(&self, id: &str) -> Vec<f64>;
}

#[cfg(feature = "mock")]
pub use mock::Mock;

#[cfg(feature = "mock")]
mod mock {
    use super::*;

    pub struct Mock;

    /// Deterministic pseudo-random walk: no RNG dependency, so screenshots of the
    /// demo are stable across rebuilds and the sparkline shape is reviewable.
    fn walk(seed: u64, n: usize, lo: f64, hi: f64) -> Vec<f64> {
        let mut v = Vec::with_capacity(n);
        let mut x = seed as f64;
        for _ in 0..n {
            x = (x * 1103515245.0 + 12345.0).rem_euclid(2147483648.0);
            v.push(lo + (x / 2147483648.0) * (hi - lo));
        }
        v
    }

    impl DataSource for Mock {
        fn instances(&self) -> Vec<Instance> {
            let spec = [
                ("web-cn-01", InstanceStatus::Running, Virt::Lxc, "node-sh-01", "10.20.4.11", 2.0, 2048, 40),
                ("web-cn-02", InstanceStatus::Running, Virt::Lxc, "node-sh-01", "10.20.4.12", 2.0, 2048, 40),
                ("pg-primary", InstanceStatus::Running, Virt::Kvm, "node-sh-03", "10.20.4.31", 8.0, 16384, 320),
                ("pg-replica", InstanceStatus::Building, Virt::Kvm, "node-sh-04", "-", 8.0, 16384, 320),
                ("edge-eu-01", InstanceStatus::Starting, Virt::Lxc, "node-fra-02", "10.31.2.9", 1.0, 1024, 20),
                ("win-gfx-01", InstanceStatus::Running, Virt::Kvm, "node-sh-05", "10.20.9.77", 16.0, 65536, 800),
                ("ci-runner-07", InstanceStatus::Stopped, Virt::Lxc, "node-sh-02", "-", 4.0, 8192, 100),
                ("redis-cache", InstanceStatus::Error, Virt::Lxc, "node-sh-01", "10.20.4.55", 2.0, 4096, 20),
                ("backup-vault", InstanceStatus::Running, Virt::Kvm, "node-sjo-01", "10.44.1.4", 4.0, 8192, 2048),
                ("k8s-worker-3", InstanceStatus::Running, Virt::Kvm, "node-sh-03", "10.20.4.73", 12.0, 24576, 400),
            ];
            spec.iter()
                .enumerate()
                .map(|(i, (name, st, virt, node, ip, cpu, ram, disk))| Instance {
                    id: format!("ins-{:0>4}", i + 1),
                    name: (*name).to_string(),
                    status: *st,
                    virt: *virt,
                    node: (*node).to_string(),
                    ipv4: (*ip).to_string(),
                    vcpu: *cpu,
                    ram_mb: *ram,
                    disk_gb: *disk,
                    cpu_pct: walk(i as u64 + 7, 1, 4.0, 92.0)[0],
                    mem_pct: walk(i as u64 + 31, 1, 12.0, 88.0)[0],
                    created_us: 1_798_040_527_000_000 - (i as i64 + 3) * 86_400_000_000 * 11,
                })
                .collect()
        }

        fn tasks(&self) -> Vec<TaskRow> {
            vec![
                TaskRow { id: "tsk-9012".into(), kind: "create".into(), target: "pg-replica".into(), progress: 62, status: InstanceStatus::Building, message: "正在写入磁盘镜像".into() },
                TaskRow { id: "tsk-9011".into(), kind: "start".into(), target: "edge-eu-01".into(), progress: 88, status: InstanceStatus::Starting, message: "等待 DHCP 租约".into() },
                TaskRow { id: "tsk-9010".into(), kind: "backup".into(), target: "backup-vault".into(), progress: 31, status: InstanceStatus::Running, message: "增量快照 3/9".into() },
                TaskRow { id: "tsk-9009".into(), kind: "migrate".into(), target: "k8s-worker-3".into(), progress: 5, status: InstanceStatus::Error, message: "目标节点存储池容量不足".into() },
            ]
        }

        fn kpis(&self) -> Vec<Kpi> {
            vec![
                Kpi { label_key: "kpi.running", value: 248.0, unit: "", decimals: 0, delta_pct: 4.2, series: walk(11, 24, 210.0, 255.0) },
                Kpi { label_key: "kpi.cpu", value: 61.4, unit: "%", decimals: 1, delta_pct: -2.8, series: walk(23, 24, 40.0, 78.0) },
                Kpi { label_key: "kpi.mem", value: 3.42, unit: "TiB", decimals: 2, delta_pct: 1.1, series: walk(37, 24, 2.9, 3.7) },
                Kpi { label_key: "kpi.net", value: 812.0, unit: "Mbps", decimals: 0, delta_pct: 12.6, series: walk(53, 24, 420.0, 980.0) },
            ]
        }

        fn series_for(&self, id: &str) -> Vec<f64> {
            let seed = id
                .bytes()
                .fold(0u64, |a, b| a.wrapping_mul(131).wrapping_add(u64::from(b)));
            walk(seed, 48, 5.0, 95.0)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn mock_corpus_is_shaped_like_production() {
            let m = Mock;
            let v = m.instances();
            assert_eq!(v.len(), 10);
            assert!(v.iter().all(|i| !v.iter().any(|j| j.id == i.id && j.name != i.name)));
            let ids: std::collections::HashSet<_> = v.iter().map(|i| &i.id).collect();
            assert_eq!(ids.len(), v.len(), "duplicate instance ids");
            assert!(v.iter().all(|i| i.ram_mb > 0 && i.disk_gb > 0));
            // At least one transitional and one terminal status so both pill
            // branches get rendered by the demo.
            assert!(v.iter().any(|i| i.status.is_transitional()));
            assert!(v.iter().any(|i| i.status == InstanceStatus::Error));
            assert!(m.kpis().iter().all(|k| k.series.len() == 24));
        }

        #[test]
        fn walk_is_deterministic_and_bounded() {
            let a = walk(7, 40, 10.0, 90.0);
            let b = walk(7, 40, 10.0, 90.0);
            assert_eq!(a, b, "walk must not depend on a hidden seed");
            assert!(a.iter().all(|v| (10.0..=90.0).contains(v)));
            assert_ne!(walk(7, 8, 0.0, 1.0), walk(8, 8, 0.0, 1.0));
        }
    }
}

/// Live client. Only compiled for the browser build: it goes through
/// `web_sys::Request`, which is what the CSP and cookie policy allow.
#[cfg(all(target_arch = "wasm32", not(feature = "mock")))]
pub mod http {
    use super::*;

    /// Thin fetch wrapper that obeys contract F-1: the API base comes from the
    /// server-injected `window.__EYVES_ADMIN_PATH_VALUE__`, never a literal.
    pub struct Client {
        pub base: String,
        pub nonce: Option<String>,
    }

    impl Client {
        pub async fn list_instances(&self) -> Result<Vec<Instance>, String> {
            let url = format!("{}/api/v2/instances", self.base);
            let text = get_json(&url).await?;
            serde_json::from_str(&text).map_err(|e| e.to_string())
        }
    }

    async fn get_json(url: &str) -> Result<String, String> {
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;
        use web_sys::{RequestInit, Response, Window};

        let window: Window = web_sys::window().ok_or("no window")?;
        let mut opts = RequestInit::new();
        opts.method("GET");
        opts.credentials(web_sys::RequestCredentials::Include);
        let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(|e| format!("{e:?}"))?;
        req.headers()
            .append("Accept", "application/json")
            .map_err(|e| format!("{e:?}"))?;
        let resp = JsFuture::from(window.fetch_with_request(&req))
            .await
            .map_err(|e| format!("{e:?}"))?;
        let resp: Response = resp.dyn_into().map_err(|_| "bad response".to_string())?;
        if !resp.ok() {
            return Err(format!("HTTP {}", resp.status()));
        }
        let body = JsFuture::from(resp.text().map_err(|e| format!("{e:?}"))?)
            .await
            .map_err(|e| format!("{e:?}"))?;
        Ok(body.as_string().unwrap_or_default())
    }
}
