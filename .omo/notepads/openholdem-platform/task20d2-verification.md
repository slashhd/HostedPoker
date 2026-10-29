# Task20d2 Verification Records

These UTF-8 records consolidate predecessor QA and actual new landing execution without rewriting original logs. Original-file SHA256 values identify the raw bytes. UTF-16 BOM detection and removal of presentation NUL characters are decoding only. Latest START through END command blocks are included; earlier appended runs are not counted as current.

## Attribution And Limits

- Oracle run3 is the independent current APPROVE/HIGH at 2026-10-29T08:54:30Z: backend511 non-doc +8 docs, frontend239, focused repeat127+10, eight consumers, strict/static/build gates. This is predecessor execution, not newly run by the landing executor. All41 approved source hashes remained identical through landing.
- New landing execution: five actual HEAD archive exports, future-new absence22/6/1/0/0, exact export inventories and metadata target checks, strict Clippy/build/fmt per prefix, meaningful tests and actual consumers. Final MAIN focused159 + docs8 and consumer10 are new runs. No full backend511 or frontend239 rerun is claimed here.
- Genuine behavioral RED is recorded in task20d2-implementation-run2.md:52-56: HTTP-created authenticated wire update expected Accepted(1), received Error IllegalAction. The implementation report records exit101; a separate raw RED command/exit log was not retained among the available named raw artifacts. This consolidation does not invent a raw RED exit or timestamp. It preserves the report verbatim below.
- Rust LSP remains UNVERIFIED; no retry/install. Startup-owner finite CPU joining is intentional; normal actor/reader/Close never waits for solver completion. No DB durability, full-platform, Task21/22 or parent Task20 closure claim.

## Historical RED Report (Not A Raw Exit Receipt)
Original: task20d2-implementation-run2.md SHA256=D2624A49FDFCAFC40985293C50176FA388CE7ED9FF1284B22C9ABD2BC93DC815
```text
- Public root/helper graph compiled after correcting two test-only type errors
  and the omitted REST commandId. Genuine behavioral RED then executed one test:
  `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test
  room_settings_wire -- --nocapture`, exit 101, expected Accepted(1), actual
  authenticated `Error { error: IllegalAction }`. HTTP creation succeeded.
```

