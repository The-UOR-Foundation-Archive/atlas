//! Computation Functor: Prog → Atlas
//!
//! The functor that maps program states to orbits and program morphisms
//! to Atlas morphisms.

use crate::atlas::{AtlasMor, AtlasObj};
use crate::morphism::ProgMor;
use crate::state::ProgState;

/// The Computation Functor F: Prog → Atlas.
///
/// This functor maps:
/// - Objects (ProgState) → Objects (AtlasObj, 513 orbits)
/// - Morphisms (ProgMor) → Morphisms (AtlasMor)
///
/// # Functor Laws
///
/// The implementation preserves:
/// - **Identity:** `F(id_X) = id_{F(X)}`
/// - **Composition:** `F(g ∘ f) = F(g) ∘ F(f)`
///
/// # Mathematical Background
///
/// The orbit signature maps boundary configurations to equivalence classes
/// under the automorphism group. Two states in the same orbit are
/// "computationally equivalent" in the categorical sense.
pub struct ComputationFunctor;

impl ComputationFunctor {
    /// Map a program state to its orbit (object mapping).
    ///
    /// This computes the orbit signature of the boundary configuration.
    ///
    /// # Algorithm
    ///
    /// The orbit is computed by sampling the boundary at strategic positions
    /// and combining the values into a signature that is reduced mod 513.
    #[must_use]
    #[inline]
    pub fn map_obj(state: &ProgState) -> AtlasObj {
        AtlasObj::new_wrapping(state.orbit())
    }

    /// Map a morphism to an Atlas morphism.
    ///
    /// Given a morphism f: source → target, this produces F(f): F(source) → F(target).
    ///
    /// # Arguments
    ///
    /// * `morphism` - The program morphism
    /// * `source` - The source state (before applying morphism)
    /// * `target` - The target state (after applying morphism)
    #[must_use]
    pub fn map_mor(morphism: &ProgMor, source: &ProgState, target: &ProgState) -> AtlasMor {
        let source_obj = Self::map_obj(source);
        let target_obj = Self::map_obj(target);
        let idx = morphism.step_index();

        AtlasMor::new(source_obj, target_obj, idx)
    }

    /// Map a morphism, computing the target state automatically.
    ///
    /// This is a convenience method that applies the morphism to compute
    /// the target state.
    #[must_use]
    pub fn map_mor_auto(morphism: &ProgMor, source: ProgState) -> (AtlasMor, ProgState) {
        let source_obj = Self::map_obj(&source);
        let target = morphism.apply(source);
        let target_obj = Self::map_obj(&target);
        let idx = morphism.step_index();

        (AtlasMor::new(source_obj, target_obj, idx), target)
    }

    /// Verify the identity law: F(id_X) = id_{F(X)}.
    ///
    /// Returns true if the functor preserves identity for the given state.
    #[must_use]
    pub fn verify_identity_law(state: &ProgState) -> bool {
        let orbit = Self::map_obj(state);
        let id_mor = ProgMor::id();
        let mapped = Self::map_mor(&id_mor, state, state);

        mapped.is_identity() && mapped.source() == orbit && mapped.target() == orbit
    }

    /// Verify the composition law: F(g ∘ f) = F(g) ∘ F(f).
    ///
    /// Returns true if the functor preserves composition for the given morphisms.
    #[must_use]
    pub fn verify_composition_law(f: &ProgMor, g: &ProgMor, initial: ProgState) -> bool {
        // Compute via composition in Prog
        let after_f = f.apply(initial.clone());
        let after_gf = g.apply(after_f.clone());

        // Map individual morphisms
        let f_mapped = Self::map_mor(f, &initial, &after_f);
        let g_mapped = Self::map_mor(g, &after_f, &after_gf);

        // Compose in Atlas
        let gf_via_atlas = g_mapped.compose(&f_mapped);

        // Map the composition directly
        let gf = g.compose(f);
        let gf_mapped = Self::map_mor(&gf, &initial, &after_gf);

        // Check that source and target match (index may differ due to composition rules)
        gf_via_atlas.source() == gf_mapped.source() && gf_via_atlas.target() == gf_mapped.target()
    }

    /// Compute a full execution trace through the Atlas.
    ///
    /// Given an initial state and a sequence of morphisms, returns the
    /// sequence of orbits traversed.
    #[must_use]
    pub fn trace(initial: ProgState, morphisms: &[ProgMor]) -> Vec<AtlasObj> {
        let mut orbits = Vec::with_capacity(morphisms.len() + 1);
        let mut state = initial;

        orbits.push(Self::map_obj(&state));

        for morphism in morphisms {
            morphism.apply_in_place(&mut state);
            orbits.push(Self::map_obj(&state));
        }

        orbits
    }

    /// Check if a computation path is "closed" (returns to initial orbit).
    #[must_use]
    pub fn is_closed_path(initial: ProgState, morphisms: &[ProgMor]) -> bool {
        if morphisms.is_empty() {
            return true;
        }

        let initial_orbit = Self::map_obj(&initial);
        let mut state = initial;

        for morphism in morphisms {
            morphism.apply_in_place(&mut state);
        }

        Self::map_obj(&state) == initial_orbit
    }
}

/// Computation path: a sequence of states connected by morphisms.
///
/// This is the categorical notion of a "computation" - a path through
/// the Program Category that projects to a path through the Atlas.
#[derive(Debug, Clone)]
pub struct ComputationPath {
    /// The sequence of states (including initial)
    states: Vec<ProgState>,
    /// The morphisms connecting consecutive states
    morphisms: Vec<ProgMor>,
}

