// Simulation Policy for UltTTT

use my_lib::my_mcts::{
    Heuristic, HeuristicCutoff, MCTSConfig, MCTSGame, MCTSObject, SimulationPolicy, SimulationScore,
};

#[derive(Clone)]
pub struct UltTTTSimulationPolicy;

impl<G, S, H, Config> SimulationPolicy<G, S, H, Config> for UltTTTSimulationPolicy
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig<G::Player>,
{
    fn should_cutoff(
        current_turn: usize,
        state: &G::State,
        depth: usize,
        mcts_config: &Config,
        heuristic_config: &H::Config,
    ) -> Option<S> {
        <HeuristicCutoff as SimulationPolicy<G, S, H, Config>>::should_cutoff(
            current_turn,
            state,
            depth,
            mcts_config,
            heuristic_config,
        )
    }

    fn select_object(
        current_turn: usize,
        state: &G::State,
        depth: usize,
        mcts_config: &Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G> {
        if let MCTSObject::Move(mv) =
            <HeuristicCutoff as SimulationPolicy<G, S, H, Config>>::select_object(
                current_turn,
                state,
                depth,
                mcts_config,
                heuristic_config,
            )
        {
            let mut next_state = G::apply_move(state, &mv);
            H::update_state(&mut next_state, heuristic_config);
            MCTSObject::State(mv, next_state)
        } else {
            MCTSObject::None
        }
    }
}