## task20d2-gate-run3-backend.log
Original SHA256=6A19CC757D3E84C09A90E9F95207B4A4844C2A2D88EEBAB42EAEBCB68C523325
```text
START 2026-10-29T08:41:00Z rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:540
+ ... :CI='true'; rtk proxy cargo test --locked --manifest-path backend/Car ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `test` profile [unoptimized] target(s) in 16.99s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.38s

     Running unittests src\main.rs (backend/target\debug\deps\openholdem_backend-3af084cefb911d48.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\action_bounds.rs (backend/target\debug\deps\action_bounds-758401f93a21db29.exe)

running 2 tests
test reversed_bounds_are_rejected ... ok
test inclusive_bounds_match_exact_integer_order ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\auth_api.rs (backend/target\debug\deps\auth_api-26666342e98958b0.exe)

running 9 tests
test unknown_operation_returns_typed_json_error ... ok
test security::transport_peer_not_forwarding_headers_owns_source_budget ... ok
test interruption::repeated_dropped_http_replies_finish_rotation_and_recover_bootstrap ... ok
test security::malformed_mismatched_and_oversized_bodies_never_rotate ... ok
test security::duplicate_headers_foreign_origin_content_type_and_csrf_are_denied ... ok
test malformed_utf8_operation_returns_typed_json_error ... ok
test security::seat_fence_revocation_and_stale_proofs_survive_http_adaptation ... ok
test register_login_guest_and_own_stats_flow ... ok
test bad_credentials_foreign_stats_and_guest_persistence_are_denied ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.81s

     Running tests\auth_limits.rs (backend/target\debug\deps\auth_limits-851d8653e8b6e30f.exe)

running 5 tests
test source_burst_is_bounded_and_refills ... ok
test session_failures_are_limited_across_source_addresses ... ok
test source_minute_budget_applies_even_with_refilled_burst ... ok
test ephemeral_capacity_is_reclaimed_only_after_expiry ... ok
test account_failures_are_limited_across_fresh_bootstrap_sessions ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.37s

     Running tests\auth_passwords.rs (backend/target\debug\deps\auth_passwords-8838983b6bb296d8.exe)

running 2 tests
test hostile_phc_costs_are_refused_before_hash_work ... ok
test salts_and_bounded_phc_parameters_protect_passwords ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s

     Running tests\auth_policy.rs (backend/target\debug\deps\auth_policy-cfc6f875a0416287.exe)

running 2 tests
test credentials_and_headers_never_print_secrets ... ok
test cookies_follow_explicit_deployment_mode ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\auth_rotation.rs (backend/target\debug\deps\auth_rotation-ac5aeb6f392f7b1b.exe)

running 1 test
test registered_rotation_survives_reopen_without_restoring_old_authority ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.76s

     Running tests\auth_security.rs (backend/target\debug\deps\auth_security-c67c76b577b73df4.exe)

running 7 tests
test seated_source_cannot_be_replaced_or_logged_out ... ok
test storage_failure_closes_all_live_authority ... ok
test recovery::fresh_device_login_recovers_registered_identity_and_shares_held_seat ... ok
test absolute_expiry_survives_frequent_refreshes ... ok
test spoofed_ids_csrf_origins_and_old_tokens_are_rejected ... ok
test recovery::seated_source_cannot_switch_to_another_registered_account ... ok
test registered_guest_and_bootstrap_sessions_rotate_and_expire ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.78s

     Running tests\betting_rounds.rs (backend/target\debug\deps\betting_rounds-2a3393fd81bbfc79.exe)

running 13 tests
test boundaries::heads_up_has_small_blind_first_preflop_and_big_blind_first_postflop ... ok
test boundaries::idle_and_unbet_actions_reject_without_mutation ... ok
test boundaries::an_unacted_player_can_raise_a_short_opening_by_a_full_increment ... ok
test cumulative_short_all_ins_reopen_per_player_and_preserve_minimum ... ok
test edges::big_blind_keeps_option_and_streets_reset_only_street_commitments ... ok
test edges::targets_are_total_street_values_and_full_raise_changes_increment ... ok
test edges::folded_and_all_in_players_are_skipped_and_fold_win_never_runs_out ... ok
test edges::short_opening_all_in_cannot_be_completed_or_reopen_a_checker ... ok
test edges::outstanding_short_call_precedes_runout_and_dry_side_pot_is_rejected ... ok
test illegal_actions_leave_state_and_chips_unchanged ... ok
test edges::short_blinds_keep_nominal_call_when_contested_but_not_a_dry_excess ... ok
test inventory::physical_payments_reject_atomically_and_exchange_exact_value ... ok
test properties::generated_actions_conserve_value_reject_atomically_and_terminate ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

     Running tests\cards_rng.rs (backend/target\debug\deps\cards_rng-bd15296aa05b954f.exe)

running 7 tests
test burn_consumes_one_card_and_rejects_an_empty_deck ... ok
test different_entropy_changes_the_dealt_order ... ok
test entropy_failure_refuses_hand_without_mutation ... ok
test seeded_test_decks_have_unique_cards_and_correct_burns ... ok
test successful_reshuffle_replaces_consumed_deck_with_a_fresh_fixture ... ok
test street_deals_reject_exhaustion_without_consuming_cards ... ok
test every_seed_preserves_all_physical_cards ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\chip_bounds.rs (backend/target\debug\deps\chip_bounds-825665dad5275bf8.exe)

running 3 tests
test automatic_candidates_follow_target_cutoff ... ok
test circulating_cap_rejects_resource_exhaustion_without_shrinking_money ... ok
test denominations_reject_malformed_sets_before_allocating ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\chip_cache.rs (backend/target\debug\deps\chip_cache-5130dd2a4e251bd1.exe)

running 3 tests
test cache_reuses_sorted_keys_and_evicts_before_ninth_table ... ok
test cache_churn_never_exceeds_eight_tables ... ok
test full_capacity_cache_remains_bounded_at_million_unit_cap ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.77s

     Running tests\chip_change.rs (backend/target\debug\deps\chip_change-c27aa1afd0ed6408.exe)

running 6 tests
test custom_counterexample_and_deterministic_tie_are_exact ... ok
test automatic_greedy_matches_brute_force ... ok
test custom_change_matches_independent_brute_force ... ok
test unit_only_solver_returns_all_million_chips ... ok
test every_small_denomination_set_matches_count_vector_oracle ... ok
test solver_handles_maximum_cap_and_rejects_larger_queries ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s

     Running tests\chip_config.rs (backend/target\debug\deps\chip_config-19a3eb1abfbf8e64.exe)

running 6 tests
test custom_admission_preserves_paired_counts_and_forces_fixed_buy_in ... ok
test automatic_admission_reserves_small_chips_before_greedy_remainder ... ok
test invalid_ordered_settings_and_buy_in_caps_are_rejected ... ok
test arbitrary_resource_caps_above_the_limit_are_rejected ... ok
test admission_rejects_crossing_the_configured_room_cap ... ok
test automatic_inventory_conserves_every_selected_buy_in ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\chip_inventory.rs (backend/target\debug\deps\chip_inventory-58c7797dc1f7c59c.exe)

running 3 tests
test bank_exchange_and_refund_preserve_exact_value ... ok
test rejected_payments_preserve_the_original_inventory ... ok
test manual_payment_and_numeric_debit_have_identical_remaining_value ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests\chip_math.rs (backend/target\debug\deps\chip_math-0edd122a6ff34960.exe)

running 2 tests
test malformed_templates_overflow_and_resource_exhaustion_are_rejected ... ok
test custom_change_is_optimal_and_manual_change_conserves_value ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\chip_service.rs (backend/target\debug\deps\chip_service-89fafa3c9bf1fd1c.exe)

running 1 test
test blocking_solver_keeps_runtime_responsive_and_retains_permit_on_cancellation ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.76s

     Running tests\completed_results.rs (backend/target\debug\deps\completed_results-a7e8eaf6fbd7d388.exe)

running 15 tests
test edges::completion_timestamp_rejects_negative_and_preserves_maximum ... ok
test edges::guest_only_completion_stores_only_an_anonymous_marker ... ok
test mismatched_hash_is_refused_before_admission ... ok
test edges::foreign_key_failure_cannot_leave_earlier_results_or_marker ... ok
test coordinator::late_commit_ack_survives_request_task_cancellation ... ok
test coordinator::exhausted_ambiguous_ack_retries_pause_with_same_input_for_resume ... ok
test coordinator::real_sqlite_busy_retries_after_external_writer_releases_lock ... ok
test identical_concurrent_submissions_apply_once ... ok
test rollback_conflicting_hash_and_partial_participants_are_rejected ... ok
test coordinator::cancelled_reply_and_owner_drop_drain_bounded_accepted_work ... ok
test atomic_results_and_ambiguous_commit_retry_apply_once ... ok
test edges::maximum_and_above_javascript_integer_amounts_survive_reopen ... ok
test edges::aggregate_limits_rollback_earlier_participants_without_float_promotion ... ok
test changed_metadata_or_result_and_missing_aggregate_are_permanent_conflicts ... ok
test every_precommit_stage_rolls_back_all_writes ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s

     Running tests\custom_solver_actor.rs (backend/target\debug\deps\custom_solver_actor-f9c28828c104afa8.exe)

running 1 test
test custom_actor_keeps_live_solver_through_churn_and_commits_exact_counts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.72s

     Running tests\database_constraints.rs (backend/target\debug\deps\database_constraints-e32fddc4b4263f9e.exe)

running 4 tests
test completion_constraints_reject_guests_partial_results_and_invalid_hashes ... ok
test aggregate_constraints_reject_guests_inconsistent_counts_and_numeric_overflow ... ok
test identity_constraints_reject_invalid_and_duplicate_registered_users ... ok
test sessions_reject_raw_tokens_guests_and_invalid_expiry ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests\database_integrity.rs (backend/target\debug\deps\database_integrity-544adc519e7d694e.exe)

running 4 tests
test initialization_rejects_missing_required_index ... ok
test initialization_rejects_unexpected_result_triggers ... ok
test initialization_rejects_existing_check_violations ... ok
test initialization_rejects_existing_foreign_key_violations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests\database_schema.rs (backend/target\debug\deps\database_schema-ba9b5d8bb6f3d38f.exe)

running 7 tests
test unsafe_sqlite_versions_are_rejected ... ok
test persistence_conversions_preserve_integer_boundaries_without_truncation ... ok
test incompatible_existing_schema_prevents_initialization ... ok
test invalid_schema_and_duplicate_result_are_rejected ... ok
test persistent_integer_boundaries_survive_reopening ... ok
test changed_migration_checksum_prevents_initialization ... ok
test migrations_and_durable_pragmas_are_idempotent ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests\domain_types.rs (backend/target\debug\deps\domain_types-1b3fb17751a08449.exe)

running 12 tests
test invalid_signed_decimals_are_rejected ... ok
test exact_money_round_trip ... ok
test count_limits_reject_out_of_range_and_non_integer_json ... ok
test overflow_underflow_and_malformed_amounts_are_rejected ... ok
test revisions_and_counters_preserve_the_full_u64_range ... ok
test numeric_json_is_rejected_at_every_exact_quantity_boundary ... ok
test signed_net_boundaries_are_exact ... ok
test zero_and_maximum_arithmetic_boundaries_are_exact ... ok
test typed_uuid_json_round_trips_and_rejects_invalid_values ... ok
test checked_arithmetic_matches_wide_oracle_when_operands_are_valid ... ok
test decimal_round_trip_preserves_value_when_amount_is_valid ... ok
test signed_delta_matches_wide_oracle_when_stacks_are_valid ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\engine_contract.rs (backend/target\debug\deps\engine_contract-7149f48497f3e86a.exe)

running 22 tests
test adapter_contract::invalid_adapter_action_preserves_engine_state ... ok
test adapter_contract::fake_transport_rejects_client_supplied_identity_and_awards ... ok
test altered_participant_snapshot_cannot_resolve_active_hand ... ok
test adapter_contract::serialized_projection_contains_only_recipient_private_value ... ok
test adapter_contract::typed_adapter_projects_each_recipient_before_encoding ... ok
test award_contract::prepared_awards_are_visible_only_after_exact_commit ... ok
test double_commit_preserves_committed_awards ... ok
test invalid_actions_leave_playing_state_unchanged ... ok
test award_contract::projection_rejects_undealt_recipients ... ok
test double_and_stale_commits_cannot_finalize_another_hand ... ok
test idle_and_committed_states_reject_resolution ... ok
test non_poker_engine_uses_same_contract ... ok
test outcome_cannot_be_committed_before_resolution ... ok
test pending_outcome_blocks_actions_and_new_hand ... ok
test rejection_contract::active_hand_cannot_be_replaced ... ok
test rejection_contract::changed_hand_user_or_starting_stack_cannot_resolve ... ok
test rejection_contract::idle_commit_preserves_idle_state ... ok
test rejection_contract::pending_resolution_cannot_replace_frozen_outcome ... ok
test rejection_contract::unknown_actor_cannot_resolve_a_hand ... ok
test reused_last_hand_id_is_rejected ... ok
test stale_commit_preserves_the_next_playing_hand ... ok
test wrong_hand_or_hash_preserves_pending_outcome ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\foundation.rs (backend/target\debug\deps\foundation-5933b51104ebd90c.exe)

running 2 tests
test configuration_defaults_are_valid ... ok
test ephemeral_listen_port_is_rejected ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\hand_evaluation.rs (backend/target\debug\deps\hand_evaluation-5c24cf289ab6c0de.exe)

running 3 tests
test duplicate_invalid_cards_and_kicker_traps_are_detected ... ok
test release_evaluator_benchmark ... ok
test exhaustive_histogram_and_seven_card_oracle_agree ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.67s

     Running tests\hand_lifecycle.rs (backend/target\debug\deps\hand_lifecycle-0afec77a065d5960.exe)

running 14 tests
test hand_lifecycle::failures::duplicate_principals_accounts_and_out_of_range_rosters_are_atomic ... ok
test hand_lifecycle::failures::invalid_settings_never_replace_the_ready_table ... ok
test hand_lifecycle::failures::eligibility_skips_waiting_sitout_zero_and_vacancies_without_compaction ... ok
test hand_lifecycle::failures::registered_facts_are_owned_and_accounting_order_is_not_seat_order ... ok
test hand_lifecycle::inventory::missing_or_underbounded_solvers_reject_before_any_blind_is_published ... ok
test heads_up_transition_advances_prior_big_blind_even_when_button_survives ... ok
test hand_lifecycle::failures::partial_entropy_failure_preserves_roster_blinds_and_first_button ... ok
test insufficient_ready_players_and_mid_hand_participant_changes_are_rejected ... ok
test transition_to_heads_up_advances_even_when_prior_big_blind_left ... ok
test reserved_player_is_dealt_only_in_next_valid_hand_with_prior_positions ... ok
test heads_up_and_multiway_blind_order_are_correct ... ok
test short_blinds_are_all_in_without_voluntary_action ... ok
test hand_lifecycle::inventory::blind_posting_conserves_arbitrary_positive_stacks ... ok
test hand_lifecycle::inventory::custom_blind_exchange_conserves_exact_numeric_and_inventory_value ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s

     Running tests\lobby_api.rs (backend/target\debug\deps\lobby_api-c489794458355cff.exe)

running 17 tests
test discovery_fails_instead_of_copying_metadata_when_actor_inbox_is_full ... ok
test mutation_security::anonymous_bootstrap_revoked_and_expired_principals_cannot_create ... ok
test discovery_denies_missing_bootstrap_and_revoked_sessions ... ok
test mutation_policy::checked_settings_reject_invalid_values_without_publishing_rooms ... ok
test actor::independent_rooms_follow_current_actor_occupancy_and_real_phases ... ok
test mutation_policy::invalid_buyin_and_unknown_selectors_never_grant_membership ... ok
test mutation_security::merged_common_uri_and_join_methods_have_typed_noncacheable_fallbacks ... ok
test discovery_rejects_queries_and_duplicate_sensitive_headers ... ok
test discovery_returns_all_128_rooms_and_creation_rejects_the_129th ... ok
test mutation_policy::code_and_id_share_password_failure_budget ... ok
test mutation_security::mutations_reject_malformed_variant_path_and_bounded_body_inputs ... ok
test mutation_security::mutations_enforce_constant_time_csrf_origin_and_unambiguous_headers ... ok
test creation_discovery_and_live_counts_follow_actor_state ... ok
test mutations::custom_and_numeric_creation_preserve_exact_checked_settings ... ok
test unseated_registered_and_guest_principals_discover_an_empty_lobby ... ok
test protected_rooms_publish_exact_settings_but_no_credentials_or_game_payload ... ok
test code_join_does_not_bypass_password_or_capacity ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.45s

     Running tests\lobby_counts.rs (backend/target\debug\deps\lobby_counts-7a6efbd643e096ac.exe)

running 1 test
test lobby_metadata_accepts_only_bounded_integer_counts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\lobby_live.rs (backend/target\debug\deps\lobby_live-922ced9b60a14b50.exe)

running 10 tests
test phases::real_actor_streets_and_retirement_publish_only_changed_public_content ... ok
test security::subscription_before_valid_csrf_hello_closes_without_lobby_data ... ok
test fifo::one_socket_keeps_room_start_before_its_ack_while_receiving_live_lobby_updates ... ok
test maximum_unicode_and_escaped_rooms_are_reconstructed_from_every_bounded_socket_part ... ok
test security::server_push_preserves_registered_durable_idle_and_expired_source_does_not_starve_guest ... ok
test recovery::initialized_observer_recovers_after_temporary_capture_failure_without_resubscribing ... ok
test recovery::rejected_resubscription_preserves_the_previously_initialized_observer ... ok
test recovery::failed_initial_subscription_is_rejected_and_requires_a_fresh_successful_subscribe ... ok
test unseated_subscriptions_receive_http_creation_admission_and_fresh_acknowledged_snapshots ... ok
test backpressure::slow_multipart_observer_does_not_block_a_healthy_socket_or_room_admission ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.26s

     Running tests\lobby_parts.rs (backend/target\debug\deps\lobby_parts-728e261002e5968c.exe)

running 4 tests
test exact_queue_capacity_admits_whole_set_or_changes_nothing ... ok
test failed_lobby_set_leaves_queue_unchanged ... ok
test source_mutation_cannot_change_a_prepared_revision ... ok
test complete_large_lobby_fits_bounded_delivery ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s

     Running tests\lobby_parts_edges.rs (backend/target\debug\deps\lobby_parts_edges-acce6008a518e960.exe)

running 5 tests
test invalid_source_sets_fail_closed ... ok
test malformed_part_scalars_and_unknown_fields_are_rejected ... ok
test exact_serialized_part_boundary_is_enforced ... ok
test critical_fifo_survives_batches_and_closed_admission ... ok
test all_supported_shapes_round_trip_without_losing_rooms ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.63s

     Running tests\lobby_wire.rs (backend/target\debug\deps\lobby_wire-43a39c39b372f473.exe)

running 1 test
test rust_queue_exports_complete_large_revisions ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.47s

     Running tests\participant_snapshot.rs (backend/target\debug\deps\participant_snapshot-f0525cfef4de87a7.exe)

running 3 tests
test snapshot_keeps_authorized_facts_after_membership_changes ... ok
test duplicate_principals_and_users_are_rejected ... ok
test empty_snapshot_is_rejected ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\pending_outcome.rs (backend/target\debug\deps\pending_outcome-b50ed699dbb9d7c5.exe)

running 7 tests
test credits_exceeding_end_stack_are_rejected ... ok
test canonical_payload_changes_with_frozen_identity_and_start_stack ... ok
test chip_gain_without_award_is_rejected_before_hashing ... ok
test canonical_payload_is_order_independent_and_hashes_exact_bytes ... ok
test missing_duplicate_and_foreign_results_are_rejected ... ok
test refund_does_not_count_as_win_and_showdown_win_requires_award ... ok
test unbalanced_outcome_is_rejected ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\pot_settlement.rs (backend/target\debug\deps\pot_settlement-6c9654a9831c9f0f.exe)

running 8 tests
test folded_winners_and_duplicate_or_unconfirmed_awards_are_rejected ... ok
test edges::stale_and_foreign_receipts_preserve_playing_pending_and_committed_phases ... ok
test edges::commit_preserves_reservations_next_hand_flags_and_frozen_zero_net_departures ... ok
test side_pots_refunds_and_odd_chips_conserve_every_unit ... ok
test edges::board_tie_excludes_folded_money_from_eligibility_but_not_pots ... ok
test inventory::blind_only_terminal_preparation_failure_preserves_idle_roster ... ok
test inventory::terminal_payment_and_runout_roll_back_when_any_inventory_cannot_be_prepared ... ok
test properties::generated_all_ins_and_folds_conserve_exact_awards_and_frozen_participants ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

     Running tests\projection_seat_ownership.rs
(backend/target\debug\deps\projection_seat_ownership-fa7daa1b44662048.exe)

running 5 tests
test hand_balances_remain_authoritative_when_betting_is_live ... ok
test hand_balances_remain_authoritative_when_awards_are_pending ... ok
test current_availability_is_projected_when_completed_hand_is_committed ... ok
test current_seat_owns_rebuy_when_completed_hand_is_committed ... ok
test current_seat_owns_new_grant_when_same_principal_rejoins_elsewhere ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\protocol_boundaries.rs (backend/target\debug\deps\protocol_boundaries-ae629990f45b85dc.exe)

running 9 tests
test exact_scalar_boundaries_round_trip_when_canonical ... ok
test numeric_counts_reject_out_of_range_values ... ok
test identities_and_card_faces_reject_noncanonical_input ... ok
test scalar_overflow_and_noncanonical_text_are_rejected ... ok
test every_action_accepts_only_its_explicit_fields ... ok
test player_action_rejects_missing_revision ... ok
test player_action_round_trips_zero_and_maximum_revision ... ok
test player_action_rejects_numeric_and_noncanonical_revision ... ok
test private_state_fields_are_rejected_inside_server_snapshots ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\protocol_contract.rs (backend/target\debug\deps\protocol_contract-c1542431bd20ba14.exe)

running 5 tests
test malformed_versions_are_invalid_messages_when_not_unsigned_integers ... ok
test rest_version_and_principal_injection_are_rejected ... ok
test guest_stats_error_round_trips_without_saved_history ... ok
test invalid_version_identity_fields_and_numeric_money_are_rejected ... ok
test generated_contract_matches_serialized_fixtures ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests\room_actor.rs (backend/target\debug\deps\room_actor-1e74f3e469ef3850.exe)

running 12 tests
test mailbox::dropped_unrun_actor_releases_queued_requests_and_members ... ok
test mailbox::bounded_mailbox_retains_accepted_work_after_reply_cancellation ... ok
test boundaries::stale_context_illegal_actions_and_non_admin_start_preserve_state ... ok
test boundaries::idle_mailbox_deadline_folds_without_a_client_action ... ok
test settlement::pending_settlement_services_reads_without_awards_until_exact_receipt ... ok
test stale_timer_races_and_forged_system_commands_do_not_mutate ... ok
test mailbox::cancelled_queued_join_keeps_one_grant_until_actor_is_dropped ... ok
test boundaries::all_in_player_is_never_timed_out_while_other_players_check ... ok
test mailbox::actor_admission_preserves_frozen_hand_and_releases_leases_on_abort ... ok
test monotonic_turns_and_generic_engine_are_serialized ... ok
test settlement::wrong_or_dropped_receipts_leave_pending_outcome_unpublished ... ok
test boundaries::deadline_action_wins_before_but_never_at_or_after_boundary ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.82s

     Running tests\room_admin.rs (backend/target\debug\deps\room_admin-6c2e910509b7cb88.exe)

running 9 tests
test edges::generic_game_pause_commits_before_becoming_effective ... ok
test expired_admin_controls_leave_state_unchanged ... ok
test resume_during_pending_settlement_rejects_without_mutation ... ok
test pause_between_hands_blocks_start_until_resume ... ok
test non_admin_and_foreign_controls_leave_state_unchanged ... ok
test edges::resume_during_live_hand_keeps_queued_pause_and_turn ... ok
test requested_pause_becomes_effective_only_after_exact_commit ... ok
test edges::wrong_receipt_never_activates_requested_pause_or_allows_resume ... ok
test live_pause_preserves_exact_turn_view_and_timeout ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.43s

     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok
test wire_retry_preserves_close_requested_before_failure ... ok
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
test subscribed_admin_receives_publication_before_control_ack ... ok
test wire_retry_preserves_close_requested_after_failure ... ok
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.48s

     Running tests\room_admission.rs (backend/target\debug\deps\room_admission-53a6c05669e60746.exe)

running 8 tests
test edges::malformed_codes_buy_ins_and_unauthenticated_grants_are_denied ... ok
test races::concurrent_same_room_rejoins_grant_once_at_exact_circulation_cap ... ok
test races::concurrent_full_room_and_global_seat_claims_never_leak_grants ... ok
test edges::principal_creation_and_password_failure_budgets_are_enforced ... ok
test edges::numeric_buy_in_and_password_id_rejoin_keep_original_inventory ... ok
test races::simultaneous_wrong_passwords_cannot_overrun_principal_failure_budget ... ok
test public_and_password_code_admission_assigns_exact_stacks ... ok
test wrong_password_full_room_duplicate_seat_and_room_limit_are_denied ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.30s

     Running tests\room_cancellation.rs (backend/target\debug\deps\room_cancellation-8f57ca43e0755ae7.exe)

running 1 test
test repeated_cancelled_hash_and_solver_preparation_never_publish_membership ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.42s

     Running tests\room_close.rs (backend/target\debug\deps\room_close-feb7e7e658ef7417.exe)

running 5 tests
test active_wire_close_waits_for_exact_completion_before_terminal ... ok
test deferred_close_publishes_context_for_other_principals_legal_wire_action ... ok
test settling_wire_close_waits_for_exact_completion_before_terminal ... ok
test nonsubscribed_close_preserves_ack_without_implicit_subscription ... ok
test subscribed_close_preserves_terminal_and_releases_membership ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s

     Running tests\room_departure.rs (backend/target\debug\deps\room_departure-041c12446b143aae.exe)

running 7 tests
test edges::foreign_repeated_and_final_member_departure_reject_without_mutation ... ok
test nonadmin_self_departure_preserves_the_incumbent ... ok
test edges::playing_and_pending_departure_preserve_turn_and_frozen_outcome ... ok
test departure_transfers_authority_and_releases_the_global_fence ... ok
test native_departure_updates_real_authenticated_remaining_websockets ... ok
test oldest_held_succession_uses_pre_and_post_attach_admission_not_uuid ... ok
test edges::expired_departure_rejects_without_releasing_the_seat ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.04s

     Running tests\room_release.rs (backend/target\debug\deps\room_release-c91fecb8c0d04f4f.exe)

running 9 tests
test engine_release_allows_empty_roster_without_actor_orphan_policy ... ok
test non_poker_release_obeys_same_between_hand_contract ... ok
test blind_only_all_in_pending_release_rejects_without_current_actor ... ok
test prehand_release_returns_exact_balance_and_preserves_other_seats ... ok
test committed_release_retains_result_and_heads_up_big_blind_progression ... ok
test unknown_player_release_is_typed_and_atomic ... ok
test playing_release_rejects_dealt_and_undealt_seats ... ok
test pending_release_preserves_outcome_participants_hash_and_views ... ok
test custom::custom_release_keeps_owned_solver_and_exact_committed_inventory ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.27s

     Running tests\room_settings.rs (backend/target\debug\deps\room_settings-abe62a00b1df242c.exe)

running 1 test
test malformed_settings_and_passwords_are_rejected ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\room_settings_service.rs (backend/target\debug\deps\room_settings_service-eae71d3a07be9cc0.exe)

running 5 tests
test automatic_update_reassigns_grant_without_charging_creation_quota ... ok
test worker::busy_worker_preflight_and_cancelled_preparation_leave_the_room_unchanged ... ok
test authority::foreign_non_admin_other_seat_and_stopped_requests_preserve_configuration ... ok
test modes::mode_transitions_replace_exact_grants_and_later_admission_policy ... ok
test lease::replaced_custom_lease_survives_eviction_and_rejections_then_plays_exactly ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.49s

     Running tests\room_settings_updates.rs (backend/target\debug\deps\room_settings_updates-424ffeffe8a17f07.exe)

running 8 tests
test generic::generic_factory_rejections_preserve_the_engine_then_fresh_replacement_can_act ... ok
test mailbox::cancelled_replies_keep_two_complete_replacements_in_mailbox_order ... ok
test mailbox::unsent_full_closed_and_queued_actor_drop_release_candidate_resources ... ok
test edges::foreign_room_and_live_pending_and_committed_hands_reject_without_mutation ... ok
test edges::expired_session_rejects_prepared_candidate_without_changing_publication ... ok
test replacement_reassigns_the_sole_admin_grant_when_preflight_succeeds ... ok
test edges::paused_first_hand_failure_still_allows_replacement_without_resuming ... ok
test edges::advisory_preflight_does_not_reserve_a_sole_seat_or_admin_authority ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s

     Running tests\room_settings_wire.rs (backend/target\debug\deps\room_settings_wire-b7e50b219ced200c.exe)

running 10 tests
test invalid_custom_template_is_correlated_without_mutation ... ok
test numeric_visuals_are_correlated_without_mutation ... ok
test authenticated_nonadmin_cannot_replace_settings ... ok
test custom_wire_replacement_preserves_counts_and_fixed_bounds ... ok
test foreign_incarnation_is_not_an_admission_capability ... ok
test second_seat_blocks_wire_settings_without_resetting_grants ... ok
test http_created_room_accepts_numeric_wire_replacement ... ok
test automatic_wire_replacement_publishes_exact_inventory_and_lobby ... ok
test invalid_bounds_are_correlated_without_mutation ... ok
test malformed_wire_envelopes_keep_invalid_message ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s

     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

     Running tests\room_settlement_failure_native.rs
(backend/target\debug\deps\room_settlement_failure_native-cda6a3dc487b7465.exe)

running 5 tests
test explicit_failure_retries_identical_outcome_until_exact_success ... ok
test pause_requested_during_failure_survives_storage_resume ... ok
test prior_committed_result_survives_second_hand_failure_and_retry ... ok
test pause_requested_before_failure_survives_storage_resume ... ok
test unauthorized_retry_and_pending_controls_cannot_bypass_failure ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.42s

     Running tests\runtime_lifetime.rs (backend/target\debug\deps\runtime_lifetime-c9546844f7c3553f.exe)

running 3 tests
test cancelled_creation_and_invalid_source_leave_no_grants ... ok
test full_runtime_refuses_room_129_without_affecting_live_actors ... ok
test runtime_drop_stops_actors_retires_codes_and_releases_seats ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s

     Running tests\runtime_limits.rs (backend/target\debug\deps\runtime_limits-588f24af03f5016f.exe)

running 1 test
test exhausted_creation_budget_rejects_custom_room_before_busy_solver ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s

     Running tests\runtime_rooms.rs (backend/target\debug\deps\runtime_rooms-ac684e1e24eaa907.exe)

running 3 tests
test automatic_custom_and_numeric_creation_run_real_actors ... ok
test pending_outcome_remains_unawarded_until_durable_integration ... ok
test password_and_code_admission_use_same_live_registry ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.82s

     Running tests\seat_positions.rs (backend/target\debug\deps\seat_positions-cb1c8f0c92ab1b35.exe)

running 3 tests
test malformed_seats_and_position_sets_are_rejected ... ok
test every_first_hand_subset_uses_lowest_active_button ... ok
test every_seat_subset_and_prior_anchor_obeys_moving_button_policy ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests\solver_cancellation.rs (backend/target\debug\deps\solver_cancellation-2db8892650256b6b.exe)

running 1 test
test both_apis_keep_worker_admission_when_queued_requester_is_cancelled ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s

     Running tests\solver_constructor.rs (backend/target\debug\deps\solver_constructor-33b64050cbbbd28e.exe)

running 3 tests
test numeric_custom_constructor_keeps_lease_without_requiring_inventory ... ok
test constructor_rejects_missing_mismatched_or_underbounded_custom_lease ... ok
test constructor_drops_provisional_lease_when_grant_is_rejected ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

     Running tests\solver_leases.rs (backend/target\debug\deps\solver_leases-62927054fe51036d.exe)

running 6 tests
test evicted_canonical_key_reuses_resident_when_all_slots_are_owned ... ok
test exhausted_budget_rejects_before_build_and_recovers_after_drop ... ok
test evicted_live_key_reuses_resident_when_reacquired ... ok
test all_136_residents_are_accounted_and_the_next_build_is_busy ... ok
test active_profiles_are_not_limited_to_cache_capacity ... ok
test repeated_churn_prunes_dead_keys ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\state_masking.rs (backend/target\debug\deps\state_masking-3347e88061fb38c6.exe)

running 9 tests
test edges::sanitized_errors_serialize_no_diagnostic_values ... ok
test edges::illegal_current_actor_target_does_not_change_any_recipient_capture ... ok
test edges::pending_and_failure_payloads_withhold_prepared_all_in_awards ... ok
test edges::last_committed_result_survives_new_hand_and_failed_receipts ... ok
test opponents_folded_cards_deck_and_errors_never_leak ... ok
test own_cards_and_legitimate_showdown_are_projected ... ok
test fold_win_keeps_winner_private_for_every_recipient ... ok
test legal_bounds_are_only_projected_to_the_current_actor ... ok
test edges::every_table_size_masks_each_street_and_all_in_runout ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.92s

     Running tests\ws_idle.rs (backend/target\debug\deps\ws_idle-c892b9eade6cca89.exe)

running 20 tests
test fatal_storage::metadata_integrity_failure_still_revokes_all_authority ... ok
test blocked::repeated_socket_close_releases_renewal_and_connection_budget ... ok
test expiry::continuous_registered_activity_stops_at_original_seven_day_absolute ... ok
test blocked::sqlite_blocked_touch_does_not_block_authorized_socket_snapshots ... ok
test expiry::malformed_commands_and_wrong_pong_do_not_renew ... ok
test expiry::inactivity_expires_original_registered_lease ... ok
test expiry::guest_activity_never_extends_original_twenty_four_hour_expiry ... ok
test expiry::matching_heartbeat_pong_renews_without_protected_command ... ok
test blocked::accepted_touch_finishes_safely_after_socket_requester_cancels ... ok
test capacity::limited_renewal_keeps_only_known_lease_without_blocking_commands ... ok
test rotation::logout_before_pending_refresh_never_revives_old_token ... ok
test storage_failure::readonly_metadata_write_denies_new_authentication_without_poisoning_known_authority ... ok
test registered_commands_renew_original_lease_past_upgrade_idle_deadline ... ok
test rotation::logout_after_pending_refresh_never_revives_old_token ... ok
test rotation::rotation_after_pending_refresh_never_revives_old_token ... ok
test rotation::rotation_before_pending_refresh_never_revives_old_token ... ok
test fatal_storage::credential_transaction_busy_remains_fatal_not_maintenance ... ok
test storage_failure::continuing_busy_failure_expires_at_original_deadline_without_resurrection ... ok
test blocked::public_http_and_private_registered_socket_clock_proof ... ok
test storage_failure::actual_busy_timeout_preserves_known_leases_and_recovers ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.07s

     Running tests\ws_security.rs (backend/target\debug\deps\ws_security-3385c0f7c20a3819.exe)

running 12 tests
test hostile::unmasked_frame_is_rejected_on_actual_socket ... ok
test ordering::logout_closes_live_socket_and_reconnect_reauthorizes ... ok
test handshake::no_identity_or_projection_before_csrf_hello ... ok
test backpressure::slow_socket_overflow_does_not_disconnect_healthy_publication ... ok
test hostile::malformed_identity_foreign_room_and_future_controls_are_typed_rejections ... ok
test interruption::repeated_client_closes_release_reservations_without_affecting_other_principal ... ok
test hostile::shared_principal_burst_budget_closes_flood_without_blocking_other_player ... ok
test hostile::heartbeat_pings_at_fifteen_and_closes_dead_socket_at_thirty ... ok
test authenticated_hello_receives_only_authorized_projection ... ok
test hostile::handshake_rejects_forged_protocol_query_and_duplicate_headers ... ok
test bad_origin_expiry_oversize_and_backpressure_are_enforced ... ok
test hostile::hello_deadline_releases_socket_reservations ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.17s

   Doc-tests openholdem_backend

running 8 tests
test src\ws\commands.rs - ws::commands (line 3) - compile fail ... ok
test src\ws\settlement_port.rs - ws::settlement_port::SettlementRequest (line 9) - compile fail ... ok
test src\engine\ids.rs - engine::ids::CommandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::UserId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::HandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::PlayerId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::TurnId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::RoomId (line 19) - compile fail ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

END 2026-10-29T08:44:26Z EXIT=0
```

