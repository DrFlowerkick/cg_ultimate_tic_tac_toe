// definitions of generations

use super::{UltMCTSTraining, UltMCTSTrainingTree};
use crate::{UltTTT, UltTTTMCTSConfig, UltTTTMCTSGame};
use my_lib::my_mcts::{
    BaseConfig, DefaultSimulationPolicy, DynamicC, HybridWithScoreCache, MostVisitedAndMaxMean,
    NoHeuristic, PlainTTHashMap, ProgressiveWidening, SolverBounds,
};
use std::collections::HashMap;

// Generation 0
pub type MCTSGenV00 = UltMCTSTraining<
    NoHeuristic,
    DynamicC,
    ProgressiveWidening<UltTTTMCTSGame, UltTTTMCTSConfig>,
    DefaultSimulationPolicy,
    MostVisitedAndMaxMean,
    SolverBounds<UltTTTMCTSGame>,
>;
pub type MCTSGenV00Tree = UltMCTSTrainingTree<
    NoHeuristic,
    DynamicC,
    ProgressiveWidening<UltTTTMCTSGame, UltTTTMCTSConfig>,
    DefaultSimulationPolicy,
    MostVisitedAndMaxMean,
    SolverBounds<UltTTTMCTSGame>,
    HybridWithScoreCache,
    PlainTTHashMap<UltTTT>,
>;

impl UltTTTMCTSConfig {
    pub fn config_gen_v00() -> Self {
        Self {
            base_config: BaseConfig {
                exploration_constant: 3.0,
                exploration_boost: HashMap::new(),
                progressive_widening_constant: 1.5,
                progressive_widening_exponent: 0.5,
                early_cut_off_depth: 0, // not used
            },
        }
    }
}
