use std::{
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
};

use clap::Parser;

pub const DEFAULT_PORT: u16 = 8787;
pub const PIN_LENGTH: usize = 6;

const DEFAULT_HOST: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
const DEFAULT_MAX_FILE_SIZE_MIB: u64 = 200;
const DEFAULT_RETENTION_DAYS: u32 = 30;
const BYTES_PER_MIB: u64 = 1024 * 1024;
const DATA_DIR_NAME: &str = "LocalFileTransfer";

/// Transfer files between devices on the same local network.
#[derive(Debug, Parser)]
#[command(name = "local-transfer", version)]
pub struct Config {
    /// IP address to listen on.
    #[arg(long, env = "LFT_HOST", default_value_t = DEFAULT_HOST)]
    pub host: IpAddr,

    /// TCP port.
    #[arg(long, env = "LFT_PORT", default_value_t = DEFAULT_PORT)]
    pub port: u16,

    /// Address shown at startup when the detected IP is not the real one (e.g. in Docker).
    #[arg(long, env = "LFT_PUBLIC_URL")]
    pub public_url: Option<String>,

    /// Folder for received files [default: LocalFileTransfer in Downloads or the home folder].
    #[arg(long, env = "LFT_DATA_DIR")]
    data_dir: Option<PathBuf>,

    /// Maximum size per file, in MiB.
    #[arg(long, env = "LFT_MAX_FILE_SIZE_MIB", default_value_t = DEFAULT_MAX_FILE_SIZE_MIB)]
    max_file_size_mib: u64,

    /// Days to keep received files; 0 keeps them forever.
    #[arg(long, env = "LFT_RETENTION_DAYS", default_value_t = DEFAULT_RETENTION_DAYS)]
    retention_days: u32,

    /// Fixed 6-digit PIN [default: a random one at each start].
    #[arg(long, env = "LFT_PIN", hide_env_values = true, value_parser = parse_pin)]
    pub pin: Option<String>,
}

impl Config {
    pub fn max_file_size_bytes(&self) -> u64 {
        self.max_file_size_mib.saturating_mul(BYTES_PER_MIB)
    }

    pub fn retention_days(&self) -> Option<u32> {
        (self.retention_days > 0).then_some(self.retention_days)
    }

    /// The chosen folder or, by default, one inside Downloads or the home folder.
    pub fn data_dir(&self) -> Option<PathBuf> {
        self.data_dir.clone().or_else(|| {
            dirs::download_dir()
                .or_else(dirs::home_dir)
                .map(|base| base.join(DATA_DIR_NAME))
        })
    }
}

fn parse_pin(value: &str) -> Result<String, String> {
    if value.len() == PIN_LENGTH && value.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(value.to_owned())
    } else {
        Err(format!("the PIN must have {PIN_LENGTH} digits"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_six_digit_pins() {
        assert!(parse_pin("012345").is_ok());
        for invalid in ["12345", "1234567", "12a456", ""] {
            assert!(parse_pin(invalid).is_err(), "{invalid}");
        }
    }
}