## task20d2-gate-run3-focused.log
Original SHA256=5D4A23A6B27BE434A1B0471532FAE61500DC32B785EE3F07E8091B83320B23D7
```text
START 2026-10-29T08:45:45Z rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib --test room_settings_wire
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:599
+ ... :CI='true'; rtk proxy cargo test --locked --manifest-path backend/Car ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `test` profile [unoptimized] target(s) in 0.41s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.17s

     Running tests\room_settings_wire.rs (backend/target\debug\deps\room_settings_wire-b7e50b219ced200c.exe)

running 10 tests
test authenticated_nonadmin_cannot_replace_settings ... ok
test numeric_visuals_are_correlated_without_mutation ... ok
test invalid_custom_template_is_correlated_without_mutation ... ok
test custom_wire_replacement_preserves_counts_and_fixed_bounds ... ok
test automatic_wire_replacement_publishes_exact_inventory_and_lobby ... ok
test foreign_incarnation_is_not_an_admission_capability ... ok
test second_seat_blocks_wire_settings_without_resetting_grants ... ok
test invalid_bounds_are_correlated_without_mutation ... ok
test malformed_wire_envelopes_keep_invalid_message ... ok
test http_created_room_accepts_numeric_wire_replacement ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s

END 2026-10-29T08:46:06Z EXIT=0
```

