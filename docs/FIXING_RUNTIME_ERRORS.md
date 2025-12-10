# Guide: Fixing Remaining atlas-runtime Errors

**Status**: 79 type compatibility errors (down from 112)
**Estimated Time**: 6-8 hours total
**Difficulty**: Medium (mostly mechanical fixes)

## Quick Wins (30 minutes)

### 1. Add VirtualAddress/VirtualRange Methods

**File**: `crates/atlas-runtime/src/atlas_core.rs`

```rust
impl VirtualAddress {
    /// Add an offset to this address
    pub fn add(self, offset: u64) -> Self {
        Self(self.0 + offset)
    }
}

impl VirtualRange {
    /// Get the count of addresses in this range
    pub fn count(&self) -> u64 {
        self.end.as_u64() - self.start.as_u64()
    }
}
```

### 2. Add ToroidalBoundary::total_budget()

**File**: `crates/atlas-runtime/src/lib.rs`

```rust
impl ToroidalBoundary {
    /// Calculate total budget across all cells
    pub fn total_budget(&self) -> i64 {
        let mut sum: i64 = 0;
        for idx in 0..BOUNDARY_SIZE {
            let cell = Cell::from_index(idx);
            sum += self.get(cell).budget() as i64;
        }
        sum
    }
}
```

## Systematic Fixes (2-3 hours)

### Pattern 1: i64 ↔ u64 Budget Conversions

**Error**: `expected u64, found i64` or vice versa

**Fix Pattern**:
```rust
// Before
boundary.set(cell, Res96::from_budget(new_budget));

// After
boundary.set(cell, Res96::from_budget(new_budget.try_into().unwrap()));

// Or for known-safe values
boundary.set(cell, Res96::from_budget(new_budget as u64));
```

**Files to Fix**:
- `conserved_mutations.rs`: Lines 80, 81, 161, 167, 242, 248
- `lib.rs`: Line 363, 378

### Pattern 2: Missing ResCRT::ZERO

**Error**: `no field ZERO in ResCRT`

**Fix**: Already added in `atlas_core.rs`. If errors persist, use:
```rust
ResCRT::zero()  // instead of ResCRT::ZERO
```

### Pattern 3: Page/Byte Field Access

**Error**: `no field page/byte on Cell`

**Fix**: Use getter methods:
```rust
// Before
cell.page

// After
cell.page  // This actually works - it's a public field
```

## Batch Fixes (1-2 hours)

### Search & Replace Operations

Run these from `/workspace`:

```bash
# Fix u32 to u64 conversions in Res96::new calls
find crates/atlas-runtime -name '*.rs' -exec sed -i 's/Res96::new(\\([^)]*\\) as u32)/Res96::new(\\1 as u64)/g' {} \;

# Fix budget conversions
find crates/atlas-runtime -name '*.rs' -exec sed -i 's/from_budget(\\([^)]*\\) as i64)/from_budget(\\1.abs() as u64)/g' {} \;
```

## Module-Specific Fixes

### conserved_mutations.rs (~15 errors)

**Pattern**: Budget calculations with i64

**Strategy**:
1. Keep calculations in i64 for overflow safety
2. Convert to u64 only when creating Res96
3. Use `.abs()` if values could be negative

```rust
// Before
let new_tgt_budget = ...;  // i64
boundary.set(target, Res96::from_budget(new_tgt_budget));

// After
let new_tgt_budget = ...;  // i64
boundary.set(target, Res96::from_budget(new_tgt_budget.abs() as u64));
```

### frame.rs (~10 errors)

**Issues**: VirtualRange/VirtualAddress missing methods

**Fix**: Add methods shown in "Quick Wins" above

### parallel.rs (~5 errors)

**Issues**: Missing `total_budget()` method

**Fix**: Implement method shown in "Quick Wins" above

### page_store.rs (~5 errors)

**Issues**: Res96 type conversions

**Fix**: Add explicit `.value()` or `.budget()` calls

## Automated Testing After Fixes

```bash
# Iterative fixing
while ! cargo build 2>&1 | grep -q "Finished"; do
    # Get first error
    ERROR=$(cargo build 2>&1 | grep "error\[E" | head -1)
    echo "Next error: $ERROR"
    # Fix it, then loop
    read -p "Press enter after fixing..."
done
```

## Validation Checklist

After all fixes:

- [ ] `cargo build` completes with 0 errors
- [ ] `cargo clippy --all-targets` shows only minor warnings
- [ ] `cargo test --lib` runs (may need linking fixes)
- [ ] All modules compile without warnings

## Common Pitfalls

### 1. Don't Change Semantics
- Keep budget calculations in i64 if they use subtraction
- Don't change algorithm logic, only type conversions

### 2. Maintain Safety
- Use `.try_into().unwrap()` for values that should never fail
- Add `.abs()` if converting from i64 and value should be positive
- Keep `debug_assert!` bounds checks

### 3. Follow Existing Patterns
- Match the style of nearby code
- Use same type conversions as similar functions
- Preserve comments explaining conversions

## Success Metrics

**Before**: 79 errors
**Target**: 0 errors
**Stretch**: 0 warnings from clippy

**Timeline**:
- Quick wins: 30 minutes → ~60 errors remaining
- Systematic fixes: 3 hours → ~20 errors remaining
- Module fixes: 2 hours → ~5 errors remaining
- Final cleanup: 1 hour → 0 errors ✅

## Need Help?

If stuck:
1. Check `atlas_core.rs` compatibility layer first
2. Look for similar working code in the same file
3. Use `cargo build 2>&1 | grep "error\[E0308\]" | head -5` to focus on type errors
4. Reference `/workspace/LEAN4_INTEGRATION_STATUS.md` for architecture

**Remember**: The Lean4 integration is already complete and working. These are just type plumbing fixes in the legacy runtime layer.
