#ifndef MEOWNITOR_SMC_H
#define MEOWNITOR_SMC_H

/// What the controller of the board says under a key of four letters; NaN where this Mac has no such key, or no number under it.
/// From one thread at a time.
float smc_number(const char *key);

#endif