## task20d2-gate-run3-consumers.log
Original SHA256=677350202F6CC766D6A9E05FCCF8969C729970D81E047C02ABE224CE04DE63D1
```text
START 2026-10-29T08:46:37Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_wire_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:528
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.43s
     Running `backend/target\debug\examples\room_settings_wire_consumer.exe`
wire settings Numeric: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Automatic: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Custom: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidBounds: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NumericVisuals: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidTemplate: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings OtherSeat: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NonAdmin: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Foreign: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Malformed: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
END 2026-10-29T08:46:43Z EXIT=0
```
```text
START 2026-10-29T08:46:55Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_http_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:384
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.42s
     Running `backend/target\debug\examples\room_http_consumer.exe`
process 24192: real TCP create=200, forged-CSRF join=403, ID join=200; same unseated WS received empty snapshot+ack, live seats=1 then2; actor total=4000, repeated grant=false
END 2026-10-29T08:46:57Z EXIT=0
```
```text
START 2026-10-29T08:47:07Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_service_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:396
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.43s
     Running `backend/target\debug\examples\room_settings_service_consumer.exe`
cleanup: socket closed=true, server joined=true, room runtime joined=true, pending outcomes=Some(0), auth stopped/DB closed=true, auth rejects after shutdown=true; temporary fixture dropped
production RoomService: authenticated room WS and HTTP GET rooms agree; exact custom grant then numeric custom matching lease, fixed bounds/default admission/rejoin and denied edit verified; native mutation assertions retained with production wire composition
END 2026-10-29T08:47:09Z EXIT=0
```
```text
START 2026-10-29T08:47:17Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_admin_wire_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:390
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.45s
     Running `backend/target\debug\examples\room_admin_wire_consumer.exe`
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
END 2026-10-29T08:47:22Z EXIT=0
```
```text
START 2026-10-29T08:47:31Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_actor_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:394
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.44s
     Running `backend/target\debug\examples\room_settings_actor_consumer.exe`
cleanup: socket closed=true, server joined cancelled=true, actor joined cancelled=true, seat released=true, auth stopped and DB pool closed=true; temporary fixture dropped
public ActorHandle settings replacement: authenticated WS settings/grant/admin/phase and public lobby agree; denied edit unchanged; new admission, 15s deadline and 25/50 blind debits verified; wire UpdateSettings remains disabled
END 2026-10-29T08:47:33Z EXIT=0
```
```text
START 2026-10-29T08:47:41Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_native_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:405
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.43s
     Running `backend/target\debug\examples\room_settlement_failure_native_consumer.exe`
fixture-only native: explicit fail, identical retries, exact success once; no DB durability; cleanup complete
fixture-only native: pause before failure survives storage Resume; no DB durability; cleanup complete
fixture-only native: pause during failure survives storage Resume; no DB durability; cleanup complete
fixture-only native: prior result retained until second exact success; no DB durability; cleanup complete
fixture-only native: forbidden retry and pending controls mutation-free; no DB durability; cleanup complete
END 2026-10-29T08:47:46Z EXIT=0
```
```text
START 2026-10-29T08:47:54Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:398
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.44s
     Running `backend/target\debug\examples\room_settlement_failure_consumer.exe`
native control + authenticated WS observations: AfterCommit; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
native control + authenticated WS observations: BeforeFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
native control + authenticated WS observations: AfterFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
END 2026-10-29T08:47:57Z EXIT=0
```
```text
START 2026-10-29T08:48:05Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:385
+ ... :CI='true'; rtk proxy cargo run --locked --manifest-path backend/Carg ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.44s
     Running `backend/target\debug\examples\room_close_consumer.exe`
authenticated Close: subscribed=true; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated Close: subscribed=false; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated deferred Close: pending=false; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
authenticated deferred Close: pending=true; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context
two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned
authenticated two-principal deferred Close: A ACK before intent update; B legal wire Fold accepted from delivered N+1 context; exact fixture receipt only; both HandCompleted before RoomClosed at same committed revision; membership gone before terminal; all owned resources cleaned; no DB durability claim
END 2026-10-29T08:48:09Z EXIT=0
```

