import os from 'node:os';
import fs from 'node:fs';

let prevCpuInfo = null;

function sampleCpuPercent() {
  const cpus = os.cpus();
  let idle = 0;
  let total = 0;
  for (const cpu of cpus) {
    for (const type of Object.keys(cpu.times)) {
      total += cpu.times[type];
    }
    idle += cpu.times.idle;
  }
  if (!prevCpuInfo) {
    prevCpuInfo = { idle, total };
    return 0;
  }
  const idleDiff = idle - prevCpuInfo.idle;
  const totalDiff = total - prevCpuInfo.total;
  prevCpuInfo = { idle, total };
  if (totalDiff <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((1 - idleDiff / totalDiff) * 1000) / 10));
}

function getDiskUsage(targetPath) {
  try {
    if (typeof fs.statfsSync === 'function') {
      const st = fs.statfsSync(targetPath);
      const total = st.blocks * st.bsize;
      const free = st.bavail * st.bsize;
      const used = total - free;
      return {
        totalBytes: total,
        usedBytes: used,
        freeBytes: free,
        usedPercent: total > 0 ? Math.round((used / total) * 1000) / 10 : 0
      };
    }
  } catch {
    // ignore
  }
  return null;
}

export function getSystemMetrics(workspacePath = process.cwd()) {
  const totalMem = os.totalmem();
  const freeMem = os.freemem();
  const usedMem = totalMem - freeMem;
  const cpus = os.cpus();
  const nets = os.networkInterfaces();
  const interfaces = [];
  for (const [name, addrs] of Object.entries(nets)) {
    if (!addrs) continue;
    for (const addr of addrs) {
      if (addr.family === 'IPv4' && !addr.internal) {
        interfaces.push({ name, address: addr.address, netmask: addr.netmask, mac: addr.mac });
      }
    }
  }
  const procMem = process.memoryUsage();

  return {
    timestamp: new Date().toISOString(),
    hostname: os.hostname(),
    platform: os.platform(),
    release: os.release(),
    arch: os.arch(),
    uptimeSeconds: Math.floor(os.uptime()),
    cpu: {
      model: cpus[0]?.model || 'Unknown CPU',
      cores: cpus.length,
      usagePercent: sampleCpuPercent(),
      loadAvg: os.loadavg().map((n) => Math.round(n * 100) / 100)
    },
    memory: {
      totalBytes: totalMem,
      usedBytes: usedMem,
      freeBytes: freeMem,
      usedPercent: totalMem > 0 ? Math.round((usedMem / totalMem) * 1000) / 10 : 0
    },
    disk: getDiskUsage(workspacePath),
    network: {
      interfaces
    },
    himalProcess: {
      pid: process.pid,
      nodeVersion: process.version,
      rssBytes: procMem.rss,
      heapUsedBytes: procMem.heapUsed,
      uptimeSeconds: Math.floor(process.uptime())
    }
  };
}
