// configuration of UltTTT for MCTS and heuristic

use my_lib::my_mcts::{BaseConfig, BaseHeuristicConfig, HeuristicConfig, MCTSConfig};

#[derive(Debug, Clone, PartialEq)]
pub struct UltTTTMCTSConfig {
    pub base_config: BaseConfig,
}

// exploration_constant,progressive_widening_constant,progressive_widening_exponent,early_cut_off_depth,
// old: 1.259,1.371,0.343,18.840,
// new: 1.185,1.361,0.407,17.954,
// intermediate: 1.778,1.652,0.333,15.361

impl UltTTTMCTSConfig {
    pub fn optimized() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseConfig {
                exploration_constant: 1.298,
                exploration_boost: 1.0,
                progressive_widening_constant: 1.602,
                progressive_widening_exponent: 0.333,
                early_cut_off_turn: 1,
                early_cut_off_depth: 15,
            },
        }
    }
    pub fn new_optimized() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseConfig {
                exploration_constant: 1.992,
                exploration_boost: 1.0,
                progressive_widening_constant: 1.584,
                progressive_widening_exponent: 0.333,
                early_cut_off_turn: 1,
                early_cut_off_depth: 12,
            },
        }
    }
    pub fn optimized_v05() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseConfig {
                exploration_constant: 1.101,
                exploration_boost: 1.4,
                progressive_widening_constant: 1.222,
                progressive_widening_exponent: 0.349,
                early_cut_off_turn: 1,
                early_cut_off_depth: 10,
            },
        }
    }

    // v06: 1.461,0.751,0.832,3.451,0.374,10.000,0.775,0.800,0.000,0.947,46.801,0.599,0.340,0.070,0.101,3.105,0.788,0.138,1.139,1.853,0.000
    // v06 score: 1.000 !
    pub fn optimized_v06() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseConfig {
                exploration_constant: 1.461,
                exploration_boost: 0.8,
                progressive_widening_constant: 3.451,
                progressive_widening_exponent: 0.374,
                early_cut_off_turn: 1,
                early_cut_off_depth: 10,
            },
        }
    }
    // v08: 1.866,1.026,2.242,0.478,11.054,11.155,0.862,0.829,0.038,0.925,50.000,0.352,0.233,0.292,0.183,3.194,0.572,0.115,1.056,1.849,0.000
    // v08 score: 0.895
    pub fn optimized_v08() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseConfig {
                exploration_constant: 1.866,
                exploration_boost: 1.026,
                progressive_widening_constant: 2.242,
                progressive_widening_exponent: 0.478,
                early_cut_off_turn: 11,
                early_cut_off_depth: 11,
            },
        }
    }
}

impl Default for UltTTTMCTSConfig {
    fn default() -> Self {
        UltTTTMCTSConfig {
            base_config: BaseConfig {
                exploration_constant: 1.4,
                exploration_boost: 1.0,
                progressive_widening_constant: 2.0,
                progressive_widening_exponent: 0.5,
                early_cut_off_turn: 1,
                early_cut_off_depth: 30,
            },
        }
    }
}

