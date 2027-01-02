// configuration of UltTTT for MCTS and heuristic

use my_lib::my_mcts::{BaseConfig, BaseHeuristicConfig, HeuristicConfig};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UltTTTMCTSConfig {
    pub base_config: BaseHeuristicConfig,
    pub control_base_weight: f32,
    pub control_progress_offset: f32,
    pub control_local_steepness: f32,
    pub control_global_steepness: f32,
    pub meta_cell_big_threat: f32,
    pub meta_cell_small_threat: f32,
    pub threat_steepness: f32,
    pub constraint_factor: f32,
    pub free_choice_constraint_factor: f32,
    pub direct_loss_value: f32,
}

impl UltTTTMCTSConfig {
    // v08: 1.866,1.026,2.242,0.478,11.054,11.155,0.862,0.829,0.038,0.925,50.000,0.352,0.233,0.292,0.183,3.194,0.572,0.115,1.056,1.849,0.000
    // v08 score: 0.895
    pub fn mcts_config() -> BaseConfig {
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
