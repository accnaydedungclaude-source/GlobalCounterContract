#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol};

// We create a constant key to look up our counter in the storage
const COUNTER_KEY: Symbol = symbol_short!("COUNT");

#[contract]
pub struct GlobalCounterContract;

#[contractimpl]
impl GlobalCounterContract {
    
    // Function to increase the counter by 1
    pub fn increment(env: Env) -> u32 {
        // Fetch the current count. Notice we use `instance()` instead of `persistent()`
        let mut current_count: u32 = env.storage().instance().get(&COUNTER_KEY).unwrap_or(0);
        
        // Add 1 to the count
        current_count += 1;

        // Save the new count back to the blockchain
        env.storage().instance().set(&COUNTER_KEY, &current_count);

        // Return the new number so the person calling it can see the result immediately
        current_count
    }

    // Function to just look at the current count without changing it
    pub fn get_current(env: Env) -> u32 {
        env.storage().instance().get(&COUNTER_KEY).unwrap_or(0)
    }
}