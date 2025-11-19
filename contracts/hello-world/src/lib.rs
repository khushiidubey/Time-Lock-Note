#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Map, String};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Create time-locked note
    pub fn create_note(env: Env, note_id: String, content: String) {
        let key = symbol_short!("notes");
        let mut notes_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        notes_map.set(note_id.clone(), content);
        env.storage().instance().set(&key, &notes_map);
    }

    // Get note
    pub fn get_note(env: Env, note_id: String) -> String {
        let key = symbol_short!("notes");
        let notes_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        notes_map.get(note_id).unwrap_or(String::from_str(&env, ""))
    }
}