## task20d2-gate-run3-clippy.log
Original SHA256=2DDB0D7FB1950C14DF8C2588800ED34F1EE299EADB14AD4B9AFF4A6188E34B84
```text
START 2026-10-29T08:48:21Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:496
+ ... :CI='true'; rtk proxy cargo clippy --locked --manifest-path backend/C ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 2.40s
END 2026-10-29T08:48:24Z EXIT=0
```

## task20d2-gate-run3-fmt.log
Original SHA256=C1F2B5B87386B00ACCDE21C7BF9B1E40056DDD163C314E55D4545773FE70C95C
```text
START 2026-10-29T08:48:33Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:270
+ ... :CI='true'; rtk proxy cargo fmt --all --manifest-path backend/Cargo.t ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

END 2026-10-29T08:48:35Z EXIT=0
```

## task20d2-gate-run3-build.log
Original SHA256=4622A98C9D4BEC21714FBCC94D84463EF23843DF2A5CA025BACD587F2220EA43
```text
START 2026-10-29T08:48:43Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:272
+ ... :CI='true'; rtk proxy cargo build --locked --manifest-path backend/Ca ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.55s
END 2026-10-29T08:48:44Z EXIT=0
```

## task20d2-gate-run3-frontend-test.log
Original SHA256=0CCB9FBB620BDAA08C7F8757A59451628839777B930A24455162D509F612C0AE
```text
START 2026-10-29T08:49:00Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:432
+ ... :CI='true'; rtk proxy npm.cmd --prefix frontend run test 2>&1 | Tee-O ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 test
> vitest run


 RUN  v5.0.3 C:/Users/leovo/Desktop/Programmieren/HostedPoker/frontend

 ��� src/types/protocol-views.test.ts (26 tests) 34ms
 ��� src/types/protocol.test.ts (53 tests) 58ms
 ��� src/types/lobby.test.ts (31 tests) 47ms
 ��� src/types/lobby-isolation.test.ts (7 tests) 115ms
 ��� src/foundation.test.ts (6 tests) 5ms
 ��� src/utils/chip-config.test.ts (10 tests) 8ms
 ��� src/utils/chip-preview-engine.test.ts (17 tests) 21ms
 ��� src/utils/change.property.test.ts (2 tests) 39ms
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `dev` profile [unoptimized] target(s) in 5.52s
     Running `backend/target\debug\examples\export_chip_fixtures.exe --check`
    Blocking waiting for file lock on build directory
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `test` profile [unoptimized] target(s) in 6.16s
     Running tests\lobby_wire.rs (backend/target\debug\deps\lobby_wire-099107fb1b9c36e1.exe)
 ��� src/utils/chips.test.ts (86 tests) 8459ms
   ��� Rust parity and optimal change (46)
     ��� matches on-disk oracle bytes when regenerated from actual Rust APIs 6280ms
   ��� unsafe input and resource limits (40)
     ��� bounds retained DP backing storage when maximum-cap tables churn 1021ms
 ��� src/types/lobby-wire.test.ts (1 test) 8350ms
   ��� reconstructs exact Rust 128-room queue frames without intermediate publication 8349ms

 Test Files  10 passed (10)
      Tests  239 passed (239)
   Start at  09:49:03
   Duration  11.03s (tests 50%, import 46%, transform 3%, worker 1%)

END 2026-10-29T08:49:14Z EXIT=0
```

## task20d2-gate-run3-frontend-lint.log
Original SHA256=33DC4A63C3E9F42E6F9002A9CAD28A958C97EE6D21DF9CB3BD401AC14AAF91D7
```text
START 2026-10-29T08:49:26Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:280
+ ... :CI='true'; rtk proxy npm.cmd --prefix frontend run lint 2>&1 | Tee-O ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 lint
> biome check . ../e2e ../biome.json

Checked 42 files in 56ms. No fixes applied.
END 2026-10-29T08:49:27Z EXIT=0
```

## task20d2-gate-run3-frontend-typecheck.log
Original SHA256=6918B7C4B27E986E0B469C52B15D7DC37CD1ADC95BE28BB264DB78D6581F2AAC
```text
START 2026-10-29T08:49:38Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:285
+ ... :CI='true'; rtk proxy npm.cmd --prefix frontend run typecheck 2>&1 |  ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 typecheck
> tsc --noEmit && tsc --noEmit -p ../e2e/tsconfig.json

END 2026-10-29T08:49:40Z EXIT=0
```

## task20d2-gate-run3-frontend-build.log
Original SHA256=2FA3AD02EF7D13C3EC1872BC04E07ECB311484882B9F47A69472A49E57B348A9
```text
START 2026-10-29T08:49:50Z
rtk : [rtk] /!\ No hook installed ��� run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:281
+ ... :CI='true'; rtk proxy npm.cmd --prefix frontend run build 2>&1 | Tee- ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 build
> tsc --noEmit && vite build

[36mvite v8.3.4 [32mbuilding client environment for production...[36m[39m
transforming...
��� 110 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                  0.35 kB ��� gzip:  0.25 kB
dist/assets/index-h1tSWRZ9.js  283.19 kB ��� gzip: 87.20 kB

[32m��� built in 285ms[39m
END 2026-10-29T08:49:52Z EXIT=0
```

## task20d2-run2-docs.log
Original SHA256=EE209B00F329489F139500CF467AF6ADE091B75B3FB7CC9D4B8361DB4390DE62
```text
START 2026-10-29T00:27:12.0846350Z rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features --doc
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d2-run2-qa.ps1:8 Zeichen:5
+     & rtk proxy $exe @arguments 2>&1 | Tee-Object -FilePath $log -App ...
+     ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `test` profile [unoptimized] target(s) in 0.40s
   Doc-tests openholdem_backend

running 8 tests
test src\ws\settlement_port.rs - ws::settlement_port::SettlementRequest (line 9) - compile fail ... ok
test src\ws\commands.rs - ws::commands (line 3) - compile fail ... ok
test src\engine\ids.rs - engine::ids::TurnId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::RoomId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::UserId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::CommandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::HandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::PlayerId (line 19) - compile fail ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

END 2026-10-29T00:27:14.2142389Z EXIT=0
```

## task20d2-landing-G1-clippy.log
Original SHA256=7A086E736A8036642D204973E8CC734101E84485EFF777F94829BD821F87013E
```text
START 2026-10-29T09:03:43.3177132Z rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G1\backend\Cargo.toml --all-features --all-targets -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G1\backend)
    Finished `dev` profile [unoptimized] target(s) in 15.60s
END 2026-10-29T09:03:59.1898039Z exit=0
```

## task20d2-landing-G1-build.log
Original SHA256=8D35C6908B6A099CF39FF0E2A01A91BCCCFB30CFA1223562D96E16A5C2546C4B
```text
START 2026-10-29T09:03:59.1898039Z rtk proxy cargo build --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G1\backend\Cargo.toml --all-features --all-targets
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G1\backend)
    Finished `dev` profile [unoptimized] target(s) in 44.60s
END 2026-10-29T09:04:43.9642660Z exit=0
```

## task20d2-landing-G1-fmt.log
Original SHA256=0DD7560C03AE431365A5C368503C230BF6133F4B32C6C89F2F9AAB8F9AA3F652
```text
START 2026-10-29T09:04:43.9652664Z rtk proxy cargo fmt --all --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G1\backend\Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END 2026-10-29T09:04:45.0175467Z exit=0
```

## task20d2-landing-G1-tests.log
Original SHA256=AF695255E988EE471290D059C193ECE4410163145A95FFF52135644480791D38
```text
START 2026-10-29T09:04:45.0190510Z rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G1\backend\Cargo.toml --all-features --test chip_service --test room_settings_service --test lobby_api
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.46s
     Running tests\chip_service.rs (backend/target\debug\deps\chip_service-89fafa3c9bf1fd1c.exe)

running 1 test
test blocking_solver_keeps_runtime_responsive_and_retains_permit_on_cancellation ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.85s

     Running tests\lobby_api.rs (backend/target\debug\deps\lobby_api-c489794458355cff.exe)

running 17 tests
test discovery_fails_instead_of_copying_metadata_when_actor_inbox_is_full ... ok
test mutation_security::merged_common_uri_and_join_methods_have_typed_noncacheable_fallbacks ... ok
test discovery_returns_all_128_rooms_and_creation_rejects_the_129th ... ok
test mutation_policy::checked_settings_reject_invalid_values_without_publishing_rooms ... ok
test mutation_policy::invalid_buyin_and_unknown_selectors_never_grant_membership ... ok
test mutation_security::anonymous_bootstrap_revoked_and_expired_principals_cannot_create ... ok
test discovery_denies_missing_bootstrap_and_revoked_sessions ... ok
test actor::independent_rooms_follow_current_actor_occupancy_and_real_phases ... ok
test discovery_rejects_queries_and_duplicate_sensitive_headers ... ok
test mutation_security::mutations_reject_malformed_variant_path_and_bounded_body_inputs ... ok
test mutation_security::mutations_enforce_constant_time_csrf_origin_and_unambiguous_headers ... ok
test mutations::custom_and_numeric_creation_preserve_exact_checked_settings ... ok
test creation_discovery_and_live_counts_follow_actor_state ... ok
test mutation_policy::code_and_id_share_password_failure_budget ... ok
test protected_rooms_publish_exact_settings_but_no_credentials_or_game_payload ... ok
test unseated_registered_and_guest_principals_discover_an_empty_lobby ... ok
test code_join_does_not_bypass_password_or_capacity ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.95s

     Running tests\room_settings_service.rs (backend/target\debug\deps\room_settings_service-eae71d3a07be9cc0.exe)

running 5 tests
test automatic_update_reassigns_grant_without_charging_creation_quota ... ok
test worker::busy_worker_preflight_and_cancelled_preparation_leave_the_room_unchanged ... ok
test authority::foreign_non_admin_other_seat_and_stopped_requests_preserve_configuration ... ok
test modes::mode_transitions_replace_exact_grants_and_later_admission_policy ... ok
test lease::replaced_custom_lease_survives_eviction_and_rejections_then_plays_exactly ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.28s

END 2026-10-29T09:04:59.7849837Z exit=0
```

