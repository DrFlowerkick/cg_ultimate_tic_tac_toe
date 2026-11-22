// setting up matches to collect learning data for linfa

use super::{LabelSink, collect_labels};
use crate::{UltTTT, UltTTTMCTSConfig, UltTTTMCTSGame};
use anyhow::Result;
use my_lib::my_mcts::{
    ExpansionPolicy, Heuristic, MCTSAlgo, MCTSGame, PlainTree, PruneToRoot, SelectMovePolicy,
    SimulationPolicy, SimulationScore, SolverPolicy, TranspositionTable, TwoPlayer,
    TwoPlayerPlainMCTS, TwoPlayerScore, UCTPolicy, UCTStatsPolicy,
};
use my_lib::my_optimizer::SharedError;
use rayon::prelude::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};
use tracing::{Level, info, span};
use uuid::Uuid;

pub type UltMCTSTraining<H, UP, EP, SP, MP, SO> =
    TwoPlayerPlainMCTS<UltTTTMCTSGame, H, UltTTTMCTSConfig, UP, EP, SP, MP, SO>;
pub type UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT> =
    PlainTree<UltTTTMCTSGame, H, UltMCTSTraining<H, UP, EP, SP, MP, SO>, USP, TT>;

type MatchResult<H, UP, EP, SP, MP, SO, USP, TT> = (
    f64,
    UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT>,
    UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT>,
);

#[allow(clippy::type_complexity)]
pub fn run_training_match<H, UP, EP, SP, MP, SO, USP, TT, S>(
    mcts_ult_ttt: UltMCTSTraining<H, UP, EP, SP, MP, SO>,
    mut first_mcts_ult_ttt_tree: UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT>,
    mut second_mcts_ult_ttt_tree: UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT>,
    turn_duration: Duration,
    generation: u32,
    min_visits: usize,
    label_sink: S,
) -> Result<MatchResult<H, UP, EP, SP, MP, SO, USP, TT>>
where
    H: Heuristic<UltTTTMCTSGame, TwoPlayerScore>,
    UP: UCTPolicy<UltTTTMCTSGame, UltTTTMCTSConfig>,
    EP: ExpansionPolicy<UltTTTMCTSGame, TwoPlayerScore, H, UltTTTMCTSConfig>,
    SP: SimulationPolicy<UltTTTMCTSGame, TwoPlayerScore, H, UltTTTMCTSConfig>,
    MP: SelectMovePolicy<UltTTTMCTSGame>,
    SO: SolverPolicy<UltTTTMCTSGame>,
    USP: UCTStatsPolicy<UltTTTMCTSGame, H, UltMCTSTraining<H, UP, EP, SP, MP, SO>>,
    TT: TranspositionTable<UltTTT, usize>,
    S: LabelSink,
{
    let mut first_ult_ttt_game_data = UltTTT::new();
    let mut second_ult_ttt_game_data = UltTTT::new();

    // player first always starts
    let mut first = true;

    let mut turn_counter = 0;
    while UltTTTMCTSGame::evaluate(&first_ult_ttt_game_data).is_none() {
        turn_counter += 1;
        if first {
            // iterate first tree from first perspective
            let reset_tree =
                mcts_ult_ttt.set_root(&first_ult_ttt_game_data, &mut first_mcts_ult_ttt_tree, 2);
            if !reset_tree && turn_counter > 1 {
                tracing::debug!(
                    turn_counter,
                    "Reset tree root of first. All labels are lost!"
                );
            }

            if reset_tree && turn_counter > 1 {
                tracing::debug!(
                    turn_counter,
                    "Collecting labels of first up until new root."
                );
                collect_labels(
                    &first_mcts_ult_ttt_tree,
                    generation,
                    min_visits,
                    false,
                    label_sink.clone(),
                )?;
                first_mcts_ult_ttt_tree.prune_to_root();
            }

            tracing::debug!(turn_counter, "Starting iteration of first.");
            let start = Instant::now();
            while start.elapsed() < turn_duration {
                mcts_ult_ttt.iterate(&mut first_mcts_ult_ttt_tree, turn_counter);
            }
            let selected_move = mcts_ult_ttt.select_move(&mut first_mcts_ult_ttt_tree).0;
            first_ult_ttt_game_data =
                UltTTTMCTSGame::apply_move(&first_ult_ttt_game_data, selected_move);
            second_ult_ttt_game_data =
                UltTTTMCTSGame::apply_move(&second_ult_ttt_game_data, selected_move);
            tracing::debug!(turn_counter, "Collecting labels iteration of first.");
            first = false;
        } else {
            // iterate second tree from second perspective
            let reset_tree =
                mcts_ult_ttt.set_root(&second_ult_ttt_game_data, &mut second_mcts_ult_ttt_tree, 2);
            if !reset_tree && turn_counter > 2 {
                tracing::debug!(turn_counter, "Reset tree root of second.");
            }

            if reset_tree && turn_counter > 2 {
                tracing::debug!(
                    turn_counter,
                    "Collecting labels of second up until new root."
                );
                collect_labels(
                    &second_mcts_ult_ttt_tree,
                    generation,
                    min_visits,
                    false,
                    label_sink.clone(),
                )?;
                second_mcts_ult_ttt_tree.prune_to_root();
            }

            tracing::debug!(turn_counter, "Starting iteration of second.");
            let start = Instant::now();
            while start.elapsed() < turn_duration {
                mcts_ult_ttt.iterate(&mut second_mcts_ult_ttt_tree, turn_counter);
            }
            let selected_move = mcts_ult_ttt.select_move(&mut second_mcts_ult_ttt_tree).0;
            second_ult_ttt_game_data =
                UltTTTMCTSGame::apply_move(&second_ult_ttt_game_data, selected_move);
            first_ult_ttt_game_data =
                UltTTTMCTSGame::apply_move(&first_ult_ttt_game_data, selected_move);
            first = true;
        }
    }
    let score = TwoPlayerScore::from(UltTTTMCTSGame::evaluate(&first_ult_ttt_game_data).unwrap());
    let first_score = <TwoPlayerScore as SimulationScore<UltTTTMCTSGame>>::get_player_score(
        &score,
        TwoPlayer::First,
    ) as f64;
    Ok((
        first_score,
        first_mcts_ult_ttt_tree,
        second_mcts_ult_ttt_tree,
    ))
}

