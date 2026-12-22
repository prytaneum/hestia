use std::io;
use std::path::PathBuf;

use api::stats::{Capacity, MachineStats, ServerStats, ServerUsage, Stats};
use chrono::Utc;
use minecraft::process::RunningMarker;
use minecraft::server::ServerProcess;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::DaemonError;

const MIB: u64 = 1024 * 1024;

pub struct Sampler {
    system: System,
    home: PathBuf,
}

impl Sampler {
    pub fn new(home: PathBuf) -> Result<Self, DaemonError> {
        let system = System::new()
            .map_err(|error| DaemonError::io("system information")(io::Error::other(error)))?;
        Ok(Self { system, home })
    }

    pub fn sample(&mut self, servers: Vec<ServerProcess>) -> Stats {
        let pids: Vec<Pid> = servers
            .iter()
            .filter_map(|server| server.process.as_ref())
            .map(|process| Pid::from_u32(process.pid))
            .collect();
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage(),
        );
        Stats {
            time: Utc::now(),
            machine: self.machine(),
            servers: servers
                .into_iter()
                .map(|server| ServerStats {
                    id: server.id,
                    name: server.name,
                    usage: server.process.and_then(|process| self.usage(&process)),
                })
                .collect(),
        }
    }

    fn machine(&self) -> MachineStats {
        let disk = storage::usage::space(&self.home)
            .inspect_err(|error| tracing::debug!(%error, "disk space unavailable"))
            .ok();
        MachineStats {
            cpu: self.system.global_cpu_usage(),
            cores: self.cores(),
            memory: Capacity {
                used: self.system.used_memory(),
                total: self.system.total_memory(),
            },
            disk: disk.map(|space| Capacity {
                used: space.total.saturating_sub(space.available),
                total: space.total,
            }),
        }
    }

    fn usage(&self, marker: &RunningMarker) -> Option<ServerUsage> {
        let process = self.system.process(Pid::from_u32(marker.pid))?;
        let io = process.disk_usage();
        Some(ServerUsage {
            cpu: process.cpu_usage() / f32::from(self.cores()),
            memory: process.memory(),
            memory_max: marker.memory_max.map(|mib| u64::from(mib) * MIB),
            block_read: io.total_read_bytes,
            block_written: io.total_written_bytes,
        })
    }

    fn cores(&self) -> u16 {
        u16::try_from(self.system.cpus().len())
            .unwrap_or(u16::MAX)
            .max(1)
    }
}
