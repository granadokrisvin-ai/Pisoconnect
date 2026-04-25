#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessToken {
    pub user: Address,
    pub duration_minutes: u32,
    pub issued_at: u64,
    pub access_code: String,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    ActiveToken(Address),
    MaintenanceFund,
    RouterApiEndpoint,
    HostAddress,
}

#[contract]
pub struct PisoConnectContract;

#[contractimpl]
impl PisoConnectContract {
    const MAINTENANCE_SHARE_BPS: u32 = 2000; // 20%
    const HOST_SHARE_BPS: u32 = 3000;        // 30%
    const ACCESS_DURATION_MINUTES: u32 = 60;

    /// Initialize contract with router API endpoint and host address
    pub fn initialize(env: Env, router_api: String, host: Address) {
        env.storage().instance().set(&DataKey::RouterApiEndpoint, &router_api);
        env.storage().instance().set(&DataKey::HostAddress, &host);
        env.storage().instance().set(&DataKey::MaintenanceFund, &0u128);
    }

    /// Buy access token - sends USDC, triggers router unlock
    pub fn buy_access(env: Env, user: Address, payment_amount: u128) -> AccessToken {
        user.require_auth();
        
        // Calculate maintenance share (20%)
        let maintenance_share = payment_amount * Self::MAINTENANCE_SHARE_BPS as u128 / 10000;
        
        // Update maintenance fund
        let current_fund: u128 = env.storage().instance().get(&DataKey::MaintenanceFund).unwrap_or(0);
        env.storage().instance().set(&DataKey::MaintenanceFund, &(current_fund + maintenance_share));
        
        // Generate unique access code
        let timestamp = env.ledger().timestamp();
        let user_str = user.to_string();
        let access_code = String::from_str(&env, &format!("PISO-{}-{}", timestamp, user_str));
        
        // Create access token record
        let token = AccessToken {
            user: user.clone(),
            duration_minutes: Self::ACCESS_DURATION_MINUTES,
            issued_at: timestamp,
            access_code: access_code.clone(),
        };
        
        // Store active token for user
        env.storage().instance().set(&DataKey::ActiveToken(user.clone()), &token);
        
        token
    }
    
    /// Verify if an access token is still valid
    pub fn verify_token(env: Env, user: Address, code: String) -> bool {
        let token_record: AccessToken = match env.storage().instance().get(&DataKey::ActiveToken(user.clone())) {
            Some(t) => t,
            None => return false,
        };
        
        // Check if code matches
        if token_record.access_code != code {
            return false;
        }
        
        // Check if still within 60 minutes
        let current_time = env.ledger().timestamp();
        let expiry = token_record.issued_at + (token_record.duration_minutes as u64 * 60);
        
        current_time <= expiry
    }
    
    /// Get current maintenance fund balance
    pub fn get_maintenance_fund(env: Env) -> u128 {
        env.storage().instance().get(&DataKey::MaintenanceFund).unwrap_or(0)
    }
    
    /// Withdraw maintenance funds (host-only)
    pub fn withdraw_maintenance(env: Env, host: Address, amount: u128) {
        host.require_auth();
        let stored_host: Address = env.storage().instance().get(&DataKey::HostAddress).unwrap();
        if host != stored_host {
            panic!("only host can withdraw");
        }
        
        let current: u128 = env.storage().instance().get(&DataKey::MaintenanceFund).unwrap_or(0);
        if amount > current {
            panic!("insufficient funds");
        }
        
        env.storage().instance().set(&DataKey::MaintenanceFund, &(current - amount));
    }
    
    /// Get router endpoint
    pub fn get_router_endpoint(env: Env) -> String {
        env.storage().instance().get(&DataKey::RouterApiEndpoint).unwrap()
    }
    
    /// Get host address
    pub fn get_host_address(env: Env) -> Address {
        env.storage().instance().get(&DataKey::HostAddress).unwrap()
    }
}