## task20d2-landing-G2-clippy.log
Original SHA256=72FA70541A0AB1F8DFD285C4288E939139A05F94345EE2F992138E393BA0BA12
```text
START 2026-10-29T09:06:02.8761016Z rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend\Cargo.toml --all-features --all-targets -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend)
    Finished `dev` profile [unoptimized] target(s) in 14.27s
END 2026-10-29T09:06:17.3903966Z exit=0
```

## task20d2-landing-G2-build.log
Original SHA256=8BD390116DBC2046CCD9A9DACAB12CC0F09E098ADDC4ABFDBE81745F144ECB40
```text
START 2026-10-29T09:06:17.3903966Z rtk proxy cargo build --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend\Cargo.toml --all-features --all-targets
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend)
    Finished `dev` profile [unoptimized] target(s) in 44.72s
END 2026-10-29T09:07:02.2754004Z exit=0
```

## task20d2-landing-G2-fmt.log
Original SHA256=17D09E04579199883D93C5E42F47F8233D794CE233313E32D92CB6F4E586E482
```text
START 2026-10-29T09:07:02.2774021Z rtk proxy cargo fmt --all --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend\Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END 2026-10-29T09:07:03.3139458Z exit=0
```

## task20d2-landing-G2-tests.log
Original SHA256=7D5005171149F89D88AF2FF67457F58396AF6A26A102C7FEC31287D61B2ECF71
```text
START 2026-10-29T09:07:03.3139458Z rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend\Cargo.toml --all-features --lib --test chip_service --test room_settings_service --test lobby_api --test room_admin_wire --test room_close --test room_settlement_failure --test room_settlement_failure_native
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.46s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.58s

     Running tests\chip_service.rs (backend/target\debug\deps\chip_service-89fafa3c9bf1fd1c.exe)

running 1 test
test blocking_solver_keeps_runtime_responsive_and_retains_permit_on_cancellation ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.77s

     Running tests\lobby_api.rs (backend/target\debug\deps\lobby_api-c489794458355cff.exe)

running 17 tests
test mutation_policy::invalid_buyin_and_unknown_selectors_never_grant_membership ... ok
test mutation_policy::checked_settings_reject_invalid_values_without_publishing_rooms ... ok
test discovery_rejects_queries_and_duplicate_sensitive_headers ... ok
test discovery_returns_all_128_rooms_and_creation_rejects_the_129th ... ok
test discovery_fails_instead_of_copying_metadata_when_actor_inbox_is_full ... ok
test mutation_security::merged_common_uri_and_join_methods_have_typed_noncacheable_fallbacks ... ok
test discovery_denies_missing_bootstrap_and_revoked_sessions ... ok
test actor::independent_rooms_follow_current_actor_occupancy_and_real_phases ... ok
test mutation_security::anonymous_bootstrap_revoked_and_expired_principals_cannot_create ... ok
test mutation_security::mutations_enforce_constant_time_csrf_origin_and_unambiguous_headers ... ok
test mutation_security::mutations_reject_malformed_variant_path_and_bounded_body_inputs ... ok
test mutations::custom_and_numeric_creation_preserve_exact_checked_settings ... ok
test creation_discovery_and_live_counts_follow_actor_state ... ok
test mutation_policy::code_and_id_share_password_failure_budget ... ok
test protected_rooms_publish_exact_settings_but_no_credentials_or_game_payload ... ok
test unseated_registered_and_guest_principals_discover_an_empty_lobby ... ok
test code_join_does_not_bypass_password_or_capacity ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.01s

     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok
test wire_retry_preserves_close_requested_after_failure ... ok
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok
test wire_retry_preserves_close_requested_before_failure ... ok
test subscribed_admin_receives_publication_before_control_ack ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.40s

     Running tests\room_close.rs (backend/target\debug\deps\room_close-feb7e7e658ef7417.exe)

running 5 tests
test active_wire_close_waits_for_exact_completion_before_terminal ... ok
test settling_wire_close_waits_for_exact_completion_before_terminal ... ok
test subscribed_close_preserves_terminal_and_releases_membership ... ok
test deferred_close_publishes_context_for_other_principals_legal_wire_action ... ok
test nonsubscribed_close_preserves_ack_without_implicit_subscription ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.97s

     Running tests\room_settings_service.rs (backend/target\debug\deps\room_settings_service-eae71d3a07be9cc0.exe)

running 5 tests
test automatic_update_reassigns_grant_without_charging_creation_quota ... ok
test authority::foreign_non_admin_other_seat_and_stopped_requests_preserve_configuration ... ok
test lease::replaced_custom_lease_survives_eviction_and_rejections_then_plays_exactly ... ok
test modes::mode_transitions_replace_exact_grants_and_later_admission_policy ... ok
test worker::busy_worker_preflight_and_cancelled_preparation_leave_the_room_unchanged ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.55s

     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s

     Running tests\room_settlement_failure_native.rs (backend/target\debug\deps\room_settlement_failure_native-cda6a3dc487b7465.exe)

running 5 tests
test pause_requested_before_failure_survives_storage_resume ... ok
test explicit_failure_retries_identical_outcome_until_exact_success ... ok
test pause_requested_during_failure_survives_storage_resume ... ok
test prior_committed_result_survives_second_hand_failure_and_retry ... ok
test unauthorized_retry_and_pending_controls_cannot_bypass_failure ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s

END 2026-10-29T09:07:42.9063584Z exit=0
```

## task20d2-landing-G3-clippy.log
Original SHA256=9C866BD5FE88326397FD394CBC6E2BAF8171C6AC770FD2BA7763DB4C39F8D892
```text
START 2026-10-29T09:08:24.7863538Z rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G3\backend\Cargo.toml --all-features --all-targets -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G3\backend)
    Finished `dev` profile [unoptimized] target(s) in 14.43s
END 2026-10-29T09:08:39.4683464Z exit=0
```

## task20d2-landing-G3-build.log
Original SHA256=A9B15DA19C715BDE402E3CB5927B23D69F08AE140A3033D88858EAF03356C7DF
```text
START 2026-10-29T09:08:39.4713490Z rtk proxy cargo build --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G3\backend\Cargo.toml --all-features --all-targets
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G3\backend)
    Finished `dev` profile [unoptimized] target(s) in 45.95s
END 2026-10-29T09:09:25.5957665Z exit=0
```

## task20d2-landing-G3-fmt.log
Original SHA256=B30218CC166E338E3236A99F8DECA0E159C33B30D18663EA70FFF5449AAA0E9F
```text
START 2026-10-29T09:09:25.5972931Z rtk proxy cargo fmt --all --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G3\backend\Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END 2026-10-29T09:09:26.7267171Z exit=0
```

## task20d2-landing-G3-tests.log
Original SHA256=0B6C33A314BFA497E0D2B16CD41E862ACB2742D97D229E360958C430E3E6F1AA
```text
START 2026-10-29T09:09:26.7287190Z rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G3\backend\Cargo.toml --all-features --lib --test room_settings_wire
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.46s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.75s

     Running tests\room_settings_wire.rs (backend/target\debug\deps\room_settings_wire-b7e50b219ced200c.exe)

running 10 tests
test automatic_wire_replacement_publishes_exact_inventory_and_lobby ... ok
test invalid_bounds_are_correlated_without_mutation ... ok
test numeric_visuals_are_correlated_without_mutation ... ok
test custom_wire_replacement_preserves_counts_and_fixed_bounds ... ok
test authenticated_nonadmin_cannot_replace_settings ... ok
test invalid_custom_template_is_correlated_without_mutation ... ok
test http_created_room_accepts_numeric_wire_replacement ... ok
test foreign_incarnation_is_not_an_admission_capability ... ok
test malformed_wire_envelopes_keep_invalid_message ... ok
test second_seat_blocks_wire_settings_without_resetting_grants ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.50s

END 2026-10-29T09:09:47.6817689Z exit=0
```

## task20d2-landing-G4-clippy.log
Original SHA256=32EAD6E3E16BA321C76CB895D03C315F2A62CAF56B7CF16AAB2C28BB0AC92E1B
```text
START 2026-10-29T09:10:24.6305658Z rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend\Cargo.toml --all-features --all-targets -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend)
    Finished `dev` profile [unoptimized] target(s) in 14.57s
END 2026-10-29T09:10:39.4462025Z exit=0
```

## task20d2-landing-G4-build.log
Original SHA256=F670C57546BD6254EB59365BF766341507D848CD0624726CB4ADF314108CD6DC
```text
START 2026-10-29T09:10:39.4467047Z rtk proxy cargo build --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend\Cargo.toml --all-features --all-targets
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend)
    Finished `dev` profile [unoptimized] target(s) in 46.03s
END 2026-10-29T09:11:25.6557983Z exit=0
```

## task20d2-landing-G4-fmt.log
Original SHA256=44789748365E192ADE12F52CAF938A0C64182EBEFF0760FAFC8B20A42F695283
```text
START 2026-10-29T09:11:25.6567988Z rtk proxy cargo fmt --all --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend\Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END 2026-10-29T09:11:26.7043126Z exit=0
```

