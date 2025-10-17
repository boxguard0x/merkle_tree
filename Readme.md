# Merkle Tree Implementation in Rust

This project provides a basic implementation of a Merkle Tree in Rust, utilizing the `sha2` crate for SHA-256 hashing. A Merkle Tree is a binary tree structure used to efficiently and securely verify the integrity and consistency of large datasets, commonly used in blockchain and distributed systems.

## Overview

A Merkle Tree consists of:
1. **Data Blocks**: The input data to be hashed.
2. **Leaves**: The bottom layer, where each node contains the hash of a single data block.
3. **Non-Leaf Nodes**: Intermediate nodes that hash the concatenated values of their child nodes.
4. **Root Node (Merkle Root)**: The topmost node, representing a hash of all data in the tree.

This implementation constructs a Merkle Tree from a vector of bytes, creates the leaf nodes by hashing each byte, and builds the tree by iteratively hashing pairs of child nodes until the root is reached.

## Features

- **SHA-256 Hashing**: Uses the `sha2` crate to compute secure hashes.
- **Tree Construction**: Builds a binary Merkle Tree with a single root node.
- **Debug Support**: Includes `Debug` trait derivation for easy inspection of the tree structure.
- **Padding**: Handles odd-length input by appending a zero byte.

## Installation

To use this implementation, you need Rust installed. Add the following dependency to your `Cargo.toml`:

```toml
[dependencies]
sha2 = "0.10"
```

Then, include the provided code in your project.

## Usage

1. **Create a Merkle Tree**:
   The `MerkleTree::new` function takes a `Vec<u8>` as input and constructs the tree. Each byte is treated as a data block and hashed to form a leaf node.

   ```rust
   use sha2::{Digest, Sha256};

   fn main() {
       let data = vec![1, 2, 3, 4, 5, 6, 3, 5, 0];
       let tree = MerkleTree::new(data);
       println!("Merkle Tree: {:?}", tree);
   }
   ```

2. **Accessing the Tree**:
   - The `root` field contains the Merkle root as a `Vec<[u8; 32]>`.
   - The `leaves` field stores all layers of the tree as a `Vec<Vec<[u8; 32]>>`.
   - The `depth` field indicates the number of layers in the tree.

## Example

```rust
let data = vec![1, 2, 3, 4, 5, 6, 3, 5, 0];
let tree = MerkleTree::new(data);
println!("Merkle Tree: {:?}", tree);
```

This creates a Merkle Tree from the input bytes, hashes each byte to form leaves, and constructs the tree up to the root. The output will display the tree's structure, including the root, all layers, and depth.

## Limitations

- **Single-Byte Data Blocks**: The current implementation treats each input byte as a separate data block, which is unconventional. Typical Merkle Trees hash larger data blocks (e.g., transaction data).
- **Odd-Numbered Leaves**: The implementation skips unpaired leaves in layers with an odd number of nodes, which may lead to incomplete trees.
- **Memory Usage**: Stores all tree layers, which may be inefficient for large datasets.
- **No Verification**: Lacks methods for generating or verifying inclusion proofs.

## Future Improvements
[Suggestions](./ai-generated-suggestions.md)

## License

This project is licensed under the MIT License.