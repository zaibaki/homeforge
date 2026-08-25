use homeforge_common::{NodeRole, NodeTelemetry};
use std::fs;

pub struct SystemCollector {
    pub node_id: String,
    pub hostname: String,
    pub role: NodeRole,
    pub max_capacity: usize,
}

impl SystemCollector {
    pub fn new(node_id: String, role: NodeRole, max_capacity: usize) -> Self {
        let hostname = fs::read_to_string("/etc/hostname")
            .unwrap_or_else(|_| "unknown-node".into())
            .trim()
            .to_string();

        Self {
            node_id,
            hostname,
            role,
            max_capacity,
        }
    }

    /// Read Linux procfs to gather real-time hardware telemetry
    pub fn collect(&self, running_workers: usize) -> NodeTelemetry {
        let (mem_total, mem_avail) = self.read_meminfo();
        let mem_used = mem_total.saturating_sub(mem_avail);
        let (load_1m, cpu_count) = self.read_loadavg();
        let temperature = self.read_thermal();

        NodeTelemetry {
            node_id: self.node_id.clone(),
            hostname: self.hostname.clone(),
            role: self.role.clone(),
            cpu_count,
            cpu_load_avg_1m: load_1m,
            memory_total_mb: mem_total,
            memory_used_mb: mem_used,
            memory_available_mb: mem_avail,
            temperature_celsius: temperature,
            running_workers,
            max_worker_capacity: self.max_capacity,
            timestamp: chrono::Utc::now(),
        }
    }

    fn read_meminfo(&self) -> (u64, u64) {
        let mut total_kb = 0u64;
        let mut avail_kb = 0u64;

        if let Ok(content) = fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if line.starts_with("MemTotal:") {
                    if let Some(val) = extract_kb(line) {
                        total_kb = val;
                    }
                } else if line.starts_with("MemAvailable:") {
                    if let Some(val) = extract_kb(line) {
                        avail_kb = val;
                    }
                }
            }
        }

        // Fallback default if not on Linux or reading failed
        if total_kb == 0 {
            total_kb = 4096 * 1024; // Default 4GB
            avail_kb = 2048 * 1024;
        }

        (total_kb / 1024, avail_kb / 1024)
    }

    fn read_loadavg(&self) -> (f32, usize) {
        let cpus = num_cpus();
        if let Ok(content) = fs::read_to_string("/proc/loadavg") {
            if let Some(first) = content.split_whitespace().next() {
                if let Ok(val) = first.parse::<f32>() {
                    return (val, cpus);
                }
            }
        }
        (0.1, cpus)
    }

    fn read_thermal(&self) -> Option<f32> {
        // Read from standard linux sysfs thermal class
        if let Ok(content) = fs::read_to_string("/sys/class/thermal/thermal_zone0/temp") {
            if let Ok(val) = content.trim().parse::<f32>() {
                return Some(val / 1000.0);
            }
        }
        None
    }
}

fn extract_kb(line: &str) -> Option<u64> {
    line.split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u64>().ok())
}

fn num_cpus() -> usize {
    if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
        let count = content
            .lines()
            .filter(|l| l.starts_with("processor"))
            .count();
        if count > 0 {
            return count;
        }
    }
    1
}