## task20d2-landing-G4-tests.log
Original SHA256=2C5A33A95A50781063F0DC2CA56BFAD4826691706ED756CD7A204C3EE8EEC291
```text
START 2026-10-29T09:11:26.7068442Z rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend\Cargo.toml --all-features --lib --test room_settings_wire
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.41s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.68s

     Running tests\room_settings_wire.rs (backend/target\debug\deps\room_settings_wire-b7e50b219ced200c.exe)

running 10 tests
test malformed_wire_envelopes_keep_invalid_message ... ok
test numeric_visuals_are_correlated_without_mutation ... ok
test automatic_wire_replacement_publishes_exact_inventory_and_lobby ... ok
test invalid_bounds_are_correlated_without_mutation ... ok
test invalid_custom_template_is_correlated_without_mutation ... ok
test foreign_incarnation_is_not_an_admission_capability ... ok
test authenticated_nonadmin_cannot_replace_settings ... ok
test custom_wire_replacement_preserves_counts_and_fixed_bounds ... ok
test second_seat_blocks_wire_settings_without_resetting_grants ... ok
test http_created_room_accepts_numeric_wire_replacement ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

END 2026-10-29T09:11:47.4574541Z exit=0
```

## task20d2-landing-G5-clippy.log
Original SHA256=8986E06A7B83EE7BB0B561E1A74D80B55BCAE9FB80B14EEAEB0DD968E54A6BCB
```text
START 2026-10-29T09:12:24.8901552Z rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend\Cargo.toml --all-features --all-targets -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend)
    Finished `dev` profile [unoptimized] target(s) in 14.34s
END 2026-10-29T09:12:39.4933970Z exit=0
```

## task20d2-landing-G5-build.log
Original SHA256=01C3E52EC45DCC198C7A4C83B22307C8235D68A0C9FFED6D8D358F38D5B54C7E
```text
START 2026-10-29T09:12:39.4943981Z rtk proxy cargo build --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend\Cargo.toml --all-features --all-targets
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend)
    Finished `dev` profile [unoptimized] target(s) in 46.63s
END 2026-10-29T09:13:26.2903641Z exit=0
```

## task20d2-landing-G5-fmt.log
Original SHA256=7EFFF01B882851FC65857726D3EAC65482FD38BDDBB76978C432BC6B7DD8EDFB
```text
START 2026-10-29T09:13:26.2913650Z rtk proxy cargo fmt --all --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend\Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END 2026-10-29T09:13:27.3911736Z exit=0
```

## task20d2-landing-G5-tests.log
Original SHA256=EA05A72CA1ADF283940A7C9DA1797E8425E0AF7E3AD73BD536BB3D0F2335E0E0
```text
START 2026-10-29T09:13:27.3931758Z rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend\Cargo.toml --all-features --lib --test room_settings_wire
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.45s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.45s

     Running tests\room_settings_wire.rs (backend/target\debug\deps\room_settings_wire-b7e50b219ced200c.exe)

running 10 tests
test invalid_bounds_are_correlated_without_mutation ... ok
test invalid_custom_template_is_correlated_without_mutation ... ok
test malformed_wire_envelopes_keep_invalid_message ... ok
test custom_wire_replacement_preserves_counts_and_fixed_bounds ... ok
test numeric_visuals_are_correlated_without_mutation ... ok
test authenticated_nonadmin_cannot_replace_settings ... ok
test foreign_incarnation_is_not_an_admission_capability ... ok
test second_seat_blocks_wire_settings_without_resetting_grants ... ok
test http_created_room_accepts_numeric_wire_replacement ... ok
test automatic_wire_replacement_publishes_exact_inventory_and_lobby ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.42s

END 2026-10-29T09:13:48.0173216Z exit=0
```

## task20d2-landing-G2-room_http_consumer.log
Original SHA256=3643A42F32EA266AFE2003EF7A33507630DB3DD9760BACE519A7A551D4E9B7B3
```text
START 2026-10-29T09:07:42.9073597Z rtk proxy cargo run --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend\Cargo.toml --all-features --example room_http_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.42s
     Running `backend/target\debug\examples\room_http_consumer.exe`
process 39204: real TCP create=200, forged-CSRF join=403, ID join=200; same unseated WS received empty snapshot+ack, live seats=1 then2; actor total=4000, repeated grant=false
END 2026-10-29T09:07:44.4714600Z exit=0
```

## task20d2-landing-G2-room_settings_service_consumer.log
Original SHA256=09CD9E01310878E26E8E0038DEA54B318D6BB50F37DE5E3CAE01A98F6C95DBD1
```text
START 2026-10-29T09:07:44.4724608Z rtk proxy cargo run --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G2\backend\Cargo.toml --all-features --example room_settings_service_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.43s
     Running `backend/target\debug\examples\room_settings_service_consumer.exe`
cleanup: socket closed=true, server joined=true, room runtime joined=true, pending outcomes=Some(0), auth stopped/DB closed=true, auth rejects after shutdown=true; temporary fixture dropped
production RoomService: authenticated room WS and HTTP GET rooms agree; exact custom grant then numeric custom matching lease, fixed bounds/default admission/rejoin and denied edit verified; native mutation assertions retained with production wire composition
END 2026-10-29T09:07:46.4966550Z exit=0
```

## task20d2-landing-G4-consumer.log
Original SHA256=8D73DE2DFEE446722C38296F66165082DAAD0E4B279AD38C042A278EC395E465
```text
START 2026-10-29T09:11:47.4584549Z rtk proxy cargo run --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G4\backend\Cargo.toml --all-features --example room_settings_wire_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.41s
     Running `backend/target\debug\examples\room_settings_wire_consumer.exe`
wire settings Numeric: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Automatic: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Custom: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidBounds: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NumericVisuals: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidTemplate: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings OtherSeat: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NonAdmin: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Foreign: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Malformed: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
END 2026-10-29T09:11:53.2091333Z exit=0
```

## task20d2-landing-G5-consumer.log
Original SHA256=1C128ABA44D62A24DFB1D9DA9667AEA346E07D8056A1E6EB448C28FBAD5EDF9A
```text
START 2026-10-29T09:13:48.0183224Z rtk proxy cargo run --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d2-landing-20261029-090052\G5\backend\Cargo.toml --all-features --example room_settings_wire_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.45s
     Running `backend/target\debug\examples\room_settings_wire_consumer.exe`
wire settings Numeric: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Automatic: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Custom: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidBounds: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NumericVisuals: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidTemplate: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings OtherSeat: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NonAdmin: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Foreign: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Malformed: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
END 2026-10-29T09:13:53.8150873Z exit=0
```

## task20d2-landing-final-focused.log
Original SHA256=95C5A5BF3E260FE14854C41F12B954160B34EE28E502F293C7D4C5113A9FA255
```text
START 2026-10-29T09:14:02.3542523Z rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features --lib --test room_settings_wire --test room_admin_wire --test room_close --test room_settlement_failure --test room_settlement_failure_native
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.44s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 127 tests
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::cancellation_wakes_gate_when_proceed_already_fills_capacity ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::runtime_cancellation_wakes_gate_while_actor_control_is_retained ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::actor_tests::wire_settings_tests::active_close_rejects_original_id_before_terminal_without_preparation ... ok
test ws::actor_tests::wire_settings_tests::actor_destruction_fail_closes_armed_pending_reply ... ok
test ws::actor_tests::wire_settings_tests::borrowed_receiver_survives_losing_selection_and_consumes_exact_completion ... ok
test ws::actor_tests::wire_settings_tests::current_admin_authorization_precedes_stale_preparation_failure ... ok
test ws::actor_tests::wire_settings_tests::lost_sender_is_one_correlated_internal_at_current_revision ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::expired_pending_session_cannot_apply_or_drain_a_prepared_result ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::final_factory_failure_rejects_once_without_partial_grant_swap ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::first_hand_guard_wins_over_prepared_failure_after_begin ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::stale_result_and_fatal_cleanup_never_touch_different_active_binding ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate ... ok
test ws::actor_tests::wire_settings_tests::ownership_tests::unrelated_settlement_completion_preserves_the_registered_settings_receiver ... ok
test ws::actor_tests::wire_settings_tests::queued_begin_is_drained_without_proceed_before_close_terminal ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_wire_tests::admitted_disconnected_command_remains_logical_work ... ok
test ws::runtime::settings_wire_tests::deferred_close_rejects_at_current_revision_without_predicting_terminal_revision ... ok
test ws::runtime::settings_wire_tests::global_128_job_saturation_is_failfast_without_worker_admission ... ok
test ws::runtime::settings_wire_tests::held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result ... ok
test ws::runtime::settings_wire_tests::held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget ... ok
test ws::runtime::settings_wire_tests::join_overtakes_preparation_and_final_recheck_preserves_both_grants ... ok
test ws::runtime::settings_wire_tests::nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients ... ok
test ws::runtime::settings_wire_tests::production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job ... ok
test ws::runtime::settings_wire_tests::queued_production_registration_is_rejected_before_terminal_without_starting_worker ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::runtime::settings_wire_tests::revoked_session_before_final_completion_never_mutates_or_delivers_protected_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_held_solver_without_pinning_state ... ok
test ws::runtime::settings_wire_tests::runtime_drop_joins_worker_after_candidate_send ... ok
test ws::runtime::settings_wire_tests::runtime_drop_wakes_and_joins_before_start_gate ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_after_send_before_actor_completion ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_before_gate_without_late_application ... ok
test ws::runtime::settings_wire_tests::runtime_shutdown_joins_held_solver ... ok
test ws::runtime::settings_wire_tests::typed_worker_failure_is_correlated_invalid_settings ... ok
test ws::runtime::settings_wire_tests::worker_panic_is_correlated_internal_and_joined ... ok
test ws::runtime::settings_wire_tests::worker_sender_loss_is_correlated_internal ... ok
test ws::runtime::settings_wire_tests::worker_start_failure_is_correlated_internal ... ok

test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.66s

     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
test wire_retry_preserves_close_requested_after_failure ... ok
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
test subscribed_admin_receives_publication_before_control_ack ... ok
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok
test wire_retry_preserves_close_requested_before_failure ... ok
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

     Running tests\room_close.rs (backend/target\debug\deps\room_close-feb7e7e658ef7417.exe)

running 5 tests
test settling_wire_close_waits_for_exact_completion_before_terminal ... ok
test deferred_close_publishes_context_for_other_principals_legal_wire_action ... ok
test active_wire_close_waits_for_exact_completion_before_terminal ... ok
test nonsubscribed_close_preserves_ack_without_implicit_subscription ... ok
test subscribed_close_preserves_terminal_and_releases_membership ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s

     Running tests\room_settings_wire.rs (backend/target\debug\deps\room_settings_wire-b7e50b219ced200c.exe)

running 10 tests
test invalid_bounds_are_correlated_without_mutation ... ok
test malformed_wire_envelopes_keep_invalid_message ... ok
test foreign_incarnation_is_not_an_admission_capability ... ok
test custom_wire_replacement_preserves_counts_and_fixed_bounds ... ok
test automatic_wire_replacement_publishes_exact_inventory_and_lobby ... ok
test invalid_custom_template_is_correlated_without_mutation ... ok
test second_seat_blocks_wire_settings_without_resetting_grants ... ok
test http_created_room_accepts_numeric_wire_replacement ... ok
test authenticated_nonadmin_cannot_replace_settings ... ok
test numeric_visuals_are_correlated_without_mutation ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

     Running tests\room_settlement_failure_native.rs (backend/target\debug\deps\room_settlement_failure_native-cda6a3dc487b7465.exe)

running 5 tests
test pause_requested_before_failure_survives_storage_resume ... ok
test explicit_failure_retries_identical_outcome_until_exact_success ... ok
test unauthorized_retry_and_pending_controls_cannot_bypass_failure ... ok
test pause_requested_during_failure_survives_storage_resume ... ok
test prior_committed_result_survives_second_hand_failure_and_retry ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.37s

END 2026-10-29T09:14:28.4099147Z exit=0
```

