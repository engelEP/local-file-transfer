use std::{
    fs, io,
    net::{IpAddr, Ipv4Addr},
};

const KERNEL_RELEASE_PATH: &str = "/proc/sys/kernel/osrelease";
const WSL_KERNEL_MARKER: &str = "microsoft";

/// Container interfaces: never reachable from the Wi-Fi.
const VIRTUAL_INTERFACE_PREFIXES: [&str; 4] = ["lo", "docker", "br-", "veth"];

/// Addresses where other devices might find this computer.
pub fn lan_addresses() -> io::Result<Vec<Ipv4Addr>> {
    let addresses = if_addrs::get_if_addrs()?
        .into_iter()
        .filter(|interface| {
            !VIRTUAL_INTERFACE_PREFIXES
                .iter()
                .any(|prefix| interface.name.starts_with(prefix))
        })
        .filter_map(|interface| match interface.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .collect();
    Ok(addresses)
}

/// Whether the IP belongs to this computer or to a local network.
pub fn is_local_network(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
    }
}

pub fn is_wsl() -> bool {
    fs::read_to_string(KERNEL_RELEASE_PATH)
        .is_ok_and(|release| release.to_lowercase().contains(WSL_KERNEL_MARKER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_local_from_public_addresses() {
        for local in [
            "127.0.0.1",
            "192.168.1.20",
            "10.0.0.5",
            "172.16.3.1",
            "::1",
            "fe80::1",
            "::ffff:192.168.1.2",
        ] {
            assert!(is_local_network(local.parse().unwrap()), "{local}");
        }
        for public in ["8.8.8.8", "172.32.0.1", "2001:4860:4860::8888", "::ffff:8.8.8.8"] {
            assert!(!is_local_network(public.parse().unwrap()), "{public}");
        }
    }
}
