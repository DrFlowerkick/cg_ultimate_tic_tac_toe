// lib for ult_ttt game code

pub mod config;
pub use config::*;

pub mod heuristic;
pub use heuristic::*;

pub mod simulation;
pub use simulation::*;

pub mod utilities;

use my_lib::my_map_3x3::*;
use my_lib::my_mcts::{
    BaseConfig, HeuristicProgressiveWidening, MCTSGame, TwoPlayer, TwoPlayerOutcome, TwoPlayerScore,
};
use my_lib::my_tic_tac_toe::{TicTacToeStatus, ttt_bit_map::*};

use std::cmp::Ordering;
use std::convert::TryFrom;
use std::fmt::Display;
use std::fmt::Write;
use std::hash::Hash;

#[derive(Copy, Clone, PartialEq, Default)]
pub struct UltTTTMove {
    pub meta_index: CellIndex3x3,
    pub mini_index: CellIndex3x3,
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
    pub fn valid_move(
        meta_index: CellIndex3x3,
        mini_index: CellIndex3x3,
        cell_value: &TicTacToeStatus,
    ) -> Option<UltTTTMove> {
        match cell_value {
            TicTacToeStatus::Vacant => Some(UltTTTMove {
                meta_index,
                mini_index,
            }),
            _ => None,
        }
    }
    pub fn execute_action(&self) -> String {
        let mut action_commando_string = String::new();
        let action = <(u8, u8)>::from(*self);
        write!(action_commando_string, "{} {}", action.1, action.0).unwrap();
        println!("{}", action_commando_string);
        action_commando_string
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Default)]
pub enum NextActionConstraint {
    #[default]
    Init,
    None,
    MiniBoard(CellIndex3x3),
}

#[derive(Copy, Clone, Default)]
pub struct UltTTT {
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
    pub fn new() -> Self {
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
    pub fn set_current_player(&mut self, player: TwoPlayer) {
        self.current_player = player;
        // in Two Player game next player is previous player
        self.previous_player = player.next_player();
    }
    pub fn next_player(&mut self) {
        self.previous_player = self.current_player;
        self.current_player = self.current_player.next_player();
    }
    fn get_cell_value(&self, cell: UltTTTMove) -> TicTacToeStatus {
        self.map.get_cell(cell.meta_index).get(cell.mini_index)
    }
}

impl Display for UltTTT {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const HEAD: &str = "┌─┬─┬─┐┌─┬─┬─┐┌─┬─┬─┐";
        const MIDDLE: &str = "├─┼─┼─┤├─┼─┼─┤├─┼─┼─┤";
        const FOOTER: &str = "└─┴─┴─┘└─┴─┴─┘└─┴─┴─┘";
        for v in 0..9 {
            if v % 3 == 0 {
                writeln!(f, "{}", HEAD)?;
            }
            for u in 0..9 {
                if u % 3 == 0 {
                    write!(f, "│")?;
                }
                let cell_to_print = UltTTTMove::try_from((u, v)).unwrap();
                write!(f, "{}│", self.get_cell_value(cell_to_print))?;
                if u == 8 {
                    writeln!(f)?;
                }
            }
            if v % 3 < 2 {
                writeln!(f, "{}", MIDDLE)?;
            } else {
                write!(f, "{}", FOOTER)?;
                if v < 8 {
                    writeln!(f)?;
                }
            }
        }
        Ok(())
    }
}

pub type HPWDefaultTTT =
    HeuristicProgressiveWidening<UltTTTMCTSGame, TwoPlayerScore, UltTTTHeuristic, BaseConfig>;

#[derive(Debug, Clone, PartialEq)]
pub struct UltTTTMCTSGame {}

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
        // apply the move for current player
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

        // player_move.mini_index points to next TicTacToe for next player to set new value.
        // if this TicTacToe status is not vacant (meaning there are no more cells to set), player can choose from all free cells
        new_state.next_action_constraint =
            if new_state.status_map.get_cell(mv.mini_index).is_vacant() {
                NextActionConstraint::MiniBoard(mv.mini_index)
            } else {
                NextActionConstraint::None
            };
        // set the next player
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
            // game finished without direct winner
            // count for each player number of won squares; most squares won wins game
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

#[cfg(test)]
mod tests;
