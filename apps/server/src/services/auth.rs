use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use subtle::ConstantTimeEq;
use uuid::Uuid;

use super::lock;
use crate::{config::PIN_LENGTH, domain::device::Device, error::AppError};

const MAX_FAILED_ATTEMPTS: u32 = 5;
const LOCKOUT: Duration = Duration::from_secs(60);
const SESSION_LIFETIME: Duration = Duration::from_secs(12 * 60 * 60);
const PIN_RANGE: u64 = 10_u64.pow(PIN_LENGTH as u32);

struct Session {
    device: Device,
    created_at: Instant,
}

struct FailedAttempts {
    count: u32,
    last_at: Instant,
}

/// Exchanges the PIN for sessions and limits attempts per IP.
pub struct AuthService {
    pin: String,
    sessions: Mutex<HashMap<String, Session>>,
    failures: Mutex<HashMap<IpAddr, FailedAttempts>>,
}

impl AuthService {
    pub fn new(pin: String) -> Self {
        Self {
            pin,
            sessions: Mutex::default(),
            failures: Mutex::default(),
        }
    }

    /// Returns the secret session token and the device that was created.
    pub fn login(&self, pin: &str, device_name: &str, ip: IpAddr) -> Result<(String, Device), AppError> {
        self.verify_pin(pin, ip)?;

        // Two v4 UUIDs provide 244 bits from the secure system generator.
        let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let device = Device::new(device_name);
        let session = Session {
            device: device.clone(),
            created_at: Instant::now(),
        };

        let mut sessions = lock(&self.sessions);
        sessions.retain(|_, session| session.created_at.elapsed() < SESSION_LIFETIME);
        sessions.insert(token.clone(), session);
        Ok((token, device))
    }

    pub fn authenticate(&self, token: &str) -> Result<Device, AppError> {
        lock(&self.sessions)
            .get(token)
            .filter(|session| session.created_at.elapsed() < SESSION_LIFETIME)
            .map(|session| session.device.clone())
            .ok_or(AppError::Unauthorized)
    }

    /// Checks and records under the same lock, so that simultaneous requests
    /// cannot exceed the limit.
    fn verify_pin(&self, pin: &str, ip: IpAddr) -> Result<(), AppError> {
        let mut failures = lock(&self.failures);
        failures.retain(|_, attempts| attempts.last_at.elapsed() < LOCKOUT);

        if failures
            .get(&ip)
            .is_some_and(|attempts| attempts.count >= MAX_FAILED_ATTEMPTS)
        {
            return Err(AppError::TooManyAttempts);
        }
        if bool::from(pin.as_bytes().ct_eq(self.pin.as_bytes())) {
            failures.remove(&ip);
            return Ok(());
        }
        let attempts = failures.entry(ip).or_insert(FailedAttempts {
            count: 0,
            last_at: Instant::now(),
        });
        attempts.count += 1;
        attempts.last_at = Instant::now();
        tracing::warn!(%ip, attempts = attempts.count, "Incorrect PIN");
        Err(AppError::InvalidPin)
    }
}

pub fn generate_pin() -> Result<String, getrandom::Error> {
    let number = getrandom::u64()? % PIN_RANGE;
    Ok(format!("{number:0PIN_LENGTH$}"))
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    const PIN: &str = "123456";
    const WRONG_PIN: &str = "000000";
    const ATTACKER: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 66));
    const PHONE: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20));

    #[test]
    fn issues_a_session_only_for_the_right_pin() {
        let auth = AuthService::new(PIN.to_owned());
        assert!(matches!(
            auth.login(WRONG_PIN, "x", PHONE),
            Err(AppError::InvalidPin)
        ));

        let (token, device) = auth.login(PIN, "Pixel", PHONE).unwrap();
        assert_eq!(auth.authenticate(&token).unwrap(), device);
        assert!(matches!(auth.authenticate("other"), Err(AppError::Unauthorized)));
    }

    #[test]
    fn locks_out_only_the_offending_address() {
        let auth = AuthService::new(PIN.to_owned());
        for _ in 0..MAX_FAILED_ATTEMPTS {
            assert!(matches!(
                auth.login(WRONG_PIN, "x", ATTACKER),
                Err(AppError::InvalidPin)
            ));
        }
        assert!(matches!(
            auth.login(PIN, "x", ATTACKER),
            Err(AppError::TooManyAttempts)
        ));
        assert!(auth.login(PIN, "x", PHONE).is_ok());
    }

    #[test]
    fn generated_pins_have_a_fixed_length() {
        for _ in 0..50 {
            let pin = generate_pin().unwrap();
            assert!(
                pin.len() == PIN_LENGTH && pin.bytes().all(|b| b.is_ascii_digit()),
                "{pin}"
            );
        }
    }
}
