use anchor_lang::prelude::*;
use std::str::FromStr;

pub fn is_native_mint(key: &Pubkey) -> bool {
    let key_from_str = Pubkey::from_str("So11111111111111111111111111111111111111112");
    if key_from_str.is_ok() {
        return key_from_str.unwrap().eq(key);
    } else {
        return false;
    }
}
