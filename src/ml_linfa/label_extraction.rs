// extract labels from MCTS tree

use super::{FeatureExtraction, hash_features};
use anyhow::{Context, Result};
use my_lib::my_mcts::{BfsWalker, Heuristic, MCTSAlgo, MCTSGame, MCTSTree};
use serde::Serialize;
use std::hash::Hash;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Serialize, Clone)]
pub struct LabeledExample {
    pub hash: i64,
    pub generation: i64,
    pub visits: i64,
    pub score: f64,
    pub features: Vec<f64>,
}

// trait for Label-Sink
pub trait LabelSink: Clone + Send + Sync {
    fn insert(&mut self, labeled_example: LabeledExample) -> Result<()>;
}

// collect labels of all nodes of MCTSTree
// defined generic over all MCTS trait configurations
pub fn collect_labels<G, H, A, T, S>(
    tree: &T,
    generation: u32,
    min_visits: usize,
    is_final_tree: bool,
    mut sink: S,
) -> Result<()>
where
    G: MCTSGame,
    G::State: FeatureExtraction,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    T::NodeID: Hash,
    T: MCTSTree<G, H, A>,
    S: LabelSink,
{
    let walker = if let Some(root_id) = tree.root_id() {
        let skip = if is_final_tree { vec![] } else { vec![root_id] };
        BfsWalker::<G, H, A, T>::new(tree, skip, usize::MAX)
    } else {
        // uninitialized tree
        return Ok(());
    };

    let error_counter = AtomicUsize::new(0);
    for path_node in walker.into_iter(tree) {
        let visits = tree.get_target_visits(path_node);
        if visits >= min_visits {
            let features = tree
                .get_node_state(tree.target(path_node))
                .extract_features();
            let hash = hash_features(&features);
            let generation = generation as i64;
            let visits = i64::try_from(visits).context("visits too large")?;
            let labeled_example = LabeledExample {
                hash,
                generation,
                visits,
                // ToDo: this does not work as expected anymore, since last refactoring
                // accumulated value is always from view of previous_player! Before it was
                // from view of "perspective_player" (which was First), which is now removed
                // from code.
                score: tree.get_target_accumulated_value(path_node) as f64,
                features,
            };
            if let Err(e) = sink.insert(labeled_example) {
                let count = error_counter.fetch_add(1, Ordering::Relaxed);
                if count.is_multiple_of(100) {
                    tracing::warn!("Label send failed ({} total so far): {e}", count + 1);
                }
            }
        }
    }

    let failed = error_counter.load(Ordering::Relaxed);
    if failed > 0 {
        tracing::warn!("Labeling finished with {failed} failed insertions.");
    } else {
        tracing::debug!("Labeling finished without any insert errors.");
    }
    Ok(())
}
