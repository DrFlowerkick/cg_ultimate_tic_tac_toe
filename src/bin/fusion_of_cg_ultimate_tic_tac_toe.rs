use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::time::Instant;
macro_rules! parse_input {
    ($ x : expr , $ t : ident) => {
        $x.trim().parse::<$t>().unwrap()
    };
}
fn main() {
    let mut start = Instant::now();
    let time_out_first_turn = Duration::from_millis(990);
    let time_out_successive_turns = Duration::from_millis(70);
    let time_out_rec_input = Duration::from_millis(1);
    let time_out_no_rec_iterations = Duration::from_millis(10);
    let time_out_codingame_input = Duration::from_millis(60_000);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        loop {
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
    let expected_num_nodes = 400_000;
    type UltTTTMCTS = TwoPlayerPlainMCTS<
        UltTTTMCTSGame,
        UltTTTHeuristic,
        BaseConfig,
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
    let mcts_ult_ttt =
        UltTTTMCTS::new(UltTTTMCTSConfig::mcts_config(), UltTTTMCTSConfig::default());
    let mut mcts_ult_ttt_tree = UltTTTMCTSTree::new(expected_num_nodes);
    mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1);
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
                let time_elapsed = start.elapsed();
                if first_turn {
                    assert_eq!(
                        turn_counter, 0,
                        "Should have reset first_turn flag before receiving second input."
                    );
                    eprintln!("time of initial input: {:?}", time_elapsed);
                    if opponent_row >= 0 {
                        eprintln!(
                            "I'm second player. Tree size: {}",
                            mcts_ult_ttt_tree.get_tree_size()
                        );
                        turn_counter += 1;
                        let opp_action = (opponent_col as u8, opponent_row as u8);
                        game_data = UltTTTMCTSGame::apply_move(
                            &game_data,
                            &UltTTTMove::try_from(opp_action).unwrap(),
                        );
                        if !mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1) {
                            eprintln!("Reset root of secondary_mcts_ult_ttt.");
                        }
                    } else {
                        eprintln!("I'm first player.");
                    }
                } else {
                    eprintln!("time from opp perspective: {:?}", time_elapsed);
                    turn_counter += 1;
                    let opp_action = (opponent_col as u8, opponent_row as u8);
                    game_data = UltTTTMCTSGame::apply_move(
                        &game_data,
                        &UltTTTMove::try_from(opp_action).unwrap(),
                    );
                    if !mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1) {
                        eprintln!("Reset root after opponent move in turn {}.", turn_counter);
                    }
                }
                solver = None;
                input_received = true;
                instant_input_received = iir;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let time_elapsed_since_start = start.elapsed();
                if time_elapsed_since_start > time_out_codingame_input {
                    panic!("Timeout while waiting for codingame input");
                }
                let (instant_iterations, time_out_iterations) = if input_received {
                    (instant_input_received, time_out)
                } else {
                    (Instant::now(), time_out_no_rec_iterations)
                };
                while solver.is_none() && instant_iterations.elapsed() < time_out_iterations {
                    solver = mcts_ult_ttt.iterate(&mut mcts_ult_ttt_tree, turn_counter);
                    number_of_iterations += 1;
                }
                if input_received {
                    turn_counter += 1;
                    let (selected_move, win_probability) =
                        mcts_ult_ttt.select_move(&mut mcts_ult_ttt_tree);
                    game_data = UltTTTMCTSGame::apply_move(&game_data, selected_move);
                    selected_move.execute_action();
                    let my_time = instant_input_received.elapsed();
                    let guaranteed_outcome = mcts_ult_ttt_tree.get_guaranteed_outcome();
                    assert!(mcts_ult_ttt.set_root(&game_data, &mut mcts_ult_ttt_tree, 1));
                    let prune_pred =
                        |_: usize, _: usize| -> bool { turn_counter.is_multiple_of(2) };
                    let start_pruning = Instant::now();
                    mcts_ult_ttt_tree.prune_to_root_if(prune_pred);
                    let time_pruning = start_pruning.elapsed();
                    eprintln!(
                        "time from my perspective: {:?}\n\
                         time of pruning: {:?}\n\
                         total time of iterations: {:?}\n\
                         Iterations of turn {}: {}\n\
                         Size of tree: {}",
                        my_time,
                        time_pruning,
                        start.elapsed(),
                        turn_counter,
                        number_of_iterations,
                        mcts_ult_ttt_tree.get_tree_size()
                    );
                    eprintln!(
                        "Tree solved: {:?}\n\
                         minimum possible result: {:?}\n\
                         win probability: {}\n",
                        solver, guaranteed_outcome, win_probability,
                    );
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
#[derive(Debug, Clone, Copy, PartialEq)]
struct UltTTTMCTSConfig {
    base_config: BaseHeuristicConfig,
    control_base_weight: f32,
    control_progress_offset: f32,
    control_local_steepness: f32,
    control_global_steepness: f32,
    meta_cell_big_threat: f32,
    meta_cell_small_threat: f32,
    threat_steepness: f32,
    constraint_factor: f32,
    free_choice_constraint_factor: f32,
    direct_loss_value: f32,
}
impl UltTTTMCTSConfig {
    fn mcts_config() -> BaseConfig {
        BaseConfig {
            exploration_constant: 1.866,
            exploration_boost: 1.026,
            progressive_widening_constant: 2.242,
            progressive_widening_exponent: 0.478,
            early_cut_off_turn: 11,
            early_cut_off_depth: 11,
        }
    }
}
impl Default for UltTTTMCTSConfig {
    fn default() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseHeuristicConfig {
                progressive_widening_initial_threshold: 0.862,
                progressive_widening_decay_rate: 0.829,
                early_cut_off_lower_bound: 0.038,
                early_cut_off_upper_bound: 0.925,
                max_turn: Some(50),
            },
            control_base_weight: 0.352,
            control_progress_offset: 0.233,
            control_local_steepness: 0.292,
            control_global_steepness: 0.183,
            meta_cell_big_threat: 3.194,
            meta_cell_small_threat: 0.572,
            threat_steepness: 0.115,
            constraint_factor: 1.056,
            free_choice_constraint_factor: 1.849,
            direct_loss_value: 0.0,
        }
    }
}
impl HeuristicConfig for UltTTTMCTSConfig {
    fn progressive_widening_initial_threshold(&self) -> f32 {
        self.base_config.progressive_widening_initial_threshold
    }
    fn progressive_widening_decay_rate(&self) -> f32 {
        self.base_config.progressive_widening_decay_rate
    }
    fn early_cut_off_lower_bound(&self) -> f32 {
        self.base_config.early_cut_off_lower_bound
    }
    fn early_cut_off_upper_bound(&self) -> f32 {
        self.base_config.early_cut_off_upper_bound
    }
    fn max_turn(&self) -> Option<usize> {
        self.base_config.max_turn
    }
}
#[derive(Clone)]
struct UltTTTHeuristic {}
#[allow(clippy::too_many_arguments)]
impl UltTTTHeuristic {
    fn get_constraint_factors(
        previous_player: TwoPlayer,
        first_threats_of_mini_board: MyBitMap3x3,
        first_meta_threats: MyBitMap3x3,
        second_threats_of_mini_board: MyBitMap3x3,
        second_meta_threats: MyBitMap3x3,
        mini_board_index: CellIndex3x3,
        constraint_factor: f32,
        direct_loss_value: f32,
    ) -> Result<(f32, f32), TwoPlayerScore> {
        let mini_board_bit = mini_board_index.to_bit();
        match previous_player {
            TwoPlayer::First => {
                if second_threats_of_mini_board.0 > 0
                    && second_meta_threats.0 & mini_board_bit == mini_board_bit
                {
                    return Err(TwoPlayerScore {
                        first: direct_loss_value,
                        second: 1.0 - direct_loss_value,
                    });
                }
                let first_threat_overlap_ratio =
                    UltTTTHeuristic::get_threat_overlap_ratio_for_previous_player(
                        first_meta_threats,
                        second_threats_of_mini_board,
                    );
                Ok((
                    1.0 + first_threat_overlap_ratio * constraint_factor,
                    1.0 + (1.0 - first_threat_overlap_ratio) * constraint_factor,
                ))
            }
            TwoPlayer::Second => {
                if first_threats_of_mini_board.0 > 0
                    && first_meta_threats.0 & mini_board_bit == mini_board_bit
                {
                    return Err(TwoPlayerScore {
                        first: 1.0 - direct_loss_value,
                        second: direct_loss_value,
                    });
                }
                let second_threat_overlap_ratio =
                    UltTTTHeuristic::get_threat_overlap_ratio_for_previous_player(
                        second_meta_threats,
                        first_threats_of_mini_board,
                    );
                Ok((
                    1.0 + (1.0 - second_threat_overlap_ratio) * constraint_factor,
                    1.0 + second_threat_overlap_ratio * constraint_factor,
                ))
            }
        }
    }
    fn get_threat_overlap_ratio_for_previous_player(
        previous_player_meta_threats: MyBitMap3x3,
        current_player_threats: MyBitMap3x3,
    ) -> f32 {
        if current_player_threats.0 == 0 {
            return 0.0;
        }
        let num_previous_player_back_to_threat_line = (previous_player_meta_threats
            & current_player_threats)
            .0
            .count_ones();
        num_previous_player_back_to_threat_line as f32
            / current_player_threats.0.count_ones() as f32
    }
    fn normalized_tanh(first_score: f32, second_score: f32, steepness: f32) -> f32 {
        let delta_score = steepness * (first_score - second_score);
        (delta_score.tanh() + 1.0) / 2.0
    }
}
impl Heuristic<UltTTTMCTSGame, TwoPlayerScore> for UltTTTHeuristic {
    type Config = UltTTTMCTSConfig;
    fn evaluate_state(
        state: &<UltTTTMCTSGame as MCTSGame>::State,
        _heuristic_config: &Self::Config,
    ) -> TwoPlayerScore {
        state.expected_score
    }
    fn update_state(
        state: &mut <UltTTTMCTSGame as MCTSGame>::State,
        heuristic_config: &Self::Config,
    ) {
        let score = match UltTTTMCTSGame::evaluate(state) {
            Some(value) => {
                let score = TwoPlayerScore::from(value);
                <TwoPlayerScore as SimulationScore<UltTTTMCTSGame>>::get_player_score(
                    &score,
                    TwoPlayer::First,
                )
            }
            None => {
                let mut first_control_sum = 0.0;
                let mut second_control_sum = 0.0;
                let mut first_threat_sum = 0.0;
                let mut second_threat_sum = 0.0;
                let (mut first_meta_threats, mut second_meta_threats) =
                    state.meta_map.get_threats();
                for index in state
                    .status_map
                    .iterate()
                    .filter_map(|(i, s)| matches!(s, TicTacToeStatus::Tie).then_some(i))
                {
                    first_meta_threats.unset_cell(index);
                    second_meta_threats.unset_cell(index);
                }
                for (status_index, status) in state.status_map.iterate() {
                    match status {
                        TicTacToeStatus::Tie => {
                            continue;
                        }
                        TicTacToeStatus::First => {
                            first_control_sum += status_index.cell_weight();
                        }
                        TicTacToeStatus::Second => {
                            second_control_sum += status_index.cell_weight();
                        }
                        TicTacToeStatus::Vacant => {
                            let (first_control, second_control) =
                                state.map.get_cell(status_index).get_board_control();
                            let first_control_score = UltTTTHeuristic::normalized_tanh(
                                first_control,
                                second_control,
                                heuristic_config.control_local_steepness,
                            );
                            let second_control_score = 1.0 - first_control_score;
                            first_control_sum += first_control_score * status_index.cell_weight();
                            second_control_sum += second_control_score * status_index.cell_weight();
                            let (first_threats, second_threats) =
                                state.map.get_cell(status_index).get_threats();
                            let cell_weight = status_index.cell_weight();
                            let (
                                num_first_meta_threats,
                                num_first_meta_small_threats,
                                num_second_meta_threats,
                                num_second_meta_small_threats,
                            ) = state.meta_map.get_meta_cell_threats(status_index);
                            let first_meta_factor = 1.0
                                + heuristic_config.meta_cell_big_threat
                                    * num_first_meta_threats as f32
                                + heuristic_config.meta_cell_small_threat
                                    * num_first_meta_small_threats as f32;
                            let second_meta_factor = 1.0
                                + heuristic_config.meta_cell_big_threat
                                    * num_second_meta_threats as f32
                                + heuristic_config.meta_cell_small_threat
                                    * num_second_meta_small_threats as f32;
                            let constraint_factor = match state.next_action_constraint {
                                NextActionConstraint::MiniBoard(next_board)
                                    if status_index == next_board =>
                                {
                                    Some(heuristic_config.constraint_factor)
                                }
                                NextActionConstraint::MiniBoard(_) => None,
                                NextActionConstraint::None => {
                                    Some(heuristic_config.free_choice_constraint_factor)
                                }
                                NextActionConstraint::Init => {
                                    unreachable!("Init is reserved for initial tree root node.")
                                }
                            };
                            let (first_constraint_factor, second_constraint_factor) =
                                match constraint_factor {
                                    Some(factor) => match UltTTTHeuristic::get_constraint_factors(
                                        state.previous_player,
                                        first_threats,
                                        first_meta_threats,
                                        second_threats,
                                        second_meta_threats,
                                        status_index,
                                        factor,
                                        heuristic_config.direct_loss_value,
                                    ) {
                                        Ok((first_factor, second_factor)) => {
                                            (first_factor, second_factor)
                                        }
                                        Err(score) => {
                                            state.expected_score = score;
                                            return;
                                        }
                                    },
                                    None => (1.0, 1.0),
                                };
                            first_threat_sum += first_constraint_factor
                                * first_meta_factor
                                * cell_weight
                                * first_threats.0.count_ones() as f32;
                            second_threat_sum += second_constraint_factor
                                * second_meta_factor
                                * cell_weight
                                * second_threats.0.count_ones() as f32;
                        }
                    }
                }
                let played_cells = state
                    .status_map
                    .iterate()
                    .filter(|(_, s)| !matches!(s, TicTacToeStatus::Vacant))
                    .count();
                let progress = played_cells as f32 / 9.0;
                let control_weight = heuristic_config.control_base_weight
                    + heuristic_config.control_progress_offset * progress;
                let threat_weight = 1.0 - control_weight;
                control_weight
                    * UltTTTHeuristic::normalized_tanh(
                        first_control_sum,
                        second_control_sum,
                        heuristic_config.control_global_steepness,
                    )
                    + threat_weight
                        * UltTTTHeuristic::normalized_tanh(
                            first_threat_sum,
                            second_threat_sum,
                            heuristic_config.threat_steepness,
                        )
            }
        };
        state.expected_score = TwoPlayerScore {
            first: score,
            second: 1.0 - score,
        };
    }
}
#[derive(Clone)]
struct UltTTTSimulationPolicy;
impl<G, S, H, Config> SimulationPolicy<G, S, H, Config> for UltTTTSimulationPolicy
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig,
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
use std::cmp::Ordering;
use std::fmt::Write;
#[derive(Copy, Clone, PartialEq, Default)]
struct UltTTTMove {
    meta_index: CellIndex3x3,
    mini_index: CellIndex3x3,
}
impl TryFrom<(u8, u8)> for UltTTTMove {
    type Error = ();
    fn try_from(cg_coordinates: (u8, u8)) -> Result<Self, Self::Error> {
        let x_status = cg_coordinates.0 / 3;
        let y_status = cg_coordinates.1 / 3;
        let x_mini_board = cg_coordinates.0 % 3;
        let y_mini_board = cg_coordinates.1 % 3;
        Ok(UltTTTMove {
            meta_index: CellIndex3x3::try_from((x_status, y_status))?,
            mini_index: CellIndex3x3::try_from((x_mini_board, y_mini_board))?,
        })
    }
}
impl From<UltTTTMove> for (u8, u8) {
    fn from(player_move: UltTTTMove) -> (u8, u8) {
        let (x_status, y_status) = player_move.meta_index.into();
        let (x_mini_board, y_mini_board) = player_move.mini_index.into();
        let x = x_status * 3 + x_mini_board;
        let y = y_status * 3 + y_mini_board;
        (x, y)
    }
}
impl UltTTTMove {
    fn execute_action(&self) -> String {
        let mut action_commando_string = String::new();
        let action = <(u8, u8)>::from(*self);
        write!(action_commando_string, "{} {}", action.1, action.0).unwrap();
        println!("{}", action_commando_string);
        action_commando_string
    }
}
#[derive(Copy, Clone, PartialEq, Eq, Hash, Default)]
enum NextActionConstraint {
    #[default]
    Init,
    None,
    MiniBoard(CellIndex3x3),
}
#[derive(Copy, Clone, Default)]
struct UltTTT {
    map: MyMap3x3<TTTBitMap>,
    meta_map: TTTBitMap,
    status_map: MyMap3x3<TicTacToeStatus>,
    next_action_constraint: NextActionConstraint,
    current_player: TwoPlayer,
    previous_player: TwoPlayer,
    expected_score: TwoPlayerScore,
}
impl PartialEq for UltTTT {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
            && self.meta_map == other.meta_map
            && self.status_map == other.status_map
            && self.next_action_constraint == other.next_action_constraint
            && self.current_player == other.current_player
            && self.previous_player == other.previous_player
    }
}
impl Eq for UltTTT {}
impl Hash for UltTTT {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.map.hash(state);
        self.meta_map.hash(state);
        self.status_map.hash(state);
        self.next_action_constraint.hash(state);
        self.current_player.hash(state);
        self.previous_player.hash(state);
    }
}
impl UltTTT {
    fn new() -> Self {
        UltTTT {
            map: MyMap3x3::new(),
            meta_map: TTTBitMap::new(),
            status_map: MyMap3x3::new(),
            next_action_constraint: NextActionConstraint::Init,
            current_player: TwoPlayer::First,
            previous_player: TwoPlayer::Second,
            expected_score: TwoPlayerScore::default(),
        }
    }
    fn next_player(&mut self) {
        self.previous_player = self.current_player;
        self.current_player = self.current_player.next_player();
    }
}
type HPWDefaultTTT =
    HeuristicProgressiveWidening<UltTTTMCTSGame, TwoPlayerScore, UltTTTHeuristic, BaseConfig>;
