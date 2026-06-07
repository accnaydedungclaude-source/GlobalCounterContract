# GlobalCounterContract

## Description
A decentralized application (dApp) built on the Stellar network using Soroban smart contracts. This project implements a global, shared counter, demonstrating fundamental on-chain state management. It ensures that the counter's state is permanently recorded, tamper-proof, and easily readable by anyone without relying on a centralized database.

## Features
- **Increment Counter:** Users can invoke the contract to securely increase the global tally by 1.
- **Verify State:** Anyone can independently query the contract to view the current count without altering the blockchain state.
# Contract
*Contract Link:* 
https://stellar.expert/explorer/testnet/tx/d88dc0e2fe8746d05e2840ed0c6d998fe8a3b3aaf3490d13b6db6923f11e9253

*Contract Screenshots:*

Deploy Contract:
<img width="1919" height="924" alt="Screenshot from 2026-06-07 20-43-54" src="https://github.com/user-attachments/assets/507d5e32-cf16-4a9b-998f-ebfdbcb5accf" />

Invoke Contract:
<img width="1919" height="924" alt="Screenshot from 2026-06-07 20-44-14" src="https://github.com/user-attachments/assets/6eac402b-8cba-4802-8058-6153a0479a0a" />



(Note: Drag and drop or paste your screenshots directly into the GitHub editor to automatically generate the image links)

## Future Scopes
- Implement an access control system (`require_auth`) to restrict who is allowed to increment the counter.
- Develop a full-stack frontend interface where users can connect their Freighter wallets to interact with the counter visually.
- Expand the contract to track independent, isolated counters tied to individual user wallet addresses using `persistent()` storage instead of `instance()` storage.
