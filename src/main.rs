use sha2::{Digest, Sha256};

/// # In a merkle tree there are
/// 1. Data Blocks
/// 2. Leaves: This is the bottom layer of the node which each node contains a hash of a single data block
/// 3. Non leave node: Intermediate nodes that hash the concatenated values of their child nodes. These form the layers above the leaves, building up to the root.
/// 4. Root Node (Merkle Root):The topmost node, which is the hash of all data in the tree, summarizing the entire dataset.

// mod merkle {

#[derive(Debug)]
struct MerkleTree {
    root: Vec<[u8; 32]>,
    leaves: Vec<Vec<[u8; 32]>>,
    depth: u8,
}

impl MerkleTree {
    fn hash<T: AsRef<[u8]>>(data: T) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(data.as_ref());
        hasher.finalize().into()
    }
    fn new(mut data: Vec<u8>) -> Self {
        let is_data_block_even = data.len() % 2 == 0;
        if !is_data_block_even {
            data.push(0u8);
        }
        let leaves: Vec<[u8; 32]> = data.into_iter().map(|item| Self::hash(&[item])).collect();
        let tree = Self::generate_tree(leaves);
        tree
    }

    fn generate_tree(data: Vec<[u8; 32]>) -> Self {
        let mut layers: Vec<Vec<[u8; 32]>> = vec![data];
        let mut depth = 1;
        let mut current_layer_number = 1;

        while layers[current_layer_number - 1].len() != 1 {
            let current_layer = layers.last().unwrap();
            layers.push(
                current_layer
                    .clone()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(index, _)| {
                        if index % 2 != 0 || index + 1 >= current_layer.len() {
                            return None;
                        }
                        let pair: Vec<u8> =
                            [current_layer[index], current_layer[index + 1]].concat();
                        let pair_hash = Self::hash(pair);
                        // println!("Current index: {}", index);
                        Some(pair_hash)
                    })
                    .collect(),
            );
            current_layer_number += 1;
            depth += 1;
        }

        MerkleTree {
            root: layers[layers.len() - 1].clone(),
            leaves: layers,
            depth
        }
    }
}

fn main() {
    let shii = MerkleTree::new(vec![1, 2, 3, 4, 5, 6, 3, 5, 0]);
    println!("Checking stuff {:?}", shii)
}

// }
