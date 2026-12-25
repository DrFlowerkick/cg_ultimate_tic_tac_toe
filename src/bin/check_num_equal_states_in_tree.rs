// MCTS may benefit from state caching (transposition table) to avoid recalculating the same state multiple times.
// With this tool we analyze the final game tree of a match of UltTTT for the number of equal states, which could have been cached.

use cg_ultimate_tic_tac_toe::{config::*, utilities::*};
use my_lib::my_mcts::{BfsWalker, MCTSTree, TreeSize};
use std::collections::{HashMap, HashSet};

fn main() {
    if let Err(err) = run() {
        eprintln!("Error occurred: {:?}", err);
    }
}

fn run() -> anyhow::Result<()> {
    let config = Config {
        mcts: UltTTTMCTSConfig::new_optimized(),
        heuristic: UltTTTHeuristicConfig::new_optimized(),
    };

    println!("Running match...");
    let (_, first, second) = run_match(config, true);

    println!("Collecting nodes of same tree level of first...");
    let mut nodes_of_same_tree_level: HashMap<usize, Vec<usize>> = HashMap::new();
    collect_nodes_of_same_tree_level_first(&first, 0, 0, &mut nodes_of_same_tree_level);

    println!("Comparing node states of same tree level...");
    let mut cross_check = 0;
    let mut number_of_duplicates_of_each_level: HashMap<usize, usize> = HashMap::new();
    for (level, nodes) in nodes_of_same_tree_level.iter() {
        let mut unique_nodes: HashSet<_> = HashSet::new();
        let mut duplicate_nodes: HashSet<_> = HashSet::new();
        for &node_index in nodes {
            let state = first.get_node_state(node_index);
            if !unique_nodes.insert(state) {
                duplicate_nodes.insert(state);
            }
        }
        if !duplicate_nodes.is_empty() {
            number_of_duplicates_of_each_level.insert(*level, duplicate_nodes.len());
            cross_check += duplicate_nodes.len();
        }
    }
    for i in 0..nodes_of_same_tree_level.len() {
        if let Some(num_duplicates) = number_of_duplicates_of_each_level.get(&i) {
            println!("Level {}: {} duplicate states", i, num_duplicates);
        }
    }

    println!("Collecting unique states of first player...");
    let unique_states: HashSet<_> = BfsWalker::new(&first, None, usize::MAX)
        .into_iter(&first)
        .map(|pn| first.get_node_state(first.target(pn)))
        .collect();
    println!(
        "First player: {} unique states in tree with tree size of {}",
        unique_states.len(),
        first.get_tree_size()
    );
    println!(
        "Cross-check of duplicates: {}, Delta num nodes and unique states: {}",
        cross_check,
        first.get_tree_size() - unique_states.len()
    );

    println!("Collecting nodes of same tree level of second...");
    nodes_of_same_tree_level.clear();
    collect_nodes_of_same_tree_level_first(&second, 0, 0, &mut nodes_of_same_tree_level);

    println!("Comparing node states of same tree level...");
    let mut number_of_duplicates_of_each_level: HashMap<usize, usize> = HashMap::new();
    for (level, nodes) in nodes_of_same_tree_level.iter() {
        let mut unique_nodes: HashSet<_> = HashSet::new();
        let mut duplicate_nodes: HashSet<_> = HashSet::new();
        for &node_index in nodes {
            let state = first.get_node_state(node_index);
            if !unique_nodes.insert(state) {
                duplicate_nodes.insert(state);
            }
        }
        if !duplicate_nodes.is_empty() {
            number_of_duplicates_of_each_level.insert(*level, duplicate_nodes.len());
        }
    }
    for i in 0..nodes_of_same_tree_level.len() {
        if let Some(num_duplicates) = number_of_duplicates_of_each_level.get(&i) {
            println!("Level {}: {} duplicate states", i, num_duplicates);
        }
    }

    println!("Collecting unique states of second player...");
    let unique_states: HashSet<_> = BfsWalker::new(&second, None, usize::MAX)
        .into_iter(&second)
        .map(|pn| second.get_node_state(second.target(pn)))
        .collect();
    println!(
        "Second player: {} unique states in tree with tree size of {}",
        unique_states.len(),
        second.get_tree_size()
    );

    Ok(())
}

pub fn collect_nodes_of_same_tree_level_first(
    mcts_tree: &UltTTTMCTSTreeFirst,
    index: usize,
    level: usize,
    nodes_of_same_tree_level: &mut HashMap<usize, Vec<usize>>,
) {
    if let Some(states) = nodes_of_same_tree_level.get_mut(&level) {
        states.push(index);
    } else {
        nodes_of_same_tree_level.insert(level, vec![index]);
    }
    for pn in mcts_tree.get_children_path_nodes(index) {
        collect_nodes_of_same_tree_level_first(
            mcts_tree,
            mcts_tree.target(pn),
            level + 1,
            nodes_of_same_tree_level,
        );
    }
}

pub fn collect_nodes_of_same_tree_level_second(
    mcts_tree: &UltTTTMCTSTreeSecond,
    index: usize,
    level: usize,
    nodes_of_same_tree_level: &mut HashMap<usize, Vec<usize>>,
) {
    if let Some(states) = nodes_of_same_tree_level.get_mut(&level) {
        states.push(index);
    } else {
        nodes_of_same_tree_level.insert(level, vec![index]);
    }
    for pn in mcts_tree.get_children_path_nodes(index) {
        collect_nodes_of_same_tree_level_second(
            mcts_tree,
            mcts_tree.target(pn),
            level + 1,
            nodes_of_same_tree_level,
        );
    }
}
