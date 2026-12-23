// tests of UltTTT

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use super::*;
use my_lib::my_mcts::{
    DefaultSimulationPolicy, DynamicCWithExplorationBoost, HeuristicCutoff, HybridWithScoreCache,
    MCTSAlgo, MostVisitedAndMaxMean, NoHeuristic, NoTranspositionTable, NodeOnly, PlainMCTS,
    PlainTTHashMap, PlainTree, ProgressiveWidening, SimulationScore, SolverBounds,
    TwoPlayerPlainMCTS,
};

const TIME_OUT_FIRST_TURN: Duration = Duration::from_millis(995);
const TIME_OUT_SUCCESSIVE_TURNS: Duration = Duration::from_millis(95);
const EXPECTED_NUM_NODES: usize = 220_000;
const EXPECTED_NUM_NODES_PLAIN: usize = 400_000;

type UltTTTMCTSFirst = TwoPlayerPlainMCTS<
    UltTTTMCTSGame,
    UltTTTHeuristic,
    UltTTTMCTSConfig,
    DynamicCWithExplorationBoost,
    HPWDefaultTTT,
    HeuristicCutoff,
    MostVisitedAndMaxMean,
    SolverBounds<UltTTTMCTSGame>,
>;
type UltTTTMCTSTreeFirst = PlainTree<
    UltTTTMCTSGame,
    UltTTTHeuristic,
    UltTTTMCTSFirst,
    HybridWithScoreCache,
    PlainTTHashMap<UltTTT>,
>;
type UltTTTMCTSSecond = TwoPlayerPlainMCTS<
    UltTTTMCTSGame,
    NoHeuristic,
    UltTTTMCTSConfig,
    DynamicCWithExplorationBoost,
    ProgressiveWidening<UltTTTMCTSGame, UltTTTMCTSConfig>,
    DefaultSimulationPolicy,
    MostVisitedAndMaxMean,
    SolverBounds<UltTTTMCTSGame>,
>;
type UltTTTMCTSTreeSecond =
    PlainTree<UltTTTMCTSGame, NoHeuristic, UltTTTMCTSSecond, NodeOnly, NoTranspositionTable>;