#[allow(clippy::too_many_arguments)]
pub fn run_training<H, UP, EP, SP, MP, SO, USP, TT, S>(
    mcts_ult_ttt: UltMCTSTraining<H, UP, EP, SP, MP, SO>,
    first_mcts_ult_ttt_tree: UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT>,
    second_mcts_ult_ttt_tree: UltMCTSTrainingTree<H, UP, EP, SP, MP, SO, USP, TT>,
    turn_duration: Duration,
    generation: u32,
    min_visits: usize,
    label_sink: S,
    num_matches: usize,
) -> Result<()>
where
    H: Heuristic<UltTTTMCTSGame, TwoPlayerScore>,
    UP: UCTPolicy<UltTTTMCTSGame, UltTTTMCTSConfig>,
    EP: ExpansionPolicy<UltTTTMCTSGame, TwoPlayerScore, H, UltTTTMCTSConfig>,
    SP: SimulationPolicy<UltTTTMCTSGame, TwoPlayerScore, H, UltTTTMCTSConfig>,
    MP: SelectMovePolicy<UltTTTMCTSGame>,
    SO: SolverPolicy<UltTTTMCTSGame>,
    USP: UCTStatsPolicy<UltTTTMCTSGame, H, UltMCTSTraining<H, UP, EP, SP, MP, SO>>,
    TT: TranspositionTable<UltTTT, usize>,
    S: LabelSink,
{
    let match_counter = Arc::new(AtomicUsize::new(1));
    let shared_error = SharedError::new();
    (0..num_matches).into_par_iter().for_each(|_| {
        if shared_error.is_set() {
            return;
        }
        let match_number = match_counter.fetch_add(1, Ordering::Relaxed);
        let id = Uuid::new_v4().to_string();
        let match_span = span!(Level::INFO, "Training match", generation, id, match_number);
        let _match_enter = match_span.enter();

        info!(
            "Starting Training match {} of {}",
            match_number, num_matches,
        );
        let (_, first, second) = match run_training_match(
            mcts_ult_ttt.clone(),
            first_mcts_ult_ttt_tree.clone(),
            second_mcts_ult_ttt_tree.clone(),
            turn_duration,
            generation,
            min_visits,
            label_sink.clone(),
        ) {
            Ok(res) => res,
            Err(e) => {
                tracing::error!(error = %e, "Failed to log selected parent");
                shared_error.set_if_empty(e);
                return;
            }
        };
        info!(
            "Collecting final labels of first tree of match {}",
            match_number
        );
        if let Err(e) = collect_labels(&first, generation, min_visits, true, label_sink.clone()) {
            tracing::error!(error = %e, "Failed to log selected parent");
            shared_error.set_if_empty(e);
            return;
        }
        info!(
            "Collecting final labels of second tree of match {}",
            match_number
        );
        if let Err(e) = collect_labels(&second, generation, min_visits, true, label_sink.clone()) {
            tracing::error!(error = %e, "Failed to log selected parent");
            shared_error.set_if_empty(e);
            return;
        }
        info!(
            "Finished Training match {} of {}",
            match_number, num_matches,
        );
    });
    Ok(())
}
