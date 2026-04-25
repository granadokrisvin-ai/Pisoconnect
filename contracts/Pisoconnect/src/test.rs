#![cfg(test)]

use soroban_sdk::{testutils::{Address as _, Ledger, LedgerInfo}, Address, Env, String};
use crate::{PisoConnectContract, PisoConnectContractClient};

#[test]
fn test_initialize() {
    let env = Env::default();
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    assert_eq!(client.get_router_endpoint(), router_api);
    assert_eq!(client.get_host_address(), host);
    assert_eq!(client.get_maintenance_fund(), 0u128);
}

#[test]
fn test_buy_access() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    let payment = 10_000_000u128;
    let token = client.buy_access(&user, &payment);
    
    assert_eq!(token.duration_minutes, 60);
    assert_eq!(token.user, user);
    assert!(token.access_code.len() > 0);
    
    // Verify maintenance fund has 20% of 10 USDC = 2 USDC
    let expected_fund = payment * 2000 / 10000;
    assert_eq!(client.get_maintenance_fund(), expected_fund);
}

#[test]
fn test_verify_valid_token() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    let token = client.buy_access(&user, &10_000_000u128);
    
    let is_valid = client.verify_token(&user, &token.access_code);
    assert!(is_valid);
}

#[test]
fn test_verify_expired_token() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    let token = client.buy_access(&user, &10_000_000u128);
    
    // Advance time by 61 minutes
    env.ledger().set(LedgerInfo::new(1000 + 3660, 12345));
    
    let is_valid = client.verify_token(&user, &token.access_code);
    assert!(!is_valid);
}

#[test]
fn test_verify_wrong_code() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    client.buy_access(&user, &10_000_000u128);
    let wrong_code = String::from_str(&env, "WRONG-CODE");
    
    let is_valid = client.verify_token(&user, &wrong_code);
    assert!(!is_valid);
}

#[test]
fn test_withdraw_maintenance() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    // Buy access - adds 2 USDC to fund
    client.buy_access(&user, &10_000_000u128);
    assert_eq!(client.get_maintenance_fund(), 2_000_000u128);
    
    // Withdraw 1 USDC
    client.withdraw_maintenance(&host, &1_000_000u128);
    assert_eq!(client.get_maintenance_fund(), 1_000_000u128);
}

#[test]
#[should_panic(expected = "only host can withdraw")]
fn test_unauthorized_withdrawal() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let attacker = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    client.buy_access(&user, &10_000_000u128);
    client.withdraw_maintenance(&attacker, &1_000_000u128);
}

#[test]
#[should_panic(expected = "insufficient funds")]
fn test_withdraw_too_much() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    client.buy_access(&user, &10_000_000u128);
    // Try to withdraw 5 USDC when only 2 USDC is available
    client.withdraw_maintenance(&host, &5_000_000u128);
}

#[test]
fn test_multiple_users() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    let token1 = client.buy_access(&user1, &10_000_000u128);
    let token2 = client.buy_access(&user2, &10_000_000u128);
    
    // Each user can only use their own token
    assert!(client.verify_token(&user1, &token1.access_code));
    assert!(client.verify_token(&user2, &token2.access_code));
    assert!(!client.verify_token(&user1, &token2.access_code));
    assert!(!client.verify_token(&user2, &token1.access_code));
}

#[test]
fn test_fund_accumulation() {
    let env = Env::default();
    env.ledger().set(LedgerInfo::new(1000, 12345));
    
    let host = Address::generate(&env);
    let router_api = String::from_str(&env, "http://test.com/api");
    
    let client = PisoConnectContractClient::new(&env, &env.register_contract(None, PisoConnectContract));
    client.initialize(&router_api, &host);
    
    // Make 5 purchases of 10 USDC each
    for i in 0..5 {
        let user = Address::generate(&env);
        client.buy_access(&user, &10_000_000u128);
    }
    
    // 5 * 2 USDC = 10 USDC total
    assert_eq!(client.get_maintenance_fund(), 10_000_000u128);
}