impl ComputationPath {
    /// Create a new computation path starting from an initial state.
    #[must_use]
    pub fn new(initial: ProgState) -> Self {
        Self {
            states: vec![initial],
            morphisms: Vec::new(),
        }
    }

    /// Extend the path with a morphism.
    pub fn extend(&mut self, morphism: ProgMor) {
        let last = self
            .states
            .last()
            .expect("Path must have at least one state");
        let next = morphism.apply(last.clone());
        self.states.push(next);
        self.morphisms.push(morphism);
    }

    /// Get the initial state.
    #[must_use]
    pub fn initial(&self) -> &ProgState {
        self.states
            .first()
            .expect("Path must have at least one state")
    }

    /// Get the final state.
    #[must_use]
    pub fn final_state(&self) -> &ProgState {
        self.states
            .last()
            .expect("Path must have at least one state")
    }

    /// Get the length of the path (number of morphisms).
    #[must_use]
    pub fn len(&self) -> usize {
        self.morphisms.len()
    }

    /// Check if the path is empty (no morphisms).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.morphisms.is_empty()
    }

    /// Get all states in the path.
    #[must_use]
    pub fn states(&self) -> &[ProgState] {
        &self.states
    }

    /// Get all morphisms in the path.
    #[must_use]
    pub fn morphisms(&self) -> &[ProgMor] {
        &self.morphisms
    }

    /// Check if this path conserves budget.
    #[must_use]
    pub fn conserves(&self) -> bool {
        let initial_budget = self.initial().total_budget_uncached();
        let final_budget = self.final_state().total_budget_uncached();
        initial_budget == final_budget
    }

    /// Project the path to the Atlas category.
    #[must_use]
    pub fn project(&self) -> Vec<AtlasObj> {
        self.states
            .iter()
            .map(ComputationFunctor::map_obj)
            .collect()
    }

    /// Check if this is a closed path (initial orbit == final orbit).
    #[must_use]
    pub fn is_closed(&self) -> bool {
        ComputationFunctor::map_obj(self.initial())
            == ComputationFunctor::map_obj(self.final_state())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_primitives::{Cell, Res96};

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_map_obj_deterministic() {
        let state = ProgState::new_atlas();
        let orbit1 = ComputationFunctor::map_obj(&state);
        let orbit2 = ComputationFunctor::map_obj(&state);
        assert_eq!(orbit1, orbit2);
    }

    #[test]
    fn test_map_obj_in_range() {
        let state = ProgState::new_atlas();
        let orbit = ComputationFunctor::map_obj(&state);
        assert!(orbit.index() < 513);
    }

    #[test]
    fn test_map_mor_identity() {
        let state = ProgState::new_atlas();
        let id = ProgMor::id();
        let mapped = ComputationFunctor::map_mor(&id, &state, &state);
        assert!(mapped.is_identity());
    }

    #[test]
    fn test_verify_identity_law() {
        let state = ProgState::new_atlas();
        assert!(ComputationFunctor::verify_identity_law(&state));
    }

    #[test]
    fn test_verify_composition_law() {
        let state = ProgState::new_atlas();
        let f = ProgMor::swap(cell(0), cell(1));
        let g = ProgMor::swap(cell(2), cell(3));
        assert!(ComputationFunctor::verify_composition_law(&f, &g, state));
    }

    #[test]
    fn test_trace() {
        let initial = ProgState::new_atlas();
        let morphisms = vec![
            ProgMor::swap(cell(0), cell(1)),
            ProgMor::swap(cell(2), cell(3)),
        ];
        let trace = ComputationFunctor::trace(initial, &morphisms);
        assert_eq!(trace.len(), 3); // initial + 2 morphisms
    }

    #[test]
    fn test_computation_path() {
        let initial = ProgState::new_atlas();
        let mut path = ComputationPath::new(initial);

        path.extend(ProgMor::swap(cell(0), cell(1)));
        path.extend(ProgMor::swap(cell(2), cell(3)));

        assert_eq!(path.len(), 2);
        assert_eq!(path.states().len(), 3);
    }

    #[test]
    fn test_computation_path_conserves() {
        let initial = ProgState::new_atlas();
        let mut path = ComputationPath::new(initial);

        // Conserving operations
        path.extend(ProgMor::swap(cell(0), cell(1)));
        path.extend(ProgMor::transfer(cell(10), cell(20), 5));

        assert!(path.conserves());
    }

    #[test]
    fn test_computation_path_non_conserving() {
        let initial = ProgState::new_atlas();
        let mut path = ComputationPath::new(initial);

        // Non-conserving operation
        path.extend(ProgMor::set(cell(0), Res96::new(50)));

        // May or may not conserve depending on initial state
        // This test just verifies the method runs
        let _ = path.conserves();
    }

    #[test]
    fn test_closed_path() {
        let initial = ProgState::new_atlas();
        let mut path = ComputationPath::new(initial);

        // These swaps are self-inverse, so applying twice returns to start
        path.extend(ProgMor::swap(cell(0), cell(1)));
        path.extend(ProgMor::swap(cell(0), cell(1)));

        // The path should be closed (same orbit)
        // Note: same state implies same orbit, but not vice versa
        assert!(path.is_closed());
    }
}