#[test]
fn test_mcts_ult_ttt_heuristic_vs_no_heuristic() {
    let mut wins = 0.0;
    let number_of_matches = 10;
    for i in 0..number_of_matches {
        eprintln!("________match {}________", i + 1);
        let first_mcts_ult_ttt: UltTTTMCTSFirst = PlainMCTS::new(
            UltTTTMCTSConfig::optimized_v05(),
            UltTTTHeuristicConfig::optimized_v05(),
        );
        let mut first_mcts_ult_ttt_tree: UltTTTMCTSTreeFirst = PlainTree::new(EXPECTED_NUM_NODES);
        let mut first_ult_ttt_game_data = UltTTT::new();
        let mut first_time_out = TIME_OUT_FIRST_TURN;
        let second_mcts_ult_ttt: UltTTTMCTSSecond =
            PlainMCTS::new(UltTTTMCTSConfig::default(), NoHeuristic {});
        let mut second_mcts_ult_ttt_tree: UltTTTMCTSTreeSecond =
            PlainTree::new(EXPECTED_NUM_NODES_PLAIN);
        let mut second_ult_ttt_game_data = UltTTT::new();
        let mut second_time_out = TIME_OUT_FIRST_TURN;

        let mut first = true;
        let mut turn = 0;

        while UltTTTMCTSGame::evaluate(&first_ult_ttt_game_data).is_none() {
            if first {
                let start = Instant::now();
                first_mcts_ult_ttt.set_root(
                    &first_ult_ttt_game_data,
                    &mut first_mcts_ult_ttt_tree,
                    2,
                );
                let mut number_of_iterations = 0;
                while start.elapsed() < first_time_out {
                    first_mcts_ult_ttt.iterate(&mut first_mcts_ult_ttt_tree, turn);
                    number_of_iterations += 1;
                }
                first_time_out = TIME_OUT_SUCCESSIVE_TURNS;
                let selected_move = *first_mcts_ult_ttt
                    .select_move(&mut first_mcts_ult_ttt_tree)
                    .0;
                let (x_ttt, y_ttt) = <(u8, u8)>::from(selected_move);
                eprintln!(
                    "first : ({}, {}) (number_of_iterations: {})",
                    x_ttt, y_ttt, number_of_iterations
                );
                first_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&first_ult_ttt_game_data, &selected_move);
                second_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&second_ult_ttt_game_data, &selected_move);
                first = false;
            } else {
                let start = Instant::now();
                second_mcts_ult_ttt.set_root(
                    &second_ult_ttt_game_data,
                    &mut second_mcts_ult_ttt_tree,
                    2,
                );
                let mut number_of_iterations = 0;
                while start.elapsed() < second_time_out {
                    second_mcts_ult_ttt.iterate(&mut second_mcts_ult_ttt_tree, turn);
                    number_of_iterations += 1;
                }
                second_time_out = TIME_OUT_SUCCESSIVE_TURNS;
                let selected_move = *second_mcts_ult_ttt
                    .select_move(&mut second_mcts_ult_ttt_tree)
                    .0;
                let (x_ttt, y_ttt) = <(u8, u8)>::from(selected_move);
                eprintln!(
                    "second: ({}, {}) (number_of_iterations: {})",
                    x_ttt, y_ttt, number_of_iterations
                );
                second_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&second_ult_ttt_game_data, &selected_move);
                first_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&first_ult_ttt_game_data, &selected_move);
                first = true;
            }
            turn += 1;
        }
        eprintln!("Game ended");
        eprintln!("{}", first_ult_ttt_game_data);
        match first_ult_ttt_game_data.status_map.get_status() {
            TicTacToeStatus::First => {
                eprintln!("first winner");
            }
            TicTacToeStatus::Second => {
                eprintln!("second winner");
            }
            TicTacToeStatus::Tie => eprintln!("tie"),
            TicTacToeStatus::Vacant => {
                eprintln!("vacant: Game ended without winner!?");
                assert!(false, "vacant: Game ended without winner!?");
            }
        }

        let score =
            TwoPlayerScore::from(UltTTTMCTSGame::evaluate(&first_ult_ttt_game_data).unwrap());
        let first_score = <TwoPlayerScore as SimulationScore<UltTTTMCTSGame>>::get_player_score(
            &score,
            TwoPlayer::First,
        ) as f64;
        wins += first_score;
    }
    println!("{} wins out of {} matches.", wins, number_of_matches);
    //assert_eq!(wins, 25.0);
}

fn analyze_reset_counter(reset_counter: &HashMap<bool, Vec<usize>>, start_player: bool) {
    if let Some(resets) = reset_counter.get(&start_player) {
        for turn in 1..=81 {
            let num_resets = resets.iter().filter(|&&r| r == turn).count();
            if num_resets > 0 {
                println!("{} reset(s) at turn {}", num_resets, turn);
            }
        }
    }
}