impl MCTSConfig for UltTTTMCTSConfig {
    fn exploration_constant(&self) -> f32 {
        self.base_config.exploration_constant
    }
    fn exploration_boost(&self) -> f32 {
        self.base_config.exploration_boost
    }
    fn progressive_widening_constant(&self) -> f32 {
        self.base_config.progressive_widening_constant
    }
    fn progressive_widening_exponent(&self) -> f32 {
        self.base_config.progressive_widening_exponent
    }
    fn early_cut_off_turn(&self) -> usize {
        self.base_config.early_cut_off_turn
    }
    fn early_cut_off_depth(&self) -> usize {
        self.base_config.early_cut_off_depth
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UltTTTHeuristicConfig {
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

// progressive_widening_initial_threshold,progressive_widening_decay_rate,early_cut_off_lower_bound,early_cut_off_upper_bound,control_base_weight,control_progress_offset,control_local_steepness,control_global_steepness,meta_cell_big_threat,meta_cell_small_threat,threat_steepness,constraint_factor,free_choice_constraint_factor,direct_loss_value,average_score
// old: 0.837,0.807,0.161,0.941,0.573,0.271,0.150,0.300,3.931,1.179,0.500,1.291,1.344,0.000
// old score: 0.835
// new: 0.806,0.739,0.069,0.982,0.612,0.290,0.150,0.300,3.882,1.126,0.500,1.298,1.334,0.000
// new score: 0.825
// intermediate: 0.632,0.837,0.051,0.980,0.566,0.354,0.052,0.324,2.380,0.989,0.103,0.247,0.938,0.000
// intermediate score: 0.845
impl UltTTTHeuristicConfig {
    pub fn optimized() -> Self {
        UltTTTHeuristicConfig {
            base_config: BaseHeuristicConfig {
                progressive_widening_initial_threshold: 0.837,
                progressive_widening_decay_rate: 0.844,
                early_cut_off_lower_bound: 0.025,
                early_cut_off_upper_bound: 0.942,
                max_turn: None,
            },
            control_base_weight: 0.600,
            control_progress_offset: 0.365,
            control_local_steepness: 0.060,
            control_global_steepness: 0.505,
            meta_cell_big_threat: 3.132,
            meta_cell_small_threat: 1.106,
            threat_steepness: 0.721,
            constraint_factor: 1.390,
            free_choice_constraint_factor: 0.502,
            direct_loss_value: 0.0,
        }
    }
    pub fn new_optimized() -> Self {
        UltTTTHeuristicConfig {
            base_config: BaseHeuristicConfig {
                progressive_widening_initial_threshold: 0.861,
                progressive_widening_decay_rate: 0.837,
                early_cut_off_lower_bound: 0.078,
                early_cut_off_upper_bound: 0.947,
                max_turn: Some(5),
            },
            control_base_weight: 0.600,
            control_progress_offset: 0.231,
            control_local_steepness: 0.054,
            control_global_steepness: 0.413,
            meta_cell_big_threat: 3.415,
            meta_cell_small_threat: 0.689,
            threat_steepness: 0.116,
            constraint_factor: 0.100,
            free_choice_constraint_factor: 0.850,
            direct_loss_value: 0.0,
        }
    }
    pub fn optimized_v05() -> Self {
        UltTTTHeuristicConfig {
            base_config: BaseHeuristicConfig {
                progressive_widening_initial_threshold: 0.703,
                progressive_widening_decay_rate: 0.823,
                early_cut_off_lower_bound: 0.065,
                early_cut_off_upper_bound: 0.942,
                max_turn: None,
            },
            control_base_weight: 0.462,
            control_progress_offset: 0.294,
            control_local_steepness: 0.062,
            control_global_steepness: 0.545,
            meta_cell_big_threat: 3.402,
            meta_cell_small_threat: 0.644,
            threat_steepness: 0.173,
            constraint_factor: 0.224,
            free_choice_constraint_factor: 1.590,
            direct_loss_value: 0.0,
        }
    }

    // v06: 1.461,0.751,0.832,3.451,0.374,10.000,0.775,0.800,0.000,0.947,46.801,0.599,0.340,0.070,0.101,3.105,0.788,0.138,1.139,1.853,0.000
    // v06 score: 1.000 !
    pub fn optimized_v06() -> Self {
        UltTTTHeuristicConfig {
            base_config: BaseHeuristicConfig {
                progressive_widening_initial_threshold: 0.775,
                progressive_widening_decay_rate: 0.800,
                early_cut_off_lower_bound: 0.000,
                early_cut_off_upper_bound: 0.947,
                max_turn: Some(47),
            },
            control_base_weight: 0.599,
            control_progress_offset: 0.340,
            control_local_steepness: 0.070,
            control_global_steepness: 0.101,
            meta_cell_big_threat: 3.105,
            meta_cell_small_threat: 0.788,
            threat_steepness: 0.138,
            constraint_factor: 1.139,
            free_choice_constraint_factor: 1.853,
            direct_loss_value: 0.0,
        }
    }

    // v08: 1.866,1.026,2.242,0.478,11.054,11.155,0.862,0.829,0.038,0.925,50.000,0.352,0.233,0.292,0.183,3.194,0.572,0.115,1.056,1.849,0.000
    // v08 score: 0.895
    pub fn optimized_v08() -> Self {
        UltTTTHeuristicConfig {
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

impl HeuristicConfig for UltTTTHeuristicConfig {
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

impl Default for UltTTTHeuristicConfig {
    fn default() -> Self {
        Self::optimized_v06()
    }
}
