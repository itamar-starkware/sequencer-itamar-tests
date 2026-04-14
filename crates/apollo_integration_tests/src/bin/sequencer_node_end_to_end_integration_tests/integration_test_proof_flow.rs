//! Integration test for the proof submission flow.
//!
//! Starts a single consolidated sequencer with the proof-flow genesis (default account deployed),
//! submits the same trivial invoke as block 0 in the OS `generate_cairo_pie` flow, and verifies
//! acceptance. Proof-bearing invokes can be exercised separately via `ProofFlowTxs` in
//! `apollo_integration_tests::utils`.
//!
//! The test relies on pre-generated fixture files in
//! `crates/apollo_integration_tests/resources/proof_flow/`. Run
//! `./scripts/generate_proof_flow_fixtures.sh` to regenerate them whenever the
//! chain configuration or OS version changes.

use apollo_infra_utils::test_utils::TestIdentifier;
use apollo_integration_tests::integration_test_manager::{
    IntegrationTestManager,
    BLOCK_TO_WAIT_FOR_DEPLOY_AND_INVOKE,
    DEFAULT_SENDER_ACCOUNT,
};
use apollo_integration_tests::integration_test_utils::integration_test_setup;
use apollo_integration_tests::utils::{
    load_proof_flow_snos_facts,
    ProofFlowBlockZeroInvokeTxs,
    ProofFlowTxs,
};
use blockifier::abi::constants::STORED_BLOCK_HASH_BUFFER;
use starknet_api::block::BlockNumber;
use tracing::info;

#[tokio::main]
async fn main() {
    integration_test_setup("proof_flow").await;

    const N_CONSOLIDATED_SEQUENCERS: usize = 2;
    const N_DISTRIBUTED_SEQUENCERS: usize = 0;
    const N_HYBRID_SEQUENCERS: usize = 0;

    let mut integration_test_manager = IntegrationTestManager::new(
        N_CONSOLIDATED_SEQUENCERS,
        N_DISTRIBUTED_SEQUENCERS,
        N_HYBRID_SEQUENCERS,
        None,
        TestIdentifier::ProofFlowIntegrationTest,
    )
    .await;

    let node_indices = integration_test_manager.get_node_indices();
    integration_test_manager.run_nodes(node_indices.clone()).await;

    // The proof references block 0. Its hash is written into the block-hash contract when
    // block STORED_BLOCK_HASH_BUFFER is produced. Wait long enough that block 0's hash is
    // available before a future proof-bearing tx (when enabled).
    let snos_facts = load_proof_flow_snos_facts();
    let proof_block_number = snos_facts.block_number;
    let block_hash_available_at = BlockNumber(proof_block_number.0 + STORED_BLOCK_HASH_BUFFER + 1);
    let wait_block = block_hash_available_at.max(BLOCK_TO_WAIT_FOR_DEPLOY_AND_INVOKE);
    integration_test_manager
        .test_and_verify(ProofFlowBlockZeroInvokeTxs, DEFAULT_SENDER_ACCOUNT, wait_block)
        .await;

    let block_to_wait_for_proof = BlockNumber(proof_block_number.0 + STORED_BLOCK_HASH_BUFFER + 2);

    integration_test_manager
        .test_and_verify(ProofFlowTxs::new(), DEFAULT_SENDER_ACCOUNT, block_to_wait_for_proof)
        .await;

    info!("Shutting down nodes.");
    integration_test_manager.shutdown_nodes(node_indices);

    info!("Proof flow integration test completed successfully!");
}