#[derive(Debug, Clone, PartialEq)]
struct UltTTTMCTSGame {}
impl MCTSGame for UltTTTMCTSGame {
    type State = UltTTT;
    type Move = UltTTTMove;
    type Player = TwoPlayer;
    type Outcome = TwoPlayerOutcome;
    fn available_moves<'a>(state: &'a Self::State) -> Box<dyn Iterator<Item = Self::Move> + 'a> {
        match state.next_action_constraint {
            NextActionConstraint::Init => Box::new(
                state
                    .map
                    .get_cell(CellIndex3x3::MM)
                    .iter_free()
                    .map(|mini_index| UltTTTMove {
                        mini_index,
                        meta_index: CellIndex3x3::MM,
                    }),
            ),
            NextActionConstraint::MiniBoard(constraint) => Box::new(
                state
                    .map
                    .get_cell(constraint)
                    .iter_free()
                    .map(move |mini_index| UltTTTMove {
                        mini_index,
                        meta_index: constraint,
                    }),
            ),
            NextActionConstraint::None => Box::new(
                state
                    .status_map
                    .iterate()
                    .filter_map(|(i, c)| match c {
                        TicTacToeStatus::Vacant => Some(i),
                        _ => None,
                    })
                    .flat_map(|meta_index| {
                        state
                            .map
                            .get_cell(meta_index)
                            .iter_free()
                            .map(move |mini_index| UltTTTMove {
                                mini_index,
                                meta_index,
                            })
                    }),
            ),
        }
    }
    fn apply_move(state: &Self::State, mv: &Self::Move) -> Self::State {
        let mut new_state = *state;
        match state.current_player {
            TwoPlayer::First => {
                new_state
                    .map
                    .get_cell_mut(mv.meta_index)
                    .set_first(mv.mini_index);
            }
            TwoPlayer::Second => {
                new_state
                    .map
                    .get_cell_mut(mv.meta_index)
                    .set_second(mv.mini_index);
            }
        }
        match new_state.map.get_cell(mv.meta_index).get_status() {
            TicTacToeStatus::First => {
                new_state.meta_map.set_first(mv.meta_index);
                new_state
                    .status_map
                    .set_cell(mv.meta_index, TicTacToeStatus::First);
            }
            TicTacToeStatus::Second => {
                new_state.meta_map.set_second(mv.meta_index);
                new_state
                    .status_map
                    .set_cell(mv.meta_index, TicTacToeStatus::Second);
            }
            TicTacToeStatus::Tie => {
                new_state
                    .status_map
                    .set_cell(mv.meta_index, TicTacToeStatus::Tie);
            }
            TicTacToeStatus::Vacant => (),
        }
        new_state.next_action_constraint =
            if new_state.status_map.get_cell(mv.mini_index).is_vacant() {
                NextActionConstraint::MiniBoard(mv.mini_index)
            } else {
                NextActionConstraint::None
            };
        new_state.next_player();
        new_state
    }
    fn evaluate(state: &Self::State) -> Option<Self::Outcome> {
        let mut status = state.meta_map.get_status();
        if status == TicTacToeStatus::Tie
            || (status == TicTacToeStatus::Vacant
                && state
                    .status_map
                    .iterate()
                    .all(|(_, s)| !matches!(s, TicTacToeStatus::Vacant)))
        {
            let first_cells = state.meta_map.count_first_cells();
            let second_cells = state.meta_map.count_second_cells();
            status = match first_cells.cmp(&second_cells) {
                Ordering::Greater => TicTacToeStatus::First,
                Ordering::Less => TicTacToeStatus::Second,
                Ordering::Equal => TicTacToeStatus::Tie,
            };
        }
        status.evaluate()
    }
    fn current_player(state: &Self::State) -> TwoPlayer {
        state.current_player
    }
    fn previous_player(state: &Self::State) -> TwoPlayer {
        state.previous_player
    }
}
use std::convert::TryFrom;
use std::ops::BitAnd;
use std::ops::BitAndAssign;
use std::ops::BitOr;
use std::ops::BitOrAssign;
use std::ops::Not;
#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
enum CellIndex3x3 {
    #[default]
    TL = 0,
    TM = 1,
    TR = 2,
    ML = 3,
    MM = 4,
    MR = 5,
    BL = 6,
    BM = 7,
    BR = 8,
}
impl CellIndex3x3 {
    const ALL_CELLS: [CellIndex3x3; 9] = [
        CellIndex3x3::TL,
        CellIndex3x3::TM,
        CellIndex3x3::TR,
        CellIndex3x3::ML,
        CellIndex3x3::MM,
        CellIndex3x3::MR,
        CellIndex3x3::BL,
        CellIndex3x3::BM,
        CellIndex3x3::BR,
    ];
    fn cell_weight(&self) -> f32 {
        match self {
            CellIndex3x3::MM => 4.0,
            CellIndex3x3::TL | CellIndex3x3::TR | CellIndex3x3::BL | CellIndex3x3::BR => 3.0,
            CellIndex3x3::TM | CellIndex3x3::ML | CellIndex3x3::MR | CellIndex3x3::BM => 2.0,
        }
    }
    fn to_bit(&self) -> u16 {
        1 << *self as u32
    }
}
impl From<CellIndex3x3> for usize {
    fn from(cell: CellIndex3x3) -> Self {
        cell as usize
    }
}
impl TryFrom<usize> for CellIndex3x3 {
    type Error = ();
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(CellIndex3x3::TL),
            1 => Ok(CellIndex3x3::TM),
            2 => Ok(CellIndex3x3::TR),
            3 => Ok(CellIndex3x3::ML),
            4 => Ok(CellIndex3x3::MM),
            5 => Ok(CellIndex3x3::MR),
            6 => Ok(CellIndex3x3::BL),
            7 => Ok(CellIndex3x3::BM),
            8 => Ok(CellIndex3x3::BR),
            _ => Err(()),
        }
    }
}
impl TryFrom<(u8, u8)> for CellIndex3x3 {
    type Error = ();
    fn try_from(value: (u8, u8)) -> Result<Self, Self::Error> {
        match value {
            (0, 0) => Ok(CellIndex3x3::TL),
            (0, 1) => Ok(CellIndex3x3::TM),
            (0, 2) => Ok(CellIndex3x3::TR),
            (1, 0) => Ok(CellIndex3x3::ML),
            (1, 1) => Ok(CellIndex3x3::MM),
            (1, 2) => Ok(CellIndex3x3::MR),
            (2, 0) => Ok(CellIndex3x3::BL),
            (2, 1) => Ok(CellIndex3x3::BM),
            (2, 2) => Ok(CellIndex3x3::BR),
            _ => Err(()),
        }
    }
}
impl From<CellIndex3x3> for (u8, u8) {
    fn from(cell: CellIndex3x3) -> Self {
        match cell {
            CellIndex3x3::TL => (0, 0),
            CellIndex3x3::TM => (0, 1),
            CellIndex3x3::TR => (0, 2),
            CellIndex3x3::ML => (1, 0),
            CellIndex3x3::MM => (1, 1),
            CellIndex3x3::MR => (1, 2),
            CellIndex3x3::BL => (2, 0),
            CellIndex3x3::BM => (2, 1),
            CellIndex3x3::BR => (2, 2),
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
struct MyMap3x3<T> {
    cells: [T; 9],
}
impl<T: Default + Clone + Copy> MyMap3x3<T> {
    fn new() -> Self {
        MyMap3x3 {
            cells: [T::default(); 9],
        }
    }
    fn get_cell(&self, index: CellIndex3x3) -> &T {
        &self.cells[usize::from(index)]
    }
    fn get_cell_mut(&mut self, index: CellIndex3x3) -> &mut T {
        &mut self.cells[usize::from(index)]
    }
    fn set_cell(&mut self, index: CellIndex3x3, value: T) {
        self.cells[usize::from(index)] = value;
    }
    fn iterate(&self) -> impl Iterator<Item = (CellIndex3x3, &T)> {
        self.cells
            .iter()
            .enumerate()
            .map(|(i, cell)| (CellIndex3x3::try_from(i).unwrap(), cell))
    }
}
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
struct MyBitMap3x3(u16);
impl MyBitMap3x3 {
    const ONES: MyBitMap3x3 = MyBitMap3x3(0b111_111_111);
    const TOP: MyBitMap3x3 = MyBitMap3x3(0b000_000_111);
    const MLR: MyBitMap3x3 = MyBitMap3x3(0b000_111_000);
    const BOTTOM: MyBitMap3x3 = MyBitMap3x3(0b111_000_000);
    const LEFT: MyBitMap3x3 = MyBitMap3x3(0b001_001_001);
    const MTB: MyBitMap3x3 = MyBitMap3x3(0b010_010_010);
    const RIGHT: MyBitMap3x3 = MyBitMap3x3(0b100_100_100);
    const TLBR: MyBitMap3x3 = MyBitMap3x3(0b100_010_001);
    const TRBL: MyBitMap3x3 = MyBitMap3x3(0b001_010_100);
    const SCORE_LINES: [MyBitMap3x3; 8] = [
        Self::TOP,
        Self::MLR,
        Self::BOTTOM,
        Self::LEFT,
        Self::MTB,
        Self::RIGHT,
        Self::TLBR,
        Self::TRBL,
    ];
    fn new() -> Self {
        MyBitMap3x3::default()
    }
    fn get_cell(&self, index: CellIndex3x3) -> bool {
        let mask = index.to_bit();
        self.0 & mask == mask
    }
    fn set_cell(&mut self, index: CellIndex3x3) {
        self.0 |= index.to_bit();
    }
    fn unset_cell(&mut self, index: CellIndex3x3) {
        self.0 &= !index.to_bit();
    }
}
impl BitAnd for MyBitMap3x3 {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}
impl BitAndAssign for MyBitMap3x3 {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}
impl BitOr for MyBitMap3x3 {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}
impl BitOrAssign for MyBitMap3x3 {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}
impl Not for MyBitMap3x3 {
    type Output = Self;
    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}
#[derive(Debug, Clone, PartialEq)]
struct BaseConfig {
    exploration_constant: f32,
    exploration_boost: f32,
    progressive_widening_constant: f32,
    progressive_widening_exponent: f32,
    early_cut_off_turn: usize,
    early_cut_off_depth: usize,
}
impl MCTSConfig for BaseConfig {
    fn exploration_constant(&self) -> f32 {
        self.exploration_constant
    }
    fn exploration_boost(&self) -> f32 {
        self.exploration_boost
    }
    fn progressive_widening_constant(&self) -> f32 {
        self.progressive_widening_constant
    }
    fn progressive_widening_exponent(&self) -> f32 {
        self.progressive_widening_exponent
    }
    fn early_cut_off_turn(&self) -> usize {
        self.early_cut_off_turn
    }
    fn early_cut_off_depth(&self) -> usize {
        self.early_cut_off_depth
    }
}
use rand::prelude::SliceRandom;
use rand::rng;
#[derive(Clone)]
struct HeuristicProgressiveWidening<G, S, H, Config>
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig,
{
    unexpanded_objects: Option<Vec<(f32, MCTSObject<G>)>>,
    phantom: std::marker::PhantomData<(S, H, Config)>,
}
impl<G, S, H, Config> Default for HeuristicProgressiveWidening<G, S, H, Config>
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig,
{
    fn default() -> Self {
        Self {
            unexpanded_objects: None,
            phantom: std::marker::PhantomData,
        }
    }
}
impl<G, S, H, Config> HeuristicProgressiveWidening<G, S, H, Config>
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig,
{
    fn allowed_children(visits: usize, mcts_config: &Config) -> usize {
        if visits == 0 {
            1
        } else {
            (mcts_config.progressive_widening_constant()
                * (visits as f32).powf(mcts_config.progressive_widening_exponent()))
            .floor() as usize
        }
    }
    fn threshold(visits: usize, heuristic_config: &H::Config) -> f32 {
        heuristic_config.progressive_widening_initial_threshold()
            * heuristic_config
                .progressive_widening_decay_rate()
                .powi(visits as i32)
    }
}
impl<G, S, H, Config> ExpansionPolicy<G, S, H, Config>
    for HeuristicProgressiveWidening<G, S, H, Config>
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig,
{
    fn should_expand(
        &self,
        visits: usize,
        num_children: usize,
        mcts_config: &Config,
        heuristic_config: &H::Config,
    ) -> bool {
        let threshold = Self::threshold(visits, heuristic_config);
        if let Some(states) = &self.unexpanded_objects
            && num_children < Self::allowed_children(visits, mcts_config)
            && states.iter().any(|(score, _)| *score >= threshold)
        {
            true
        } else {
            false
        }
    }
    fn pop_expandable_object(
        &mut self,
        current_turn: usize,
        state: &G::State,
        visits: usize,
        num_children: usize,
        force: bool,
        mcts_config: &Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G> {
        if let Some(max_turn) = heuristic_config.max_turn()
            && current_turn > max_turn
        {
            if let Some(states) = &mut self.unexpanded_objects {
                if force || num_children < Self::allowed_children(visits, mcts_config) {
                    states.pop().map(|(_, o)| o).unwrap_or(MCTSObject::None)
                } else {
                    MCTSObject::None
                }
            } else {
                let mut objects = G::available_moves(state)
                    .map(|mv| (0.0, MCTSObject::Move(mv)))
                    .collect::<Vec<_>>();
                objects.shuffle(&mut rng());
                let mv = objects.pop().map(|(_, mv)| mv).unwrap_or(MCTSObject::None);
                self.unexpanded_objects = Some(objects);
                mv
            }
        } else if let Some(objects) = &mut self.unexpanded_objects {
            let threshold = Self::threshold(visits, heuristic_config);
            if force
                || (num_children < Self::allowed_children(visits, mcts_config)
                    && objects.iter().any(|(score, _)| *score >= threshold))
            {
                objects.pop().map(|(_, m)| m).unwrap_or(MCTSObject::None)
            } else {
                MCTSObject::None
            }
        } else {
            let mut heuristic_states = G::available_moves(state)
                .map(|mv| {
                    let mut new_state = G::apply_move(state, &mv);
                    H::update_state(&mut new_state, heuristic_config);
                    (
                        H::evaluate_state(state, heuristic_config)
                            .get_player_score(G::current_player(state)),
                        MCTSObject::State(mv, new_state),
                    )
                })
                .collect::<Vec<_>>();
            heuristic_states.shuffle(&mut rng());
            heuristic_states.sort_unstable_by(|a, b| {
                a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)
            });
            let state = heuristic_states
                .pop()
                .map(|(_, m)| m)
                .unwrap_or(MCTSObject::None);
            self.unexpanded_objects = Some(heuristic_states);
            state
        }
    }
    fn is_fully_expanded(&self) -> bool {
        if let Some(objects) = &self.unexpanded_objects {
            objects.is_empty()
        } else {
            false
        }
    }
}
#[derive(Clone)]
struct MostVisitedAndMaxMean;
impl<G> SelectMovePolicy<G> for MostVisitedAndMaxMean
where
    G: MCTSGame,
{
    fn select<'a, I>(c: I) -> Option<(&'a G::Move, f32)>
    where
        I: Iterator<Item = (&'a G::Move, MoveStats)>,
    {
        c.max_by(|(_, a), (_, b)| {
            a.visits_from_parent
                .cmp(&b.visits_from_parent)
                .then_with(|| {
                    (a.accumulated_value / a.acc_visits as f32)
                        .total_cmp(&(b.accumulated_value / b.acc_visits as f32))
                })
        })
        .map(|(m, ms)| (m, ms.get_win_probability()))
    }
}
#[derive(Clone)]
struct HeuristicCutoff {}
impl<G, S, H, Config> SimulationPolicy<G, S, H, Config> for HeuristicCutoff
where
    G: MCTSGame,
    S: SimulationScore<G>,
    H: Heuristic<G, S>,
    Config: MCTSConfig,
{
    fn should_cutoff(
        current_turn: usize,
        state: &G::State,
        depth: usize,
        mcts_config: &Config,
        heuristic_config: &H::Config,
    ) -> Option<S> {
        if depth.is_multiple_of(mcts_config.early_cut_off_turn().min(1)) {
            if let Some(max_turn) = heuristic_config.max_turn()
                && current_turn > max_turn
            {
                None
            } else {
                let heuristic = H::evaluate_state(state, heuristic_config);
                let previous_player_score = heuristic.get_player_score(G::previous_player(state));
                if depth >= mcts_config.early_cut_off_depth()
                    || previous_player_score <= heuristic_config.early_cut_off_lower_bound()
                    || previous_player_score >= heuristic_config.early_cut_off_upper_bound()
                {
                    Some(heuristic)
                } else {
                    None
                }
            }
        } else {
            None
        }
    }
}
#[derive(Debug, Clone, Copy)]
struct TwoPlayerScore {
    first: f32,
    second: f32,
}
impl Default for TwoPlayerScore {
    fn default() -> Self {
        TwoPlayerScore {
            first: 0.5,
            second: 0.5,
        }
    }
}
impl From<TwoPlayerOutcome> for TwoPlayerScore {
    fn from(value: TwoPlayerOutcome) -> Self {
        match value {
            TwoPlayerOutcome::Draw => TwoPlayerScore::default(),
            TwoPlayerOutcome::FirstIsWinner => TwoPlayerScore {
                first: 1.0,
                second: 0.0,
            },
            TwoPlayerOutcome::SecondIsWinner => TwoPlayerScore {
                first: 0.0,
                second: 1.0,
            },
        }
    }
}
impl<G> SimulationScore<G> for TwoPlayerScore
where
    G: MCTSGame<Player = TwoPlayer, Outcome = TwoPlayerOutcome>,
{
    fn get_player_score(&self, player: G::Player) -> f32 {
        match player {
            TwoPlayer::First => self.first,
            TwoPlayer::Second => self.second,
        }
    }
}
use std::ops::Neg;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum WinDrawLoss {
    Loss,
    Draw,
    Win,
}
impl Neg for WinDrawLoss {
    type Output = Self;
    fn neg(self) -> Self::Output {
        match self {
            WinDrawLoss::Draw => WinDrawLoss::Draw,
            WinDrawLoss::Loss => WinDrawLoss::Win,
            WinDrawLoss::Win => WinDrawLoss::Loss,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct SolverBounds<G: MCTSGame<Player = TwoPlayer, Outcome = TwoPlayerOutcome>> {
    pessimistic: WinDrawLoss,
    optimistic: WinDrawLoss,
    phantom: std::marker::PhantomData<G>,
}
impl<G: MCTSGame<Player = TwoPlayer, Outcome = TwoPlayerOutcome>> Default for SolverBounds<G> {
    fn default() -> Self {
        Self {
            pessimistic: WinDrawLoss::Loss,
            optimistic: WinDrawLoss::Win,
            phantom: std::marker::PhantomData,
        }
    }
}
impl<G: MCTSGame<Player = TwoPlayer, Outcome = TwoPlayerOutcome>> SolverBounds<G> {
    fn best_for_parent(&self) -> WinDrawLoss {
        -self.pessimistic
    }
    fn worst_for_parent(&self) -> WinDrawLoss {
        -self.optimistic
    }
}
impl<G: MCTSGame<Player = TwoPlayer, Outcome = TwoPlayerOutcome>> SolverPolicy<G>
    for SolverBounds<G>
{
    fn set_outcome(&mut self, outcome: G::Outcome, current_player: G::Player) {
        match (outcome, current_player) {
            (TwoPlayerOutcome::Draw, _) => {
                self.pessimistic = WinDrawLoss::Draw;
                self.optimistic = WinDrawLoss::Draw;
            }
            (TwoPlayerOutcome::FirstIsWinner, TwoPlayer::First)
            | (TwoPlayerOutcome::SecondIsWinner, TwoPlayer::Second) => {
                self.pessimistic = WinDrawLoss::Win;
                self.optimistic = WinDrawLoss::Win;
            }
            (TwoPlayerOutcome::SecondIsWinner, TwoPlayer::First)
            | (TwoPlayerOutcome::FirstIsWinner, TwoPlayer::Second) => {
                self.pessimistic = WinDrawLoss::Loss;
                self.optimistic = WinDrawLoss::Loss;
            }
        }
    }
    fn get_outcome(&self, current_player: G::Player) -> Option<G::Outcome> {
        if self.optimistic == self.pessimistic {
            self.get_guaranteed_outcome(current_player)
        } else {
            None
        }
    }
    fn filter_selection(&self, child: &Self) -> bool {
        child.best_for_parent() > self.pessimistic
    }
    fn update<'a>(
        &'a mut self,
        children: impl Iterator<Item = &'a Self>,
        is_fully_expanded: bool,
    ) -> bool {
        let (optimistic, pessimistic) = children.fold(
            (
                if is_fully_expanded {
                    WinDrawLoss::Loss
                } else {
                    WinDrawLoss::Win
                },
                WinDrawLoss::Loss,
            ),
            |(o, p), c| (o.max(c.best_for_parent()), p.max(c.worst_for_parent())),
        );
        let out = self.optimistic != optimistic || self.pessimistic != pessimistic;
        self.optimistic = optimistic;
        self.pessimistic = pessimistic;
        out
    }
    fn get_guaranteed_outcome(&self, current_player: G::Player) -> Option<G::Outcome> {
        Some(match (self.pessimistic, current_player) {
            (WinDrawLoss::Draw, _) => TwoPlayerOutcome::Draw,
            (WinDrawLoss::Win, TwoPlayer::First) | (WinDrawLoss::Loss, TwoPlayer::Second) => {
                TwoPlayerOutcome::FirstIsWinner
            }
            (WinDrawLoss::Win, TwoPlayer::Second) | (WinDrawLoss::Loss, TwoPlayer::First) => {
                TwoPlayerOutcome::SecondIsWinner
            }
        })
    }
    fn filter_select_move(&self, child: &Self) -> bool {
        self.optimistic == WinDrawLoss::Loss
            || (child.best_for_parent() > WinDrawLoss::Loss
                && child.worst_for_parent() >= self.pessimistic)
    }
}
#[derive(Clone)]
struct DynamicCWithExplorationBoost {}
impl<G, Config> UCTPolicy<G, Config> for DynamicCWithExplorationBoost
where
    G: MCTSGame,
    Config: MCTSConfig,
{
    fn exploration_score(visits: usize, parent_visits: usize, mcts_config: &Config) -> f32 {
        if visits == 0 {
            return f32::INFINITY;
        }
        let factor = mcts_config.exploration_boost();
        let dynamic_c =
            mcts_config.exploration_constant() * factor / (1.0 + (visits as f32).sqrt());
        dynamic_c * ((parent_visits as f32).ln() / visits as f32).sqrt()
    }
}
#[derive(Debug, Clone, Copy)]
enum TwoPlayerOutcome {
    FirstIsWinner,
    SecondIsWinner,
    Draw,
}
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
enum TwoPlayer {
    #[default]
    First,
    Second,
}
impl TwoPlayer {
    fn next_player(&self) -> Self {
        match self {
            TwoPlayer::First => TwoPlayer::Second,
            TwoPlayer::Second => TwoPlayer::First,
        }
    }
}
impl GamePlayer for TwoPlayer {}
#[derive(Debug, Clone, Copy, PartialEq)]
struct BaseHeuristicConfig {
    progressive_widening_initial_threshold: f32,
    progressive_widening_decay_rate: f32,
    early_cut_off_lower_bound: f32,
    early_cut_off_upper_bound: f32,
    max_turn: Option<usize>,
}
impl Default for BaseHeuristicConfig {
    fn default() -> Self {
        BaseHeuristicConfig {
            progressive_widening_initial_threshold: 0.8,
            progressive_widening_decay_rate: 0.95,
            early_cut_off_lower_bound: 0.05,
            early_cut_off_upper_bound: 0.95,
            max_turn: None,
        }
    }
}
impl HeuristicConfig for BaseHeuristicConfig {
    fn progressive_widening_initial_threshold(&self) -> f32 {
        self.progressive_widening_initial_threshold
    }
    fn progressive_widening_decay_rate(&self) -> f32 {
        self.progressive_widening_decay_rate
    }
    fn early_cut_off_lower_bound(&self) -> f32 {
        self.early_cut_off_lower_bound
    }
    fn early_cut_off_upper_bound(&self) -> f32 {
        self.early_cut_off_upper_bound
    }
    fn max_turn(&self) -> Option<usize> {
        self.max_turn
    }
}
use std::collections::HashMap;
use std::ops::SubAssign;
#[derive(Clone)]
struct TranspositionHashMap<State, ID>
where
    State: Eq + std::hash::Hash + Clone + Sync + Send,
    ID: Clone + Sync + Send,
{
    table: HashMap<State, ID>,
}
impl<State, ID> TranspositionTable<State, ID> for TranspositionHashMap<State, ID>
where
    State: Eq + std::hash::Hash + Clone + Sync + Send,
    ID: Copy + Clone + Sync + Send + PartialOrd + SubAssign,
{
    fn new(expected_num_nodes: usize) -> Self {
        Self {
            table: HashMap::with_capacity(expected_num_nodes),
        }
    }
    fn get(&self, state: &State) -> Option<&ID> {
        self.table.get(state)
    }
    fn insert(&mut self, state: State, value: ID) {
        assert!(self.table.insert(state, value).is_none());
    }
    fn update_ids(&mut self, min_id: ID) {
        self.table
            .extract_if(|_k, v| {
                if *v >= min_id {
                    *v -= min_id;
                    false
                } else {
                    true
                }
            })
            .count();
    }
    fn clear(&mut self) {
        self.table.clear();
    }
}
#[derive(Clone)]
struct BaseEdge<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    mv: G::Move,
    uct_cache: UC,
    phantom: std::marker::PhantomData<(H, A)>,
}
impl<G, H, A, UC> MCTSEdge<G, H, A> for BaseEdge<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    fn new(mv: G::Move) -> Self {
        Self {
            mv,
            uct_cache: UC::default(),
            phantom: std::marker::PhantomData,
        }
    }
    fn get_move(&self) -> &G::Move {
        &self.mv
    }
    fn calc_exploitation_score(&self) -> f32 {
        self.uct_cache.calc_exploitation_score()
    }
    fn calc_exploration_score(&mut self, parent_visits: usize, mcts_config: &A::Config) -> f32 {
        self.uct_cache
            .calc_exploration_score(parent_visits, mcts_config)
    }
    fn update_stats(&mut self, result: f32) {
        self.uct_cache.update_stats(result);
    }
    fn get_visits(&self) -> Option<usize> {
        self.uct_cache.get_visits()
    }
    fn get_accumulated_value(&self) -> Option<f32> {
        self.uct_cache.get_accumulated_value()
    }
}
#[derive(Clone)]
struct BaseNode<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    state: G::State,
    uct_cache: UC,
    expansion_policy: A::Expansion,
    solver: A::Solver,
}
impl<G, H, A, UC> MCTSNode<G, H, A> for BaseNode<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    fn new(state: G::State) -> Self {
        BaseNode {
            state,
            uct_cache: UC::default(),
            expansion_policy: A::Expansion::default(),
            solver: A::Solver::default(),
        }
    }
    fn get_state(&self) -> &G::State {
        &self.state
    }
    fn calc_exploitation_score(&self) -> f32 {
        self.uct_cache.calc_exploitation_score()
    }
    fn calc_exploration_score(&mut self, parent_visits: usize, mcts_config: &A::Config) -> f32 {
        self.uct_cache
            .calc_exploration_score(parent_visits, mcts_config)
    }
    fn update_stats(&mut self, result: f32) {
        self.uct_cache.update_stats(result);
    }
    fn get_visits(&self) -> Option<usize> {
        self.uct_cache.get_visits()
    }
    fn get_accumulated_value(&self) -> Option<f32> {
        self.uct_cache.get_accumulated_value()
    }
    fn should_expand(
        &self,
        visits: usize,
        num_children: usize,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> bool {
        self.expansion_policy
            .should_expand(visits, num_children, mcts_config, heuristic_config)
    }
    fn pop_expandable_object(
        &mut self,
        current_turn: usize,
        visits: usize,
        num_children: usize,
        force: bool,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G> {
        let (state, ep) = (&self.state, &mut self.expansion_policy);
        ep.pop_expandable_object(
            current_turn,
            state,
            visits,
            num_children,
            force,
            mcts_config,
            heuristic_config,
        )
    }
    fn is_fully_expanded(&self) -> bool {
        self.expansion_policy.is_fully_expanded()
    }
    fn set_outcome(&mut self, outcome: G::Outcome) {
        self.solver
            .set_outcome(outcome, G::current_player(&self.state));
    }
    fn get_outcome(&self) -> Option<G::Outcome> {
        self.solver.get_outcome(G::current_player(&self.state))
    }
    fn filter_selection(&self, child: &Self) -> bool {
        self.solver.filter_selection(&child.solver)
    }
    fn update_solver<'a>(&'a mut self, children: impl Iterator<Item = &'a Self>) -> bool {
        let is_fully_expanded = self.expansion_policy.is_fully_expanded();
        self.solver
            .update(children.map(|c| &c.solver), is_fully_expanded)
    }
    fn filter_select_move(&self, child: &Self) -> bool {
        self.solver.filter_select_move(&child.solver)
    }
}
impl<G, H, A, UC> GuaranteedOutcome<G> for BaseNode<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    fn get_guaranteed_outcome(&self) -> Option<G::Outcome> {
        self.solver
            .get_guaranteed_outcome(G::current_player(&self.state))
    }
}
#[derive(Clone)]
struct HybridWithScoreCache;
impl<G, H, A> UCTStatsPolicy<G, H, A> for HybridWithScoreCache
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
{
    type Node = ExploitationOnlyWithScoreCache;
    type Edge = ExplorationOnlyWithScoreCache;
}
#[derive(Clone, Default)]
struct ExploitationOnlyWithScoreCache {
    visits: usize,
    accumulated_value: f32,
    exploitation_score: f32,
}
impl<G, UCT, Config> UCTCache<G, UCT, Config> for ExploitationOnlyWithScoreCache
where
    G: MCTSGame,
    UCT: UCTPolicy<G, Config>,
    Config: MCTSConfig,
{
    fn calc_exploitation_score(&self) -> f32 {
        self.exploitation_score
    }
    fn update_stats(&mut self, result: f32) {
        self.visits += 1;
        self.accumulated_value += result;
        self.exploitation_score = UCT::exploitation_score(self.accumulated_value, self.visits);
    }
    fn get_visits(&self) -> Option<usize> {
        Some(self.visits)
    }
    fn get_accumulated_value(&self) -> Option<f32> {
        Some(self.accumulated_value)
    }
}
#[derive(Clone, Default)]
struct ExplorationOnlyWithScoreCache {
    visits: usize,
    exploration_score: f32,
    parent_visits: usize,
}
impl<G, UCT, Config> UCTCache<G, UCT, Config> for ExplorationOnlyWithScoreCache
where
    G: MCTSGame,
    UCT: UCTPolicy<G, Config>,
    Config: MCTSConfig,
{
    fn calc_exploration_score(&mut self, parent_visits: usize, mcts_config: &Config) -> f32 {
        if self.parent_visits != parent_visits {
            self.exploration_score =
                UCT::exploration_score(self.visits, parent_visits, mcts_config);
            self.parent_visits = parent_visits;
        }
        self.exploration_score
    }
    fn update_stats(&mut self, _result: f32) {
        self.visits += 1;
    }
    fn get_visits(&self) -> Option<usize> {
        Some(self.visits)
    }
}
type TwoPlayerPlainMCTS<G, H, MC, UP, EP, SP, MP, SO> =
    PlainMCTS<G, H, MC, UP, EP, SP, TwoPlayerScore, MP, SO>;
#[derive(Clone, Copy)]
struct PlainMCTS<G, H, MC, UP, EP, SP, SS, MP, SO>
where
    G: MCTSGame,
    H: Heuristic<G, SS>,
    MC: MCTSConfig,
    UP: UCTPolicy<G, MC>,
    EP: ExpansionPolicy<G, SS, H, MC>,
    SP: SimulationPolicy<G, SS, H, MC>,
    SS: SimulationScore<G>,
    MP: SelectMovePolicy<G>,
    SO: SolverPolicy<G>,
{
    mcts_config: MC,
    heuristic_config: H::Config,
    phantom: std::marker::PhantomData<(UP, EP, SP, MP, SO)>,
}
impl<G, H, MC, UP, EP, SP, SS, MP, SO> PlainMCTS<G, H, MC, UP, EP, SP, SS, MP, SO>
where
    G: MCTSGame,
    H: Heuristic<G, SS>,
    MC: MCTSConfig,
    UP: UCTPolicy<G, MC>,
    EP: ExpansionPolicy<G, SS, H, MC>,
    SP: SimulationPolicy<G, SS, H, MC>,
    SS: SimulationScore<G>,
    MP: SelectMovePolicy<G>,
    SO: SolverPolicy<G>,
{
    fn new(mcts_config: MC, heuristic_config: H::Config) -> Self {
        Self {
            mcts_config,
            heuristic_config,
            phantom: std::marker::PhantomData,
        }
    }
}
impl<G, H, MC, UP, EP, SP, SS, MP, SO> MCTSAlgo<G, H>
    for PlainMCTS<G, H, MC, UP, EP, SP, SS, MP, SO>
where
    G: MCTSGame,
    H: Heuristic<G, SS>,
    MC: MCTSConfig,
    UP: UCTPolicy<G, MC>,
    EP: ExpansionPolicy<G, SS, H, MC>,
    SP: SimulationPolicy<G, SS, H, MC>,
    SS: SimulationScore<G>,
    MP: SelectMovePolicy<G>,
    SO: SolverPolicy<G>,
{
    type Config = MC;
    type UCT = UP;
    type Expansion = EP;
    type Simulation = SP;
    type MoveSelect = MP;
    type Solver = SO;
    type Score = SS;
    fn set_root(
        &self,
        state: &G::State,
        tree: &mut impl MCTSTree<G, H, Self>,
        max_depth: usize,
    ) -> bool {
        if let Some(root_id) = tree.root_id()
            && let Some(node_of_state_id) = tree.get_node_id(state, root_id, max_depth)
        {
            tree.set_root(node_of_state_id);
            return true;
        }
        tree.init_root(state.clone());
        false
    }
    fn iterate(
        &self,
        tree: &mut impl MCTSTree<G, H, Self>,
        current_turn: usize,
    ) -> Option<G::Outcome> {
        let mut current_path_node = tree.root_path_node();
        if let Some(outcome) = tree.get_target_outcome(current_path_node) {
            return Some(outcome);
        }
        let mut path = vec![current_path_node];
        'selection_and_expansion: loop {
            let mut force_expansion = false;
            while tree.count_children(tree.target(current_path_node)) > 0 {
                if tree.get_target_outcome(current_path_node).is_some() {
                    break 'selection_and_expansion;
                }
                if tree.should_target_expand(
                    current_path_node,
                    &self.mcts_config,
                    &self.heuristic_config,
                ) {
                    break;
                }
                match tree.select_child_with_best_uct(current_path_node, &self.mcts_config) {
                    Ok(best_path_node) => {
                        path.push(best_path_node);
                        current_path_node = best_path_node;
                    }
                    Err(true) => {
                        force_expansion = true;
                        break;
                    }
                    Err(false) => {
                        break 'selection_and_expansion;
                    }
                }
            }
            let current_id = tree.target(current_path_node);
            if (tree.get_target_visits(current_path_node) == 0 && path.len() > 1)
                || tree.get_target_outcome(current_path_node).is_some()
                || G::evaluate(tree.get_node_state(current_id)).is_some()
            {
                break 'selection_and_expansion;
            }
            let mut selected_path_node = None;
            loop {
                let (new_state, mv) = match tree.pop_target_expandable_object(
                    current_turn,
                    current_path_node,
                    force_expansion,
                    &self.mcts_config,
                    &self.heuristic_config,
                ) {
                    MCTSObject::Move(mv) => {
                        let mut ns = G::apply_move(tree.get_node_state(current_id), &mv);
                        H::update_state(&mut ns, &self.heuristic_config);
                        (ns, mv)
                    }
                    MCTSObject::State(mv, st) => (st, mv),
                    MCTSObject::None => break,
                };
                if let Some(cached_node_id) = tree.get_cached_node_id(&new_state) {
                    let linked_path_node = tree.link_child(current_id, mv, cached_node_id);
                    if tree.get_target_visits(linked_path_node) == 0 {
                        selected_path_node = Some(linked_path_node);
                    } else {
                        path.push(linked_path_node);
                        current_path_node = linked_path_node;
                        continue 'selection_and_expansion;
                    }
                } else {
                    let new_child_path_node = tree.add_child(current_id, mv, new_state);
                    selected_path_node = Some(new_child_path_node);
                }
            }
            let Some(selected_path_node) = selected_path_node else {
                panic!(
                    "if a node is not final, there should always be at least on expandable move."
                );
            };
            path.push(selected_path_node);
            current_path_node = selected_path_node;
            break;
        }
        let mut current_state = tree.get_node_state(tree.target(current_path_node)).clone();
        let simulation_result: SS =
            if let Some(outcome) = tree.get_target_outcome(current_path_node) {
                outcome.into()
            } else if let Some(outcome) = G::evaluate(&current_state) {
                tree.set_node_outcome(tree.target(current_path_node), outcome);
                outcome.into()
            } else {
                let mut depth = 0;
                loop {
                    if let Some(heuristic) = SP::should_cutoff(
                        current_turn,
                        &current_state,
                        depth,
                        &self.mcts_config,
                        &self.heuristic_config,
                    ) {
                        break heuristic;
                    }
                    current_state = match SP::select_object(
                        current_turn,
                        &current_state,
                        depth,
                        &self.mcts_config,
                        &self.heuristic_config,
                    ) {
                        MCTSObject::Move(mv) => G::apply_move(&current_state, &mv),
                        MCTSObject::State(_, st) => st,
                        MCTSObject::None => panic!("No available object"),
                    };
                    depth += 1;
                    if let Some(outcome) = G::evaluate(&current_state) {
                        break outcome.into();
                    }
                }
            };
        let mut previous_solver_changed = tree.get_target_outcome(*path.last().unwrap()).is_some();
        for path_node in path.into_iter().rev() {
            tree.update_stats(path_node, simulation_result);
            previous_solver_changed = tree.update_solver(path_node, previous_solver_changed)
        }
        None
    }
    fn select_move<'a>(&'a self, tree: &'a mut impl MCTSTree<G, H, Self>) -> (&'a G::Move, f32) {
        let root_id = tree
            .root_id()
            .expect("Root node must be initialized before selecting a move");
        tree.update_root_solver();
        let candidates = tree
            .get_children_path_nodes(root_id)
            .filter(|pn| tree.filter_select_move(*pn))
            .filter_map(|pn| {
                let visits_from_parent = tree.get_visits_from_parent(pn);
                (visits_from_parent > 0).then(|| {
                    (
                        tree.get_move(pn).expect("expected move"),
                        MoveStats {
                            visits_from_parent,
                            accumulated_value: tree.get_target_accumulated_value(pn),
                            acc_visits: tree.get_target_visits(pn),
                        },
                    )
                })
            });
        Self::MoveSelect::select(candidates).expect("expect move")
    }
}
use std::collections::VecDeque;
type PlainTTHashMap<State> = TranspositionHashMap<State, usize>;
type Edges<G, H, A, UC> = Vec<Vec<(usize, BaseEdge<G, H, A, UC>)>>;
type ROChildrenIterItem<'a, G, H, A, UN, UE> = (
    PlainPathNode,
    &'a BaseNode<G, H, A, UN>,
    &'a BaseEdge<G, H, A, UE>,
);
type MutChildrenIterItem<'a, G, H, A, UN, UE> = (
    PlainPathNode,
    &'a mut BaseNode<G, H, A, UN>,
    &'a mut BaseEdge<G, H, A, UE>,
);
#[derive(Clone)]
struct PlainTree<G, H, A, USP, TT>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    USP: UCTStatsPolicy<G, H, A>,
    TT: TranspositionTable<G::State, usize>,
{
    nodes: Vec<BaseNode<G, H, A, USP::Node>>,
    edges: Edges<G, H, A, USP::Edge>,
    transposition_table: TT,
    root_id: usize,
}
impl<G, H, A, USP, TT> PlainTree<G, H, A, USP, TT>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    USP: UCTStatsPolicy<G, H, A>,
    TT: TranspositionTable<G::State, usize>,
{
    fn new(expected_num_nodes: usize) -> Self {
        PlainTree {
            nodes: Vec::with_capacity(expected_num_nodes),
            edges: Vec::with_capacity(expected_num_nodes),
            transposition_table: TranspositionTable::new(expected_num_nodes),
            root_id: 0,
        }
    }
    #[allow(clippy::type_complexity)]
    fn get_mut_parent_and_ro_children<'a>(
        &'a mut self,
        parent_id: usize,
    ) -> (
        &'a mut BaseNode<G, H, A, USP::Node>,
        impl Iterator<Item = ROChildrenIterItem<'a, G, H, A, USP::Node, USP::Edge>>,
    ) {
        let (nodes, edges) = (&mut self.nodes, &self.edges);
        let (before_parent, rest) = nodes.split_at_mut(parent_id);
        let (parent, after_parent) = rest.split_first_mut().expect("parent_id in range");
        let before_parent = &*before_parent;
        let after_parent = &*after_parent;
        let children_iter =
            edges[parent_id]
                .iter()
                .enumerate()
                .map(move |(edge_idx, (child_id, edge))| {
                    let node = if *child_id > parent_id {
                        &after_parent[child_id - parent_id - 1]
                    } else {
                        &before_parent[*child_id]
                    };
                    (
                        PlainPathNode::Via {
                            parent_id,
                            edge_idx,
                        },
                        node,
                        edge,
                    )
                });
        (parent, children_iter)
    }
    #[allow(clippy::type_complexity)]
    fn get_mut_parent_and_mut_children<'a>(
        &'a mut self,
        parent_id: usize,
    ) -> (
        &'a mut BaseNode<G, H, A, USP::Node>,
        impl Iterator<Item = MutChildrenIterItem<'a, G, H, A, USP::Node, USP::Edge>>,
    ) {
        let nodes_len = self.nodes.len();
        let nodes_ptr = self.nodes.as_mut_ptr();
        let edges = &mut self.edges[parent_id];
        debug_assert!(parent_id < nodes_len);
        debug_assert!(
            edges.iter().enumerate().all(|(i, (id, _))| {
                *id < nodes_len && *id != parent_id && edges[..i].iter().all(|(o, _)| o != id)
            }),
            "child ids must be in range, differ from the parent and be pairwise distinct"
        );
        let parent = unsafe { &mut *nodes_ptr.add(parent_id) };
        let children = edges
            .iter_mut()
            .enumerate()
            .map(move |(edge_idx, (child_id, edge))| {
                let child = unsafe { &mut *nodes_ptr.add(*child_id) };
                (
                    PlainPathNode::Via {
                        parent_id,
                        edge_idx,
                    },
                    child,
                    edge,
                )
            });
        (parent, children)
    }
    fn inner_update_solver(&mut self, id: usize) -> bool {
        let (parent, children_iter) = self.get_mut_parent_and_ro_children(id);
        parent.update_solver(children_iter.map(|(_, c, _)| c))
    }
    fn inner_link_child(
        &mut self,
        parent_id: usize,
        mv: G::Move,
        child_id: usize,
    ) -> PlainPathNode {
        let edge_idx = self.edges[parent_id].len();
        self.edges
            .get_mut(parent_id)
            .expect("Expected edges of parent.")
            .push((child_id, BaseEdge::new(mv)));
        PlainPathNode::Via {
            parent_id,
            edge_idx,
        }
    }
    fn get_parent_visits(&self, id: usize) -> usize {
        if let Some(visits) = self.nodes[id].get_visits() {
            visits
        } else {
            self.edges[id]
                .iter()
                .filter_map(|(_, e)| e.get_visits())
                .sum()
        }
    }
    fn get_parent_accumulated_value(&self, id: usize) -> f32 {
        if let Some(acc) = self.nodes[id].get_accumulated_value() {
            acc
        } else {
            self.edges[id]
                .iter()
                .filter_map(|(_, e)| e.get_accumulated_value())
                .sum()
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlainPathNode {
    Root(usize),
    Via { parent_id: usize, edge_idx: usize },
}
impl PlainPathNode {
    fn get_parent_id(&self) -> usize {
        match self {
            PlainPathNode::Root(root_id) => *root_id,
            PlainPathNode::Via { parent_id, .. } => *parent_id,
        }
    }
}
impl<G, H, A, USP, TT> MCTSTree<G, H, A> for PlainTree<G, H, A, USP, TT>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    USP: UCTStatsPolicy<G, H, A>,
    TT: TranspositionTable<G::State, usize>,
{
    type NodeID = usize;
    type PathNode = PlainPathNode;
    fn root_id(&self) -> Option<Self::NodeID> {
        if self.nodes.is_empty() {
            None
        } else {
            Some(self.root_id)
        }
    }
    fn init_root(&mut self, state: G::State) -> Self::NodeID {
        self.root_id = 0;
        self.transposition_table.clear();
        self.transposition_table.insert(state.clone(), self.root_id);
        self.nodes.clear();
        self.edges.clear();
        let root_node = BaseNode::new(state);
        self.nodes.push(root_node);
        self.edges.push(vec![]);
        self.root_id
    }
    fn set_root(&mut self, new_root_id: Self::NodeID) {
        self.root_id = new_root_id;
    }
    fn get_node_id(
        &self,
        state: &<G as MCTSGame>::State,
        start_node_id: Self::NodeID,
        max_depth: usize,
    ) -> Option<Self::NodeID> {
        if let Some(node_of_state_id) = self.get_cached_node_id(state) {
            return Some(node_of_state_id);
        }
        if self.nodes.len() <= start_node_id {
            return None;
        }
        let bfs = BfsWalker::new(self, None, max_depth);
        bfs.into_iter(self)
            .map(|pn| self.target(pn))
            .find(|id| self.get_node_state(*id) == state)
    }
    fn get_cached_node_id(&self, state: &G::State) -> Option<Self::NodeID> {
        self.transposition_table.get(state).copied()
    }
    fn get_node_state(&self, id: Self::NodeID) -> &G::State {
        self.nodes[id].get_state()
    }
    fn set_node_outcome(&mut self, id: Self::NodeID, outcome: G::Outcome) {
        self.nodes[id].set_outcome(outcome);
    }
    fn add_child(
        &mut self,
        parent_id: Self::NodeID,
        mv: G::Move,
        state: G::State,
    ) -> Self::PathNode {
        let child_id = self.nodes.len();
        self.transposition_table.insert(state.clone(), child_id);
        let child = BaseNode::new(state);
        self.nodes.push(child);
        self.edges.push(vec![]);
        self.inner_link_child(parent_id, mv, child_id)
    }
    fn link_child(
        &mut self,
        parent_id: Self::NodeID,
        mv: G::Move,
        child_id: Self::NodeID,
    ) -> Self::PathNode {
        assert_ne!(parent_id, child_id);
        assert!(child_id < self.nodes.len());
        assert!(self.edges[parent_id].iter().all(|e| e.0 != child_id));
        self.inner_link_child(parent_id, mv, child_id)
    }
    fn count_children(&self, id: Self::NodeID) -> usize {
        self.edges[id].len()
    }
    fn get_children_path_nodes<'a>(
        &'a self,
        parent_id: Self::NodeID,
    ) -> Box<dyn Iterator<Item = Self::PathNode> + 'a> {
        Box::new(
            self.edges[parent_id]
                .iter()
                .enumerate()
                .map(move |(edge_idx, _)| PlainPathNode::Via {
                    parent_id,
                    edge_idx,
                }),
        )
    }
    fn root_path_node(&self) -> Self::PathNode {
        PlainPathNode::Root(self.root_id)
    }
    fn target(&self, path_node: Self::PathNode) -> Self::NodeID {
        match path_node {
            PlainPathNode::Root(root_id) => root_id,
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => self.edges[parent_id][edge_idx].0,
        }
    }
    fn get_target_visits(&self, path_node: Self::PathNode) -> usize {
        match path_node {
            PlainPathNode::Root(root_id) => self.get_parent_visits(root_id),
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => {
                if let Some(visits) = self.nodes[self.target(path_node)].get_visits() {
                    visits
                } else {
                    self.edges[parent_id][edge_idx]
                        .1
                        .get_visits()
                        .expect("node or edge must contain visits.")
                }
            }
        }
    }
    fn get_target_accumulated_value(&self, path_node: Self::PathNode) -> f32 {
        match path_node {
            PlainPathNode::Root(root_id) => self.get_parent_accumulated_value(root_id),
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => {
                if let Some(acc) = self.nodes[self.target(path_node)].get_accumulated_value() {
                    acc
                } else {
                    self.edges[parent_id][edge_idx]
                        .1
                        .get_accumulated_value()
                        .expect("node or edge must contain accumulated value.")
                }
            }
        }
    }
    fn get_target_outcome(&self, path_node: Self::PathNode) -> Option<G::Outcome> {
        self.nodes[self.target(path_node)].get_outcome()
    }
    fn get_visits_from_parent(&self, path_node: Self::PathNode) -> usize {
        match path_node {
            PlainPathNode::Root(_) => 0,
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => {
                if let Some(visits) = self.edges[parent_id][edge_idx].1.get_visits() {
                    visits
                } else {
                    self.nodes[self.edges[parent_id][edge_idx].0]
                        .get_visits()
                        .expect("node or edge must contain visits.")
                }
            }
        }
    }
    fn select_child_with_best_uct(
        &mut self,
        path_node: Self::PathNode,
        mcts_config: &A::Config,
    ) -> Result<Self::PathNode, bool> {
        let parent_visits = self.get_parent_visits(self.target(path_node));
        let (parent, children_iter) = self.get_mut_parent_and_mut_children(self.target(path_node));
        let is_fully_expanded = parent.is_fully_expanded();
        let mut best_path_node: Option<_> = None;
        let mut best_uct = f32::NEG_INFINITY;
        for (pn, child, edge_to_child) in
            children_iter.filter(|(_, c, _)| parent.filter_selection(c))
        {
            let node_uct = child.calc_exploitation_score()
                + child.calc_exploration_score(parent_visits, mcts_config);
            let edge_uct = edge_to_child.calc_exploitation_score()
                + edge_to_child.calc_exploration_score(parent_visits, mcts_config);
            let uct = node_uct + edge_uct;
            if uct > best_uct {
                best_uct = uct;
                best_path_node = Some(pn);
            }
        }
        best_path_node.ok_or_else(|| {
            if is_fully_expanded {
                self.inner_update_solver(self.target(path_node));
                assert!(
                    self.get_target_outcome(path_node).is_some(),
                    "no path nodes for selection and update of parent solver did not solve it."
                );
                false
            } else {
                true
            }
        })
    }
    fn should_target_expand(
        &self,
        path_node: Self::PathNode,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> bool {
        let visits = self.get_target_visits(path_node);
        let id = self.target(path_node);
        let num_children = self.count_children(id);
        self.nodes[id].should_expand(visits, num_children, mcts_config, heuristic_config)
    }
    fn pop_target_expandable_object(
        &mut self,
        current_turn: usize,
        path_node: Self::PathNode,
        force: bool,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G> {
        let visits = self.get_target_visits(path_node);
        let id = self.target(path_node);
        let num_children = self.count_children(id);
        self.nodes[id].pop_expandable_object(
            current_turn,
            visits,
            num_children,
            force,
            mcts_config,
            heuristic_config,
        )
    }
    fn update_stats(&mut self, path_node: Self::PathNode, result: A::Score) {
        match path_node {
            PlainPathNode::Root(root_id) => {
                let acting_player = G::previous_player(self.get_node_state(root_id));
                self.nodes[root_id].update_stats(result.get_player_score(acting_player));
            }
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => {
                let child_id = self.edges[parent_id][edge_idx].0;
                let acting_player = G::previous_player(self.get_node_state(child_id));
                self.nodes[child_id].update_stats(result.get_player_score(acting_player));
                self.edges[parent_id][edge_idx]
                    .1
                    .update_stats(result.get_player_score(acting_player));
            }
        }
    }
    fn update_solver(&mut self, path_node: Self::PathNode, previous_solver_changed: bool) -> bool {
        let node_id = path_node.get_parent_id();
        if previous_solver_changed {
            self.inner_update_solver(node_id)
        } else {
            false
        }
    }
    fn update_root_solver(&mut self) -> bool {
        self.inner_update_solver(self.root_id)
    }
    fn filter_select_move(&self, path_node: Self::PathNode) -> bool {
        match path_node {
            PlainPathNode::Root(_) => true,
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => self.nodes[parent_id]
                .filter_select_move(&self.nodes[self.edges[parent_id][edge_idx].0]),
        }
    }
    fn get_move(&self, path_node: Self::PathNode) -> Option<&G::Move> {
        match path_node {
            PlainPathNode::Root(_) => None,
            PlainPathNode::Via {
                parent_id,
                edge_idx,
            } => Some(self.edges[parent_id][edge_idx].1.get_move()),
        }
    }
}
impl<G, H, A, USP, TT> PruneToRoot for PlainTree<G, H, A, USP, TT>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    USP: UCTStatsPolicy<G, H, A>,
    TT: TranspositionTable<G::State, usize>,
{
    fn prune_to_root(&mut self) {
        let Some(root_id) = self.root_id() else {
            return;
        };
        if root_id == 0 {
            return;
        }
        let min_id = if self
            .transposition_table
            .get(self.nodes[root_id].get_state())
            .is_none()
        {
            root_id
        } else {
            let mut seen = vec![false; self.nodes.len()];
            let mut queue: VecDeque<usize> = VecDeque::with_capacity(self.nodes.len() - root_id);
            queue.push_back(root_id);
            let mut min_id = root_id;
            while let Some(id) = queue.pop_front() {
                if seen[id] {
                    continue;
                }
                seen[id] = true;
                min_id = min_id.min(id);
                for (child_id, _) in self.edges[id].iter() {
                    queue.push_back(*child_id);
                }
            }
            min_id
        };
        self.nodes.drain(..min_id);
        self.edges.drain(..min_id);
        for edge in self.edges.iter_mut() {
            for (child_id, _) in edge.iter_mut() {
                *child_id -= min_id;
            }
        }
        self.transposition_table.update_ids(min_id);
        self.set_root(0);
    }
    fn prune_to_root_if<F>(&mut self, pred: F)
    where
        F: Fn(usize, usize) -> bool,
    {
        let total_size = self.nodes.len();
        let size_from_root = total_size - self.root_id;
        if pred(total_size, size_from_root) {
            self.prune_to_root();
        }
    }
}
impl<G, H, A, USP, TT> TreeSize for PlainTree<G, H, A, USP, TT>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    USP: UCTStatsPolicy<G, H, A>,
    TT: TranspositionTable<G::State, usize>,
{
    fn get_tree_size(&self) -> usize {
        self.nodes.len()
    }
}
impl<G, H, A, USP, TT> GuaranteedOutcome<G> for PlainTree<G, H, A, USP, TT>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    USP: UCTStatsPolicy<G, H, A>,
    TT: TranspositionTable<G::State, usize>,
{
    fn get_guaranteed_outcome(&self) -> Option<G::Outcome> {
        self.nodes[self.root_id].get_guaranteed_outcome()
    }
}
trait MCTSConfig: Clone + Sync + Send {
    fn exploration_constant(&self) -> f32 {
        1.4
    }
    fn exploration_boost(&self) -> f32 {
        1.0
    }
    fn progressive_widening_constant(&self) -> f32 {
        2.0
    }
    fn progressive_widening_exponent(&self) -> f32 {
        0.5
    }
    fn early_cut_off_turn(&self) -> usize {
        1
    }
    fn early_cut_off_depth(&self) -> usize {
        20
    }
}
trait SimulationScore<G: MCTSGame>:
    Sized + Clone + Copy + Default + Sync + Send + From<G::Outcome>
{
    fn get_player_score(&self, player: G::Player) -> f32;
}
trait MCTSAlgo<G: MCTSGame, H: Heuristic<G, Self::Score>>: Sized + Clone + Sync + Send {
    type Config: MCTSConfig;
    type UCT: UCTPolicy<G, Self::Config>;
    type Expansion: ExpansionPolicy<G, Self::Score, H, Self::Config>;
    type Simulation: SimulationPolicy<G, Self::Score, H, Self::Config>;
    type Score: SimulationScore<G>;
    type MoveSelect: SelectMovePolicy<G>;
    type Solver: SolverPolicy<G>;
    fn set_root(
        &self,
        state: &G::State,
        tree: &mut impl MCTSTree<G, H, Self>,
        max_depth: usize,
    ) -> bool;
    fn iterate(
        &self,
        tree: &mut impl MCTSTree<G, H, Self>,
        current_turn: usize,
    ) -> Option<G::Outcome>;
    fn select_move<'a>(&'a self, tree: &'a mut impl MCTSTree<G, H, Self>) -> (&'a G::Move, f32);
}
use rand::prelude::IteratorRandom;
trait UCTPolicy<G: MCTSGame, Config: MCTSConfig>: Clone + Sync + Send {
    fn exploitation_score(accumulated_value: f32, visits: usize) -> f32 {
        if visits == 0 {
            return 0.0;
        }
        accumulated_value / visits as f32
    }
    fn exploration_score(visits: usize, parent_visits: usize, mcts_config: &Config) -> f32 {
        if visits == 0 {
            return f32::INFINITY;
        }
        mcts_config.exploration_constant() * ((parent_visits as f32).ln() / visits as f32).sqrt()
    }
}
#[derive(Clone)]
enum MCTSObject<G: MCTSGame> {
    Move(G::Move),
    State(G::Move, G::State),
    None,
}
trait ExpansionPolicy<G: MCTSGame, S: SimulationScore<G>, H: Heuristic<G, S>, Config: MCTSConfig>:
    Clone + Sync + Send + Default
{
    fn should_expand(
        &self,
        _visits: usize,
        _num_children: usize,
        _mcts_config: &Config,
        _heuristic_config: &H::Config,
    ) -> bool {
        false
    }
    #[allow(clippy::too_many_arguments)]
    fn pop_expandable_object(
        &mut self,
        current_turn: usize,
        state: &G::State,
        visits: usize,
        num_children: usize,
        force: bool,
        mcts_config: &Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G>;
    fn is_fully_expanded(&self) -> bool;
}
trait SimulationPolicy<G: MCTSGame, S: SimulationScore<G>, H: Heuristic<G, S>, Config: MCTSConfig>:
    Clone + Sync + Send
{
    fn should_cutoff(
        _current_turn: usize,
        _state: &G::State,
        _depth: usize,
        _mcts_config: &Config,
        _heuristic_config: &H::Config,
    ) -> Option<S> {
        None
    }
    fn select_object(
        _current_turn: usize,
        state: &G::State,
        _depth: usize,
        _mcts_config: &Config,
        _heuristic_config: &H::Config,
    ) -> MCTSObject<G> {
        G::available_moves(state)
            .choose(&mut rng())
            .map(MCTSObject::Move)
            .unwrap_or(MCTSObject::None)
    }
}
#[derive(Clone, Copy)]
struct MoveStats {
    visits_from_parent: usize,
    accumulated_value: f32,
    acc_visits: usize,
}
impl MoveStats {
    fn get_win_probability(&self) -> f32 {
        self.accumulated_value / self.acc_visits as f32
    }
}
trait SelectMovePolicy<G: MCTSGame>: Clone + Sync + Send {
    fn select<'a, I>(candidates: I) -> Option<(&'a G::Move, f32)>
    where
        I: Iterator<Item = (&'a G::Move, MoveStats)>;
}
trait SolverPolicy<G: MCTSGame>: Clone + Sync + Send + Default {
    fn set_outcome(&mut self, outcome: G::Outcome, current_player: G::Player);
    fn get_outcome(&self, _current_player: G::Player) -> Option<G::Outcome> {
        None
    }
    fn filter_selection(&self, _child: &Self) -> bool {
        true
    }
    fn update<'a>(
        &'a mut self,
        _children: impl Iterator<Item = &'a Self>,
        _is_fully_expanded: bool,
    ) -> bool {
        false
    }
    fn get_guaranteed_outcome(&self, _current_player: G::Player) -> Option<G::Outcome> {
        None
    }
    fn filter_select_move(&self, _child: &Self) -> bool {
        true
    }
}
trait MCTSGame: Sized + Clone + Sync + Send + 'static {
    type State: Clone + PartialEq + Sync + Send;
    type Move: Clone + Sync + Send + 'static;
    type Player: GamePlayer;
    type Outcome: Clone + Copy + Sync + Send;
    fn available_moves<'a>(state: &'a Self::State) -> Box<dyn Iterator<Item = Self::Move> + 'a>;
    fn apply_move(state: &Self::State, mv: &Self::Move) -> Self::State;
    fn evaluate(state: &Self::State) -> Option<Self::Outcome>;
    fn current_player(state: &Self::State) -> Self::Player;
    fn previous_player(state: &Self::State) -> Self::Player;
}
use std::hash::Hash;
trait GamePlayer: PartialEq + Eq + Hash + Clone + Copy + Sync + Send {}
trait HeuristicConfig {
    fn progressive_widening_initial_threshold(&self) -> f32 {
        0.8
    }
    fn progressive_widening_decay_rate(&self) -> f32 {
        0.95
    }
    fn early_cut_off_upper_bound(&self) -> f32 {
        0.05
    }
    fn early_cut_off_lower_bound(&self) -> f32 {
        0.95
    }
    fn max_turn(&self) -> Option<usize> {
        None
    }
}
trait Heuristic<G: MCTSGame, S: SimulationScore<G>>: Clone + Sync + Send {
    type Config: HeuristicConfig + Clone + Sync + Send;
    fn evaluate_state(state: &G::State, heuristic_config: &Self::Config) -> S;
    fn update_state(state: &mut G::State, heuristic_config: &Self::Config);
}
trait TranspositionTable<State, ID>: Clone + Sync + Send {
    fn new(expected_num_nodes: usize) -> Self;
    fn get(&self, _state: &State) -> Option<&ID> {
        None
    }
    fn insert(&mut self, _state: State, _value: ID) {}
    fn update_ids(&mut self, _min_id: ID) {}
    fn clear(&mut self) {}
}
use std::fmt::Debug;
trait MCTSTree<G, H, A>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
{
    type NodeID: Clone + Copy + Eq + Debug;
    type PathNode: Clone + Copy + Eq + Debug;
    fn root_id(&self) -> Option<Self::NodeID>;
    fn init_root(&mut self, state: G::State) -> Self::NodeID;
    fn set_root(&mut self, new_root_id: Self::NodeID);
    fn get_node_id(
        &self,
        state: &G::State,
        start_node_id: Self::NodeID,
        max_depth: usize,
    ) -> Option<Self::NodeID>;
    fn get_cached_node_id(&self, state: &G::State) -> Option<Self::NodeID>;
    fn get_node_state(&self, id: Self::NodeID) -> &G::State;
    fn set_node_outcome(&mut self, id: Self::NodeID, outcome: G::Outcome);
    fn add_child(
        &mut self,
        parent_id: Self::NodeID,
        mv: G::Move,
        state: G::State,
    ) -> Self::PathNode;
    fn link_child(
        &mut self,
        parent_id: Self::NodeID,
        mv: G::Move,
        child_id: Self::NodeID,
    ) -> Self::PathNode;
    fn count_children(&self, id: Self::NodeID) -> usize;
    fn get_children_path_nodes<'a>(
        &'a self,
        parent_id: Self::NodeID,
    ) -> Box<dyn Iterator<Item = Self::PathNode> + 'a>;
    fn root_path_node(&self) -> Self::PathNode;
    fn target(&self, path_node: Self::PathNode) -> Self::NodeID;
    fn get_target_visits(&self, path_node: Self::PathNode) -> usize;
    fn get_target_accumulated_value(&self, path_node: Self::PathNode) -> f32;
    fn get_target_outcome(&self, path_node: Self::PathNode) -> Option<G::Outcome>;
    fn get_visits_from_parent(&self, path_node: Self::PathNode) -> usize;
    fn select_child_with_best_uct(
        &mut self,
        path_node: Self::PathNode,
        mcts_config: &A::Config,
    ) -> Result<Self::PathNode, bool>;
    fn should_target_expand(
        &self,
        path_node: Self::PathNode,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> bool;
    fn pop_target_expandable_object(
        &mut self,
        current_turn: usize,
        path_node: Self::PathNode,
        force: bool,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G>;
    fn update_stats(&mut self, path_node: Self::PathNode, result: A::Score);
    fn update_solver(&mut self, path_node: Self::PathNode, previous_solver_changed: bool) -> bool;
    fn update_root_solver(&mut self) -> bool;
    fn filter_select_move(&self, path_node: Self::PathNode) -> bool;
    fn get_move(&self, path_node: Self::PathNode) -> Option<&G::Move>;
}
trait MCTSEdge<G, H, A>: Clone + Sync + Send
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
{
    fn new(mv: G::Move) -> Self;
    fn get_move(&self) -> &G::Move;
    fn calc_exploitation_score(&self) -> f32;
    fn calc_exploration_score(&mut self, parent_visits: usize, mcts_config: &A::Config) -> f32;
    fn update_stats(&mut self, result: f32);
    fn get_visits(&self) -> Option<usize>;
    fn get_accumulated_value(&self) -> Option<f32>;
}
trait MCTSNode<G, H, A>: Clone + Sync + Send
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
{
    fn new(state: G::State) -> Self;
    fn get_state(&self) -> &G::State;
    fn calc_exploitation_score(&self) -> f32;
    fn calc_exploration_score(&mut self, parent_visits: usize, mcts_config: &A::Config) -> f32;
    fn update_stats(&mut self, result: f32);
    fn get_visits(&self) -> Option<usize>;
    fn get_accumulated_value(&self) -> Option<f32>;
    fn should_expand(
        &self,
        visits: usize,
        num_children: usize,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> bool;
    fn pop_expandable_object(
        &mut self,
        current_turn: usize,
        visits: usize,
        num_children: usize,
        force: bool,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G>;
    fn is_fully_expanded(&self) -> bool;
    fn set_outcome(&mut self, outcome: G::Outcome);
    fn get_outcome(&self) -> Option<G::Outcome>;
    fn filter_selection(&self, child: &Self) -> bool;
    fn update_solver<'a>(&'a mut self, children: impl Iterator<Item = &'a Self>) -> bool;
    fn filter_select_move(&self, child: &Self) -> bool;
}
trait UCTCache<G, UCT, Config>: Clone + Sync + Send + Default
where
    G: MCTSGame,
    UCT: UCTPolicy<G, Config>,
    Config: MCTSConfig,
{
    fn update_stats(&mut self, _result: f32) {}
    fn calc_exploitation_score(&self) -> f32 {
        0.0
    }
    fn calc_exploration_score(&mut self, _parent_visits: usize, _mcts_config: &Config) -> f32 {
        0.0
    }
    fn get_visits(&self) -> Option<usize> {
        None
    }
    fn get_accumulated_value(&self) -> Option<f32> {
        None
    }
}
trait UCTStatsPolicy<G, H, A>: Clone
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
{
    type Node: UCTCache<G, A::UCT, A::Config>;
    type Edge: UCTCache<G, A::UCT, A::Config>;
}
trait GuaranteedOutcome<G: MCTSGame> {
    fn get_guaranteed_outcome(&self) -> Option<G::Outcome>;
}
trait PruneToRoot {
    fn prune_to_root(&mut self);
    fn prune_to_root_if<F>(&mut self, pred: F)
    where
        F: Fn(usize, usize) -> bool;
}
trait TreeSize {
    fn get_tree_size(&self) -> usize;
}
use std::collections::HashSet;
struct BfsWalker<G, H, A, T>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    T: MCTSTree<G, H, A>,
    T::NodeID: std::hash::Hash,
{
    queue: VecDeque<(T::PathNode, usize)>,
    skip: HashSet<T::NodeID>,
    visited: HashSet<T::NodeID>,
    max_depth: usize,
    _phantom: std::marker::PhantomData<(G, H, A, T)>,
}
impl<G, H, A, T> BfsWalker<G, H, A, T>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    T: MCTSTree<G, H, A>,
    T::NodeID: std::hash::Hash,
{
    fn new(tree: &T, skip: impl IntoIterator<Item = T::NodeID>, max_depth: usize) -> Self {
        let mut queue = VecDeque::new();
        let mut visited = HashSet::new();
        let path_root = tree.root_path_node();
        queue.push_back((path_root, 0));
        visited.insert(tree.target(path_root));
        Self {
            queue,
            skip: skip.into_iter().collect(),
            visited,
            max_depth,
            _phantom: std::marker::PhantomData,
        }
    }
    fn next(&mut self, tree: &T) -> Option<T::PathNode> {
        let (path_node, depth) = self.queue.pop_front()?;
        if depth + 1 > self.max_depth {
            return Some(path_node);
        }
        for child_path_node in tree.get_children_path_nodes(tree.target(path_node)) {
            let child_id = tree.target(child_path_node);
            if !self.skip.contains(&child_id) && self.visited.insert(child_id) {
                self.queue.push_back((child_path_node, depth + 1));
            }
        }
        Some(path_node)
    }
    fn into_iter(self, tree: &T) -> BfsIterator<'_, G, H, A, T> {
        BfsIterator { walker: self, tree }
    }
}
struct BfsIterator<'a, G, H, A, T>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    T: MCTSTree<G, H, A>,
    T::NodeID: std::hash::Hash,
{
    walker: BfsWalker<G, H, A, T>,
    tree: &'a T,
}
impl<'a, G, H, A, T> Iterator for BfsIterator<'a, G, H, A, T>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    T: MCTSTree<G, H, A>,
    T::NodeID: std::hash::Hash,
{
    type Item = T::PathNode;
    fn next(&mut self) -> Option<Self::Item> {
        self.walker.next(self.tree)
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
struct TTTBitMap {
    cells: MyBitMap3x3,
    owner: MyBitMap3x3,
}
impl TTTBitMap {
    fn new() -> Self {
        Self::default()
    }
    fn is_vacant(&self, index: CellIndex3x3) -> bool {
        !self.cells.get_cell(index)
    }
    fn get_owner(&self, index: CellIndex3x3) -> Option<bool> {
        let bit = index.to_bit();
        (self.cells.0 & bit == bit).then_some(self.owner.0 & bit == bit)
    }
    fn set_first(&mut self, index: CellIndex3x3) {
        self.cells.set_cell(index);
    }
    fn set_second(&mut self, index: CellIndex3x3) {
        self.cells.set_cell(index);
        self.owner.set_cell(index);
    }
    fn get_status(&self) -> TicTacToeStatus {
        for sl in MyBitMap3x3::SCORE_LINES
            .into_iter()
            .filter(|sl| *sl & self.cells == *sl)
        {
            if sl & !self.owner == sl {
                return TicTacToeStatus::First;
            }
            if sl & self.owner == sl {
                return TicTacToeStatus::Second;
            }
        }
        if self.cells == MyBitMap3x3::ONES {
            return TicTacToeStatus::Tie;
        }
        TicTacToeStatus::Vacant
    }
    fn iter_free(&self) -> impl Iterator<Item = CellIndex3x3> {
        CellIndex3x3::ALL_CELLS
            .into_iter()
            .filter(|i| !self.cells.get_cell(*i))
    }
    fn count_first_cells(&self) -> u32 {
        (self.cells & !self.owner).0.count_ones()
    }
    fn count_second_cells(&self) -> u32 {
        (self.cells & self.owner).0.count_ones()
    }
    fn get_threats(&self) -> (MyBitMap3x3, MyBitMap3x3) {
        let mut first_threats = MyBitMap3x3::new();
        let mut second_threats = MyBitMap3x3::new();
        for sl in MyBitMap3x3::SCORE_LINES {
            let mask = self.cells & sl;
            if mask.0.count_ones() == 2 {
                let bit = sl & !mask;
                if mask & !self.owner == mask {
                    first_threats |= bit;
                }
                if mask & self.owner == mask {
                    second_threats |= bit;
                }
            }
        }
        (first_threats, second_threats)
    }
    fn get_meta_cell_threats(&self, index: CellIndex3x3) -> (u8, u8, u8, u8) {
        if !self.is_vacant(index) {
            return (0, 0, 0, 0);
        }
        let mut first_meta_threats = 0;
        let mut first_meta_small_threats = 0;
        let mut second_meta_threats = 0;
        let mut second_meta_small_threats = 0;
        for sl in MyBitMap3x3::SCORE_LINES {
            let mask = self.cells & sl;
            match mask.0.count_ones() {
                1 if mask & !self.owner == mask => {
                    first_meta_small_threats += 1;
                }
                1 if mask & self.owner == mask => {
                    second_meta_small_threats += 1;
                }
                2 if mask & !self.owner == mask => {
                    first_meta_threats += 1;
                }
                2 if mask & self.owner == mask => {
                    second_meta_threats += 1;
                }
                _ => (),
            }
        }
        (
            first_meta_threats,
            first_meta_small_threats,
            second_meta_threats,
            second_meta_small_threats,
        )
    }
    fn get_board_control(&self) -> (f32, f32) {
        CellIndex3x3::ALL_CELLS.into_iter().fold(
            (0.0, 0.0),
            |(mut first_control, mut second_control), index| {
                if let Some(owner) = self.get_owner(index) {
                    if owner {
                        second_control += index.cell_weight();
                    } else {
                        first_control += index.cell_weight();
                    }
                }
                (first_control, second_control)
            },
        )
    }
}
#[repr(i8)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default)]
enum TicTacToeStatus {
    #[default]
    Vacant = 0,
    First = 1,
    Second = -1,
    Tie = 20,
}
impl TicTacToeStatus {
    fn is_vacant(&self) -> bool {
        *self == Self::Vacant
    }
    fn evaluate(&self) -> Option<TwoPlayerOutcome> {
        match self {
            TicTacToeStatus::First => Some(TwoPlayerOutcome::FirstIsWinner),
            TicTacToeStatus::Second => Some(TwoPlayerOutcome::SecondIsWinner),
            TicTacToeStatus::Tie => Some(TwoPlayerOutcome::Draw),
            TicTacToeStatus::Vacant => None,
        }
    }
}