#[test]
fn test_mcts_ult_ttt_reset_root() {
    let mut wins = 0.0;
    let number_of_matches = 10;
    let mut first_reset_counter: HashMap<bool, Vec<usize>> = HashMap::new();
    let mut second_reset_counter: HashMap<bool, Vec<usize>> = HashMap::new();
    for i in 0..number_of_matches {
        eprintln!("________match {}________", i + 1);

        let first_mcts_ult_ttt: UltTTTMCTSFirst = PlainMCTS::new(
            UltTTTMCTSConfig::default(),
            UltTTTHeuristicConfig::default(),
        );
        let mut first_mcts_ult_ttt_tree: UltTTTMCTSTreeFirst = PlainTree::new(EXPECTED_NUM_NODES);
        let mut first_ult_ttt_game_data = UltTTT::new();
        let mut first_time_out = TIME_OUT_FIRST_TURN;
        let second_mcts_ult_ttt: UltTTTMCTSSecond =
            PlainMCTS::new(UltTTTMCTSConfig::default(), NoHeuristic {});
        let mut second_mcts_ult_ttt_tree: UltTTTMCTSTreeSecond =
            PlainTree::new(EXPECTED_NUM_NODES_PLAIN);
        let mut second_ult_ttt_game_data = UltTTT::new();
        let mut second_time_out = TIME_OUT_FIRST_TURN;

        let mut first = i % 2 == 0;
        let first_is_start_player = first;
        if !first {
            first_ult_ttt_game_data.set_current_player(TwoPlayer::Second);
            second_ult_ttt_game_data.set_current_player(TwoPlayer::Second);
        }
        let mut turn_counter = 0;
        while UltTTTMCTSGame::evaluate(&first_ult_ttt_game_data).is_none() {
            if first {
                let start = Instant::now();
                if !first_mcts_ult_ttt.set_root(
                    &first_ult_ttt_game_data,
                    &mut first_mcts_ult_ttt_tree,
                    2,
                ) && turn_counter > 1
                {
                    first_reset_counter
                        .entry(first_is_start_player)
                        .and_modify(|k| k.push(turn_counter))
                        .or_insert(vec![turn_counter]);
                }
                while start.elapsed() < first_time_out {
                    first_mcts_ult_ttt.iterate(&mut first_mcts_ult_ttt_tree, turn_counter);
                }
                first_time_out = TIME_OUT_SUCCESSIVE_TURNS;
                let selected_move = *first_mcts_ult_ttt
                    .select_move(&mut first_mcts_ult_ttt_tree)
                    .0;
                first_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&first_ult_ttt_game_data, &selected_move);
                second_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&second_ult_ttt_game_data, &selected_move);
                first = false;
            } else {
                let start = Instant::now();
                if !second_mcts_ult_ttt.set_root(
                    &second_ult_ttt_game_data,
                    &mut second_mcts_ult_ttt_tree,
                    2,
                ) && turn_counter > 2
                {
                    second_reset_counter
                        .entry(first_is_start_player)
                        .and_modify(|k| k.push(turn_counter))
                        .or_insert(vec![turn_counter]);
                }
                while start.elapsed() < second_time_out {
                    second_mcts_ult_ttt.iterate(&mut second_mcts_ult_ttt_tree, turn_counter);
                }
                second_time_out = TIME_OUT_SUCCESSIVE_TURNS;
                let selected_move = *second_mcts_ult_ttt
                    .select_move(&mut second_mcts_ult_ttt_tree)
                    .0;
                second_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&second_ult_ttt_game_data, &selected_move);
                first_ult_ttt_game_data =
                    UltTTTMCTSGame::apply_move(&first_ult_ttt_game_data, &selected_move);
                first = true;
            }
            turn_counter += 1;
        }
        eprint!("Game ended: ");
        match first_ult_ttt_game_data.status_map.get_status() {
            TicTacToeStatus::First => {
                eprintln!("first winner");
            }
            TicTacToeStatus::Second => {
                eprintln!("second winner");
            }
            TicTacToeStatus::Tie => eprintln!("tie"),
            TicTacToeStatus::Vacant => {
                eprintln!("vacant: Game ended without winner!?");
                assert!(false, "vacant: Game ended without winner!?");
            }
        }
        let score =
            TwoPlayerScore::from(UltTTTMCTSGame::evaluate(&first_ult_ttt_game_data).unwrap());
        let first_score = <TwoPlayerScore as SimulationScore<UltTTTMCTSGame>>::get_player_score(
            &score,
            TwoPlayer::First,
        ) as f64;
        wins += first_score;
    }
    println!(
        "New heuristic wins {} out of {} matches.",
        wins, number_of_matches
    );
    println!("Reset counter of first, first is start player");
    analyze_reset_counter(&first_reset_counter, true);
    println!("Reset counter of first, second is start player");
    analyze_reset_counter(&first_reset_counter, false);
    println!("Reset counter of second, second is start player");
    analyze_reset_counter(&second_reset_counter, true);
    println!("Reset counter of second, first is start player");
    analyze_reset_counter(&second_reset_counter, false);

    //assert_eq!(wins, 25.0);
}
