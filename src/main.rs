use my_lib::my_mcts::{
    DynamicCWithExplorationBoost, GuaranteedOutcome, HybridWithScoreCache, MCTSAlgo, MCTSGame,
    MostVisitedAndMaxMean, PlainTTHashMap, PlainTree, PruneToRoot, SolverBounds, TreeSize,
    TwoPlayer, TwoPlayerPlainMCTS,
};

use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use cg_ultimate_tic_tac_toe::{
    HPWDefaultTTT, UltTTT, UltTTTHeuristic, UltTTTHeuristicConfig, UltTTTMCTSConfig,
    UltTTTMCTSGame, UltTTTMove, UltTTTSimulationPolicy,
};

macro_rules! parse_input {
    ($x:expr, $t:ident) => {
        $x.trim().parse::<$t>().unwrap()
    };
}

fn main() {
    let mut start = Instant::now();
    let time_out_first_turn = Duration::from_millis(990);
    let time_out_successive_turns = Duration::from_millis(80);
    let time_out_rec_input = Duration::from_millis(1);
    let time_out_no_rec_iterations = Duration::from_millis(10);
    let time_out_codingame_input = Duration::from_millis(60_000);

    // start parallel thread for input of codingame
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        loop {
            // get opponent's move
            let mut input_line = String::new();
            io::stdin().read_line(&mut input_line).unwrap();
            let inputs = input_line.split(' ').collect::<Vec<_>>();
            let opponent_row = parse_input!(inputs[0], i32);
            let opponent_col = parse_input!(inputs[1], i32);
            if tx
                .send((opponent_row, opponent_col, Instant::now()))
                .is_err()
            {
                break;
            }
            // read remaining input, which is not needed
            let mut input_line = String::new();
            io::stdin().read_line(&mut input_line).unwrap();
            let valid_action_count = parse_input!(input_line, i32);
            for _i in 0..valid_action_count as usize {
                let mut input_line = String::new();
                io::stdin().read_line(&mut input_line).unwrap();
                let inputs = input_line.split(' ').collect::<Vec<_>>();
                let _row = parse_input!(inputs[0], i32);
                let _col = parse_input!(inputs[1], i32);
            }
        }
    });

    // prepare mcts
    let expected_num_nodes = 400_000;
    type UltTTTMCTS = TwoPlayerPlainMCTS<
        UltTTTMCTSGame,
        UltTTTHeuristic,
        UltTTTMCTSConfig,
        DynamicCWithExplorationBoost,
        HPWDefaultTTT,
        UltTTTSimulationPolicy,
        MostVisitedAndMaxMean,
        SolverBounds<UltTTTMCTSGame>,
    >;
    type UltTTTMCTSTree = PlainTree<
        UltTTTMCTSGame,
        UltTTTHeuristic,
        UltTTTMCTS,
        HybridWithScoreCache,
        PlainTTHashMap<UltTTT>,
    >;
    let mut game_data = UltTTT::new();
    let mut mcts_ult_ttt = UltTTTMCTS::new(
        UltTTTMCTSConfig::optimized_v06_initial_phase(),
        UltTTTHeuristicConfig::optimized_v06(),
    );
    let mut mcts_ult_ttt_tree = UltTTTMCTSTree::new(expected_num_nodes);
    mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1);

    // init variables
    let mut turn_counter = 0;
    let mut first_turn = true;
    let mut time_out = time_out_first_turn;
    let mut instant_input_received = Instant::now();
    let mut input_received = false;
    let mut number_of_iterations = 0;
    let mut solver = None;
    eprintln!("Starting pre-filling tree");
    loop {
        match rx.recv_timeout(time_out_rec_input) {
            Ok((opponent_row, opponent_col, iir)) => {
                // codingame input received: opponent move or initial input
                let time_elapsed = start.elapsed();
                if first_turn {
                    assert_eq!(
                        turn_counter, 0,
                        "Should have reset first_turn flag before receiving second input."
                    );
                    eprintln!("time of initial input: {:?}", time_elapsed);
                    // check if opponent is starting_player
                    // me is start player, if (opponent_row, opponent_col) == (-1, -1)
                    if opponent_row >= 0 {
                        eprintln!(
                            "I'm second player. Tree size: {}",
                            mcts_ult_ttt_tree.get_tree_size()
                        );
                        // set exploration boost with me as Second
                        mcts_ult_ttt
                            .mcts_config
                            .optimized_v06_set_exploration_boost(TwoPlayer::Second);
                        // opponent made a move, increment turn counter
                        turn_counter += 1;
                        // opponent is start player
                        let opp_action = (opponent_col as u8, opponent_row as u8);
                        // set game_data to secondary_game_data with applied opponent move
                        game_data = UltTTTMCTSGame::apply_move(
                            &game_data,
                            &UltTTTMove::try_from(opp_action).unwrap(),
                        );
                        if !mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1) {
                            eprintln!("Reset root of secondary_mcts_ult_ttt.");
                        }
                    } else {
                        eprintln!("I'm first player.");
                        // set exploration boost with me as First
                        mcts_ult_ttt
                            .mcts_config
                            .optimized_v06_set_exploration_boost(TwoPlayer::First);
                    }
                } else {
                    // successive turn
                    eprintln!("time from opp perspective: {:?}", time_elapsed);
                    turn_counter += 1;
                    let opp_action = (opponent_col as u8, opponent_row as u8);
                    game_data = UltTTTMCTSGame::apply_move(
                        &game_data,
                        &UltTTTMove::try_from(opp_action).unwrap(),
                    );
                    // set root to opponent move
                    if !mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1) {
                        eprintln!("Reset root after opponent move in turn {}.", turn_counter);
                    }
                }
                // reset solver to None, since outcome may change from Draw to Win
                solver = None;
                input_received = true;
                instant_input_received = iir;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // no new input received
                let time_elapsed_since_start = start.elapsed();
                if time_elapsed_since_start > time_out_codingame_input {
                    panic!("Timeout while waiting for codingame input");
                }
                // if no input has been received, expand mcts tree for a short time
                // if input has been received, expand until time for turn has been running out
                let (instant_iterations, time_out_iterations) = if input_received {
                    (instant_input_received, time_out)
                } else {
                    (Instant::now(), time_out_no_rec_iterations)
                };
                while solver.is_none() && instant_iterations.elapsed() < time_out_iterations {
                    solver = mcts_ult_ttt.iterate(&mut mcts_ult_ttt_tree, turn_counter);
                    number_of_iterations += 1;
                }
                // select move after given time_out
                if input_received {
                    turn_counter += 1;
                    // select my move and send it to codingame
                    let (selected_move, win_probability) =
                        mcts_ult_ttt.select_move(&mut mcts_ult_ttt_tree);
                    game_data = UltTTTMCTSGame::apply_move(&game_data, selected_move);
                    selected_move.execute_action();
                    let guaranteed_outcome = mcts_ult_ttt_tree.get_guaranteed_outcome();
                    // set root to my move; we expect to always find root, since we selected move from existing nodes
                    assert!(mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1));
                    let prune_pred = |total_size: usize, size_from_root: usize| -> bool {
                        total_size / size_from_root > 2
                    };
                    mcts_ult_ttt_tree.prune_to_root_if(prune_pred);
                    eprintln!(
                        "time from my perspective: {:?}\n\
                         total time of iterations: {:?}\n\
                         Tree solved: {:?}\nwin probability: {}\n\
                         minimum possible result: {:?}\n\
                         Iterations of turn {}: {}\n\
                         Size of tree: {}",
                        instant_input_received.elapsed(),
                        start.elapsed(),
                        solver,
                        win_probability,
                        guaranteed_outcome,
                        turn_counter,
                        number_of_iterations,
                        mcts_ult_ttt_tree.get_tree_size()
                    );
                    // reset variables and timer
                    number_of_iterations = 0;
                    time_out = time_out_successive_turns;
                    first_turn = false;
                    input_received = false;
                    start = Instant::now();
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                panic!("Codingame input thread disconnected");
            }
        }
    }
}