## task20d2-landing-final-docs.log
Original SHA256=FB43150418978105126843481B6D76D79EE3AC38548C2AEE23A8FE7DAB877A78
```text
START 2026-10-29T09:14:28.4119168Z rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features --doc
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `test` profile [unoptimized] target(s) in 0.45s
   Doc-tests openholdem_backend

running 8 tests
test src\ws\commands.rs - ws::commands (line 3) - compile fail ... ok
test src\engine\ids.rs - engine::ids::PlayerId (line 19) - compile fail ... ok
test src\ws\settlement_port.rs - ws::settlement_port::SettlementRequest (line 9) - compile fail ... ok
test src\engine\ids.rs - engine::ids::CommandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::UserId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::HandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::RoomId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::TurnId (line 19) - compile fail ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s

END 2026-10-29T09:14:30.6504180Z exit=0
```

## task20d2-landing-final-clippy.log
Original SHA256=33B37B37EDC943E5C1ED0C97034D6AD37838C77931E57B5168201424CFA7AD38
```text
START 2026-10-29T09:14:30.6526314Z rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.60s
END 2026-10-29T09:14:31.4677166Z exit=0
```

## task20d2-landing-final-fmt.log
Original SHA256=F64D72FC29E93E5E4A249405FC6CAF8E1FF1F12144076F6D5EE25A7D2D5D42ED
```text
START 2026-10-29T09:14:31.4687174Z rtk proxy cargo fmt --all --manifest-path backend/Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END 2026-10-29T09:14:32.5318268Z exit=0
```

## task20d2-landing-final-build.log
Original SHA256=F19E053CC50F9BBE9D810195536041C0CA2798F278CF9E021B470263C1F5C698
```text
START 2026-10-29T09:14:32.5333535Z rtk proxy cargo build --locked --manifest-path backend/Cargo.toml --all-targets --all-features
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.53s
END 2026-10-29T09:14:33.2659195Z exit=0
```

## task20d2-landing-final-consumer.log
Original SHA256=47D7A2419F72083A50F34C2EC6967CFBE7040C8DC0BDDBE0F2F1FC56674B7ACE
```text
START 2026-10-29T09:14:33.2694364Z rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --all-features --example room_settings_wire_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.37s
     Running `backend/target\debug\examples\room_settings_wire_consumer.exe`
wire settings Numeric: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Automatic: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Custom: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidBounds: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NumericVisuals: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings InvalidTemplate: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings OtherSeat: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings NonAdmin: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Foreign: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
wire settings Malformed: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim
END 2026-10-29T09:14:38.4438076Z exit=0
```

## Committed Prefix Identities And Exact-Path Receipts
Original: task20d2-landing-commits.log SHA256=9DF34D18962FCBC2B488E022241D774ADE2BA844DA9E801733852623A0BA0F28
```text
G1 c1efd0c68f65ad95675060e1bbb8975238422c2c refactor(chips): share owned solver work with native preparation
backend/src/chip_service.rs
COMMITTED UTC=2026-10-29T09:03:25.6539863Z
G2 4f095da537e99c89a4c35e3de4b7ba60169a3b60 feat(ws): apply authenticated settings with owned bounded preparation
backend/examples/room_http_consumer.rs
backend/examples/room_settings_service_consumer.rs
backend/src/api/room_mutations/input.rs
backend/src/ws/actor.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_drain.rs
backend/src/ws/actor_state.rs
backend/src/ws/actor_tests.rs
backend/src/ws/actor_wire_settings.rs
backend/src/ws/actor_wire_settings_tests.rs
backend/src/ws/codec.rs
backend/src/ws/commands.rs
backend/src/ws/connection.rs
backend/src/ws/delivery.rs
backend/src/ws/handler.rs
backend/src/ws/mailbox_wire_settings.rs
backend/src/ws/mod.rs
backend/src/ws/runtime.rs
backend/src/ws/runtime/ownership.rs
backend/src/ws/runtime/settings_jobs.rs
backend/src/ws/runtime/settings_jobs_tests.rs
backend/src/ws/runtime/settings_lookup.rs
backend/src/ws/runtime/settings_test_probe.rs
backend/src/ws/runtime/settings_wire_fixture.rs
backend/src/ws/runtime/settings_wire_lifetime.rs
backend/src/ws/runtime/settings_wire_races.rs
backend/src/ws/runtime/settings_wire_tests.rs
backend/src/ws/runtime/settings_work.rs
backend/src/ws/runtime/shutdown.rs
backend/src/ws/settings_input.rs
backend/src/ws/wire_settings.rs
backend/src/ws/wire_settings_tests.rs
backend/tests/support/http_server.rs
COMMITTED UTC=2026-10-29T09:05:48.3821311Z
G3 4a95992bcc8e4bdae7d027b3fff2e90cc25b98d1 test(ws): prove authenticated settings updates through real sockets
backend/tests/room_settings_wire.rs
backend/tests/settings_wire/fixture.rs
backend/tests/settings_wire/mod.rs
backend/tests/settings_wire/modes.rs
backend/tests/settings_wire/rejections.rs
COMMITTED UTC=2026-10-29T09:08:06.4740880Z
G4 d30beef03b59f5491c7ddb4c572b5daee53d361e test(ws): add authenticated settings update consumer
backend/examples/room_settings_wire_consumer.rs
COMMITTED UTC=2026-10-29T09:10:10.5350685Z
G5 5370bacc77f9d31d09c203bbf9119262e1ee4c18 docs(protocol): describe production wire settings lifecycle
backend/src/protocol/README.md
COMMITTED UTC=2026-10-29T09:12:10.7805756Z
```
Original: task20d2-landing-prefixes.log SHA256=2469863F3F3421AA81C23E5E8C13C6F63D53C30548E737171E05022281324C7D
```text
PREFIX PASS G1 HEAD=c1efd0c68f65ad95675060e1bbb8975238422c2c inventory=478 future NEW absent=22 UTC=2026-10-29T09:04:59.7869861Z
PREFIX PASS G2 HEAD=4f095da537e99c89a4c35e3de4b7ba60169a3b60 inventory=494 future NEW absent=6 UTC=2026-10-29T09:07:46.4986560Z
PREFIX PASS G3 HEAD=4a95992bcc8e4bdae7d027b3fff2e90cc25b98d1 inventory=499 future NEW absent=1 UTC=2026-10-29T09:09:47.6827696Z
PREFIX PASS G4 HEAD=d30beef03b59f5491c7ddb4c572b5daee53d361e inventory=500 future NEW absent=0 UTC=2026-10-29T09:11:53.2101339Z
PREFIX PASS G5 HEAD=5370bacc77f9d31d09c203bbf9119262e1ee4c18 inventory=500 future NEW absent=0 UTC=2026-10-29T09:13:53.8170887Z
```
- Original task20d2-landing-G1-inventory.csv SHA256=466A5F60D7C146B03022248EF8E5422C2A002C5E9E5461EFF8524047784DB931
- Original task20d2-landing-G1-metadata.log SHA256=686182FEA6261FBA2C14DFABEC74875A82A0D9C755ADFF6135BFF9A0F0D8B144
- Original task20d2-landing-G2-inventory.csv SHA256=29BE4B42FA711A23F19A8E751E267D79A70438FFDBCE8817F88FF71C6444FD9D
- Original task20d2-landing-G2-metadata.log SHA256=3AEA40FD06A04010E7882B430804F27EEF7D6438D626245191CFAA42F2E5A6CC
- Original task20d2-landing-G3-inventory.csv SHA256=55D24E8A4484BA7347BCC7806439A05851E74F26336D2138F9505F4A4D2944B1
- Original task20d2-landing-G3-metadata.log SHA256=6DB4042B3975B6C5793D53ED609E6576B49F0D2BFBE09A99C3A82E1592263030
- Original task20d2-landing-G4-inventory.csv SHA256=2B7BEA79B50CBA4F31437261A1375C92DFCA3035B53005DEC3852E316A0865B9
- Original task20d2-landing-G4-metadata.log SHA256=3932E08E46913729DAA0D08B13F7DC32B79BECBE2889D227F9043C4D3B125C56
- Original task20d2-landing-G5-inventory.csv SHA256=A9440A8AC7CD4CD8586146A679ED3F39487D8129AA136BD2816103DE0516E39D
- Original task20d2-landing-G5-metadata.log SHA256=D0D18BF0BFC8B123922277E36C3BEE89AC774C4CAF22BCABA2A98BFE2DBEA374

Each export inventory was compared with complete git ls-tree HEAD paths before Cargo. Inventory counts478/494/499/500/500; absent future NEW22/6/1/0/0. All metadata target_directory values were C:/Users/leovo/Desktop/Programmieren/HostedPoker/backend/target before any compilation. No cache/target/config/RUSTFLAGS override was used. Every staged full diff was read, exact group names and normalized whole-file blobs matched, whitespace and added-line credential scans passed; all owning NEW rows passed exact ls-files --error-unmatch, followed by all22 at final audit. Product/base aggregate exactly41; approved hashes41/nonowned379/config/locks preserved; final product delta and index empty. Foreign metadata intentionally remains dirty.

## Evidence Staging Observation And Cleanup

The eight-path evidence diff-check reports one trailing space in existing task20d2-gate-run3.md:31 (the historical incorrect parse immediately corrected at line32). The mandatory byte-preservation instruction takes precedence over cosmetic cleanup: the approval artifact is not rewritten and this finding is not represented as a passing whitespace check. All five product staged whitespace checks passed. The new combined record trims presentation-only trailing log whitespace; original raw logs remain untouched with hashes above.

Cleanup executed after all Cargo commands joined: relevant Cargo/Rust/product-consumer processes0, operation markers0; only owned temporary export/script root C:/Users/leovo/AppData/Local/Temp/opencode/task20d2-landing-20261029-090052 removed. Cargo RELEASED actual UTC 2026-10-29T09:16:39.7711141Z. One nested PowerShell cleanup probe failed parsing before execution, then encoded retry succeeded. No product prefix command failed. No temporary assets remain; raw evidence logs/inventories remain deliberately untracked outside the evidence allowlist.
