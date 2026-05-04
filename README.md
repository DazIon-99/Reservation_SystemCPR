# ResortReserveX
Stellar-based escrow for private resort reservations

## Problem
Maria, a resort owner in Calamba, loses money due to fake bookings and cancellations.

## Solution
Guests pay deposits in USDC locked in a Soroban escrow contract, released only upon check-in.

## Timeline
- Day 1–2: Contract + tests
- Day 3–4: Simple mobile UI
- Day 5: Demo + polish

## Stellar Features Used
- USDC transfers
- Soroban smart contracts
- Trustlines

## Vision and Purpose
Reduce fraud and increase trust in informal resort booking markets.

## Prerequisites
- Rust
- Soroban CLI

## Build
soroban contract build

## Test
cargo test

## Deploy
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/resort_reserve_x.wasm

## Example Call
soroban contract invoke \
  --id <CONTRACT_ID> \
  --fn create_booking \
  --arg depositor=<ADDR1> \
  --arg owner=<ADDR2> \
  --arg amount=5000

## License
MIT