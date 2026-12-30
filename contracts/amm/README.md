# VELTRIXAE constant-product pool

This single-pair Soroban AMM implements its own reserve, share, and fee accounting. It holds two fixed Stellar Asset Contracts. The Testnet route forwarder calls the immutable pool through its router interface. The same pool provides the API's bounded one-pair registry.

A deposit credits shares using the lower proportional amount and takes only the matching token amounts. A withdrawal burns the caller's shares and rounds both payouts down. A swap applies a 30 bp input fee rounded up in base units. Exact-output pricing solves for the smallest gross input that funds the output. Reserve and share amounts are capped at 10^19 base units.

The caller authorizes each deposit, withdrawal, or swap. Writes have deadlines, minimum output or share limits, and exact token balance checks. There is no admin, upgrade or emergency withdrawal. Use standard Stellar Asset Contracts on Testnet. Position storage can require restoration after inactivity. Direct donations do not create shares or enter the tracked reserves.

## Events

Each successful call publishes one event, so indexers and explorers can follow the pool without inferring activity from token transfers. Failed calls publish nothing. Amounts are `i128` base units, and `reserve_a` and `reserve_b` are the reserves after the call.

| Topics | Data |
| --- | --- |
| `"deposit"`, owner | `(amount_a, amount_b, shares_minted, reserve_a, reserve_b)` |
| `"swap"`, owner | `(token_in, amount_in, amount_out, reserve_a, reserve_b)` |
| `"withdraw"`, owner | `(amount_a, amount_b, shares_burned, reserve_a, reserve_b)` |

The contract currently deployed to Testnet was built before these events were added, so it does not publish them.

`make test` builds both WASMs and runs authorization, reserve, share and rounding tests.
