# Graph Report - EYRAX  (2026-12-11)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2648 nodes · 5814 edges · 146 communities (85 shown, 61 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 231 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- EyraxWindow
- Vault
- envelope.rs
- lib.rs
- Error
- local_vault.rs
- EyraxWindow.cs
- eyrax-demo.rs
- eyrax-vault
- eyrax-vault
- Error
- Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11
- Microsoft.Extensions.Configuration@10.0.11
- Microsoft.IdentityModel.JsonWebTokens
- Microsoft.IdentityModel.Tokens
- concurrency.test.mjs
- api/packages.lock.json
- Microsoft.AspNetCore.Authentication.JwtBearer
- Microsoft.Extensions.Configuration.Abstractions@10.0.11
- Microsoft.IdentityModel.Logging
- net10.0
- Microsoft.AspNetCore.Mvc.Testing
- Microsoft.IdentityModel.JsonWebTokens
- Eyrax.Sync.csproj
- dependencies
- System.IdentityModel.Tokens.Jwt
- net10.0
- dependencies
- Npgsql
- Microsoft.Extensions.DependencyInjection
- Microsoft.Extensions.Logging.Abstractions
- Npgsql
- Microsoft.AspNetCore.TestHost
- Microsoft.Bcl.Cryptography
- Microsoft.Extensions.Configuration.FileExtensions
- Microsoft.Extensions.Configuration.Json
- Microsoft.Extensions.Configuration.UserSecrets
- Microsoft.Extensions.DependencyModel
- Microsoft.Extensions.FileSystemGlobbing
- Microsoft.Extensions.Hosting.Abstractions
- Microsoft.Extensions.Hosting
- Microsoft.Extensions.Logging.Configuration
- Microsoft.Extensions.Logging.Console
- Microsoft.Extensions.Logging
- Microsoft.Extensions.Logging.EventLog
- Microsoft.Extensions.Options.ConfigurationExtensions
- Microsoft.Extensions.Primitives
- Microsoft.IdentityModel.Abstractions
- System.Diagnostics.EventLog
- desktop-test.ps1
- Npgsql
- Microsoft.AspNetCore.TestHost
- Microsoft.Bcl.Cryptography
- test-portable-recovery.ps1
- tauri/build-windows.ps1
- test-api.ps1
- test-add-login-dialog.ps1
- test-packaged-tls.ps1
- test-portable-recovery.ps1
- tauri/build-windows.ps1
- test-api.ps1
- test-api.ps1
- prepare-host.ps1
- test-api.ps1
- System.IdentityModel.Tokens.Jwt
- eyrax-desktop-session
- build.rs
- desktop-test.ps1
- desktop/build-windows.ps1
- prepare-host.ps1
- test-api.ps1
- build.rs
- test_prepare_host.ps1
- desktop-test.ps1
- desktop/build-windows.ps1
- test-add-login-dialog.ps1
- test-packaged-tls.ps1
- dependencies
- Period
- System.IdentityModel.Tokens.Jwt
- mobile.rs
- eyrax-desktop-session
- OperationContext
- forms.mjs
- build.rs
- bindgen.rs
- manage-host.ps1
- test_manage_host.ps1
- test_prepare_host.ps1
- desktop-test.ps1
- generate-bindings.ps1
- desktop/build-windows.ps1
- test-add-login-dialog.ps1
- test-packaged-tls.ps1
- test-portable-recovery.ps1
- tauri/build-windows.ps1
- MobileSummary
- test-api.ps1
- manage-host.ps1
- test_manage_host.ps1
- test_prepare_host.ps1

## God Nodes (most connected - your core abstractions)
1. `UniffiLib` - 93 edges
2. `Vault` - 91 edges
3. `EyraxWindow` - 80 edges
4. `UniffiRustCallStatus` - 77 edges
5. `Session` - 77 edges
6. `DesktopAction` - 60 edges
7. `MainActivity` - 54 edges
8. `Result` - 54 edges
9. `RustBuffer` - 53 edges
10. `Result` - 53 edges

## Surprising Connections (you probably didn't know these)
- `owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls()` --calls--> `read_frame()`  [INFERRED]
  apps/tauri/src-tauri/src/tests.rs → crates/desktop-session/src/native_messaging.rs
- `owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls()` --calls--> `write_frame()`  [INFERRED]
  apps/tauri/src-tauri/src/tests.rs → crates/desktop-session/src/native_messaging.rs
- `write_verified_file()` --calls--> `verify()`  [INFERRED]
  crates/vault/src/lib.rs → apps/tauri/src-tauri/src/signed_updates/tests.rs
- `Reply` --references--> `DownloadReport`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/sync.rs
- `Reply` --references--> `Comparison`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/comparison.rs

## Import Cycles
- 2-file cycle: `apps/tauri/src-tauri/src/signed_updates.rs -> apps/tauri/src-tauri/src/signed_updates/download.rs -> apps/tauri/src-tauri/src/signed_updates.rs`
- 2-file cycle: `crates/desktop-session/src/lib.rs -> crates/desktop-session/src/sync.rs -> crates/desktop-session/src/lib.rs`
- 2-file cycle: `crates/desktop-session/src/comparison.rs -> crates/desktop-session/src/lib.rs -> crates/desktop-session/src/comparison.rs`

## Communities (146 total, 61 thin omitted)

### Community 1 - "Vault"
Cohesion: 0.06
Nodes (8): EncryptedDocuments, MainActivity, Runnable, State, EntryBrowser, TotpCountdown, EntryBrowserTest, TotpCountdownTest

### Community 2 - "envelope.rs"
Cohesion: 0.06
Nodes (8): LocalVaultFlowTest, ViewAction, TypeSafeMatcher, ViewAction, ViewAction, ViewAction, OnItemSelectedListener, TextWatcher

### Community 3 - "lib.rs"
Cohesion: 0.05
Nodes (4): ByReference, RustBuffer, UniffiLib, UniffiRustCallStatus

### Community 4 - "Error"
Cohesion: 0.07
Nodes (37): SessionError, AlreadyOpen, BrowserPairing, BrowserPairingConfirmation, ConfirmationRequired, ExistingSyncKey, Import, InvalidTotpUri (+29 more)

### Community 5 - "local_vault.rs"
Cohesion: 0.09
Nodes (4): Credential, AuditRow, Result, Session

### Community 6 - "EyraxWindow.cs"
Cohesion: 0.08
Nodes (23): connect(), download_message(), download_message_distinguishes_completion_from_pending_revisions(), main(), parse_id(), read_key(), read_line(), run() (+15 more)

### Community 7 - "eyrax-demo.rs"
Cohesion: 0.06
Nodes (41): MASTER, ORIGINAL, RECOVERY, main(), main(), decode_uri_component(), Export, from_file() (+33 more)

### Community 8 - "eyrax-vault"
Cohesion: 0.04
Nodes (55): DesktopAction, AcknowledgePrivacy, Activity, Add, ApplyResolution, ApproveBrowserRequest, Audit, AuditExposure (+47 more)

### Community 9 - "eyrax-vault"
Cohesion: 0.07
Nodes (10): Dialog, CLOSED_BY_PLATFORM, DISMISSED_BEFORE_RECREATE, DISMISSED_ON_DESTROY, DISMISSED_ON_PAUSE, NONE, FocusProbeTest, ActivityLifecycleCallbacks (+2 more)

### Community 10 - "Error"
Cohesion: 0.04
Nodes (50): Microsoft.Extensions.DependencyInjection.Abstractions, Microsoft.Extensions.Logging, Microsoft.Extensions.Logging.Configuration, Microsoft.Extensions.Options, System.Diagnostics.EventLog, Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11, Microsoft.Extensions.Logging@10.0.11, Microsoft.Extensions.Logging.Configuration@10.0.11 (+42 more)

### Community 11 - "Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11"
Cohesion: 0.12
Nodes (3): oversized_password_change_preserves_revision_password_and_history(), Result, Vault

### Community 12 - "Microsoft.Extensions.Configuration@10.0.11"
Cohesion: 0.04
Nodes (47): net10.0, type, contentHash, resolved, type, contentHash, resolved, type (+39 more)

### Community 13 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.19
Nodes (3): FfiConverterTypeMobileVault, MobileVault, uniffiRustCallWithError()

### Community 14 - "Microsoft.IdentityModel.Tokens"
Cohesion: 0.06
Nodes (19): NoHandle, UniffiCallbackInterfaceClone, UniffiCallbackInterfaceFree, UniffiForeignFutureCompleteF32, UniffiForeignFutureCompleteF64, UniffiForeignFutureCompleteI16, UniffiForeignFutureCompleteI32, UniffiForeignFutureCompleteI64 (+11 more)

### Community 15 - "concurrency.test.mjs"
Cohesion: 0.06
Nodes (5): Eyrax.Sync, ApiAssembly, ShareRead, ShareRequest, Push

### Community 16 - "api/packages.lock.json"
Cohesion: 0.11
Nodes (24): authenticated_client(), conflict_copy_requires_a_checkpoint_before_network_or_package_access(), device_access_requires_valid_input_and_explicit_revocation_confirmation(), device_management_uses_tls_and_accepts_only_expected_statuses(), DeviceAccess, DownloadReport, downloads_authenticated_snapshot_over_tls_and_preserves_state_on_error(), ID (+16 more)

### Community 17 - "Microsoft.AspNetCore.Authentication.JwtBearer"
Cohesion: 0.13
Nodes (13): FfiConverterRustBuffer, FfiConverterSequenceString, FfiConverterSequenceTypeMobileEntry, FfiConverterSequenceTypeMobileTrashEntry, FfiConverterSequenceULong, FfiConverterTypeMobileEntry, FfiConverterTypeMobileSummary, FfiConverterTypeMobileTotpUriReview (+5 more)

### Community 18 - "Microsoft.Extensions.Configuration.Abstractions@10.0.11"
Cohesion: 0.10
Nodes (3): IntegrityCheckingUniffiLib, uniffiCheckApiChecksums(), uniffiCheckContractApiVersion()

### Community 19 - "Microsoft.IdentityModel.Logging"
Cohesion: 0.09
Nodes (25): ApiOperation, ApiPage, ApiPush, DownloadedOperation, generate_key(), MAX_ENCODED_ENVELOPE, MAX_REVISION, NONCE_SIZE (+17 more)

### Community 20 - "net10.0"
Cohesion: 0.11
Nodes (16): CHANNEL_URL, cancelable(), client_builder(), DownloadedRelease, GitLabChannel, test_channel(), test_client_builder(), MAX_ARTIFACT (+8 more)

### Community 21 - "Microsoft.AspNetCore.Mvc.Testing"
Cohesion: 0.09
Nodes (17): browser_pairing_requires_local_owner_and_lock_revokes_listener(), comparison_rejects_frontend_paths_and_missing_checkpoint_without_mutation(), conflict_copy_requires_checkpoint_and_rejects_frontend_destination(), creation_publishes_and_reopens_a_new_encrypted_file_without_overwriting(), device_revocation_requires_confirmation_and_cannot_accept_owner_override(), import_rejects_frontend_paths_and_dirty_session_before_selectors(), ipc_audit_returns_only_findings_and_preserves_revision(), ipc_edits_moves_and_restores_without_exposing_secrets_in_lists() (+9 more)

### Community 22 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.06
Nodes (34): dependencies, Microsoft.IdentityModel.Abstractions@8.19.2, net10.0, Microsoft.IdentityModel.Abstractions, contentHash, requested, resolved, type (+26 more)

### Community 23 - "Eyrax.Sync.csproj"
Cohesion: 0.09
Nodes (6): PUBLIC_TEST_MASTER, DEMO_MASTER, DEMO_MASTER, DEMO_MASTER, main(), read_phrase()

### Community 24 - "dependencies"
Cohesion: 0.07
Nodes (33): Microsoft.Extensions.Configuration, Microsoft.Extensions.Configuration.Abstractions, Microsoft.Extensions.Configuration.Binder, Microsoft.Extensions.Options.ConfigurationExtensions, Microsoft.Extensions.Configuration@10.0.11, Microsoft.Extensions.Configuration.Abstractions@10.0.11, Microsoft.Extensions.Configuration.Binder@10.0.11, Microsoft.Extensions.Options.ConfigurationExtensions@10.0.11 (+25 more)

### Community 25 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.09
Nodes (32): Microsoft.Extensions.Configuration.CommandLine, Microsoft.Extensions.Configuration.EnvironmentVariables, Microsoft.Extensions.Configuration.FileExtensions, Microsoft.Extensions.Configuration.Json, Microsoft.Extensions.Configuration.UserSecrets, Microsoft.Extensions.Diagnostics, Microsoft.Extensions.FileProviders.Abstractions, Microsoft.Extensions.FileProviders.Physical (+24 more)

### Community 26 - "net10.0"
Cohesion: 0.10
Nodes (18): main(), read_limited(), write_new_file(), Pending, authenticated_envelope(), open(), PURPOSE, read() (+10 more)

### Community 27 - "dependencies"
Cohesion: 0.10
Nodes (8): DeliveryDispatcher, DiagnosticBridge, dispatcher_can_drop_its_bridge_on_worker_without_joining_itself(), invalid(), LocalServer, Package, serve_browser_request(), valid_id()

### Community 28 - "Npgsql"
Cohesion: 0.08
Nodes (12): MASTER, NEW_MASTER, RECOVERY, history_is_bounded_and_a_retired_entry_cannot_be_selected(), invalid_history_and_replacements_cannot_mutate_or_replace_a_pending_proposal(), replacement_and_history_are_proposals_until_confirmed_and_survive_recovery(), setup(), invalid_totp_and_pending_changes_never_mutate_the_vault_or_expose_a_seed() (+4 more)

### Community 30 - "Microsoft.Extensions.Logging.Abstractions"
Cohesion: 0.11
Nodes (16): random(), Item, AuditFinding, Entry, flags_short_and_duplicate_passwords_without_modifying_vault(), GeneratorPolicy, LegacyPayload, MAX_ENTRIES (+8 more)

### Community 31 - "Npgsql"
Cohesion: 0.07
Nodes (31): Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, Microsoft.IdentityModel.JsonWebTokens, Microsoft.IdentityModel.Tokens, contentHash, dependencies, resolved, type (+23 more)

### Community 32 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.15
Nodes (14): UniffiByValue, UniffiForeignFutureDroppedCallbackStruct, UniffiForeignFutureResultF32, UniffiForeignFutureResultF64, UniffiForeignFutureResultI16, UniffiForeignFutureResultI32, UniffiForeignFutureResultI64, UniffiForeignFutureResultI8 (+6 more)

### Community 33 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.07
Nodes (27): Reply, Accessed, Audit, BackedUp, BrowserApproved, BrowserRequest, BrowserRequestCancelled, Cancelled (+19 more)

### Community 34 - "Microsoft.Extensions.Configuration.FileExtensions"
Cohesion: 0.14
Nodes (19): audit(), call(), clearBrowserOwnerReview(), clearBrowserRequest(), clearSecret(), clearTotpCode(), comparisonSide(), fetchTotp() (+11 more)

### Community 35 - "Microsoft.Extensions.Configuration.Json"
Cohesion: 0.09
Nodes (14): assert, fs, path, scope, { test }, vm, assert, block (+6 more)

### Community 36 - "Microsoft.Extensions.Configuration.UserSecrets"
Cohesion: 0.14
Nodes (16): Request, BridgeStatus, CancelFill, FetchFill, PrepareFill, Status, Inbox, OwnerReview (+8 more)

### Community 37 - "Microsoft.Extensions.DependencyModel"
Cohesion: 0.08
Nodes (3): MASTER, REFERENCES, MASTER

### Community 38 - "Microsoft.Extensions.FileSystemGlobbing"
Cohesion: 0.17
Nodes (19): cancelFillRequest(), checkedPage(), diagnosticStatus(), discardWireCredential(), exactKeys(), fetchFillRequest(), metadataRequest(), pairedDiagnosticStatus() (+11 more)

### Community 39 - "Microsoft.Extensions.Hosting.Abstractions"
Cohesion: 0.08
Nodes (24): Microsoft.Extensions.FileSystemGlobbing, Microsoft.Extensions.Primitives, Microsoft.Extensions.FileSystemGlobbing@10.0.11, Microsoft.Extensions.Primitives@10.0.11, contentHash, dependencies, resolved, type (+16 more)

### Community 40 - "Microsoft.Extensions.Hosting"
Cohesion: 0.13
Nodes (14): create_and_reopen(), BrowserRequestReview, EntrySummary, ProtectedSession, Summary, TrashSummary, TotpUriReview, advanced_copy() (+6 more)

### Community 41 - "Microsoft.Extensions.Logging.Configuration"
Cohesion: 0.19
Nodes (19): check_bridge(), exchange(), fetch_response_is_strict_correlated_and_never_reflects_unexpected_fields(), metadata_host_does_not_forward_unexpected_peer_data(), metadata_prepare_and_cancel_cross_host_without_credential_fields(), paired_status_crosses_real_tls_and_rejects_non_diagnostic_responses(), protocol_only_accepts_versioned_status_and_returns_no_credentials(), serve() (+11 more)

### Community 42 - "Microsoft.Extensions.Logging.Console"
Cohesion: 0.13
Nodes (10): Cleanable, create(), Disposable, findLibraryName(), JavaLangRefCleanable, JavaLangRefCleaner, UniffiCleaner, UniffiJnaCleanable (+2 more)

### Community 43 - "Microsoft.Extensions.Logging"
Cohesion: 0.15
Nodes (3): FfiConverter, FfiConverterUInt, FfiConverterULong

### Community 44 - "Microsoft.Extensions.Logging.EventLog"
Cohesion: 0.22
Nodes (5): InvalidInventory, main(), prepare(), version_valid(), InventoryTests

### Community 45 - "Microsoft.Extensions.Options.ConfigurationExtensions"
Cohesion: 0.22
Nodes (8): main(), wait_for_owner(), main(), managed_registration(), read_registration(), require_absent(), temporary_registration(), validate_host()

### Community 46 - "Microsoft.Extensions.Primitives"
Cohesion: 0.20
Nodes (14): checkpoint(), compare_vaults(), compares_both_branches_trash_and_secrets_without_exposing_or_applying_them(), Comparison, ComparisonRow, ComparisonSide, MASTER, metadata() (+6 more)

### Community 47 - "Microsoft.IdentityModel.Abstractions"
Cohesion: 0.10
Nodes (21): Microsoft.AspNetCore.Authentication.JwtBearer, Npgsql, Microsoft.Bcl.Cryptography@10.0.2, Microsoft.IdentityModel.Logging@8.19.2, Microsoft.Bcl.Cryptography, Microsoft.IdentityModel.Logging, contentHash, dependencies (+13 more)

### Community 48 - "System.Diagnostics.EventLog"
Cohesion: 0.15
Nodes (15): Storage, failed_verification_does_not_publish_snapshot(), write_verified_file(), CIPHERTEXT, CRASH_TEST_MASTER, crash_writer_subprocess(), destination_stays_absent_until_verification_accepts_complete_bytes(), OwnedCrashWriter (+7 more)

### Community 49 - "desktop-test.ps1"
Cohesion: 0.22
Nodes (13): builder(), manifest(), metadata_cannot_replace_the_trusted_key(), official_signature_accepts_fixture_and_rejects_modified_bytes(), PUBLIC_KEY, rejects_old_releases_malformed_input_and_empty_payload(), rejects_valid_legacy_signature_without_a_signed_version(), restricts_project_transport_path_and_version() (+5 more)

### Community 51 - "Npgsql"
Cohesion: 0.16
Nodes (11): derive(), Header, HEADER, MAGIC, MAX_FILE, MAX_PLAINTEXT, open(), PAYLOAD_START (+3 more)

### Community 52 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.23
Nodes (11): InvalidQr, read_totp_png(), pixels(), reads_a_real_synthetic_png_and_preserves_source(), reads_rgb_alpha_palette_and_sixteen_bit_pngs(), rejects_animated_png_instead_of_choosing_a_frame(), rejects_arbitrary_codes_invalid_totp_and_blank_images_without_reflecting_content(), rejects_missing_malformed_large_and_truncated_inputs() (+3 more)

### Community 53 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.11
Nodes (18): Error, Authentication, BrowserAuthorization, Crypto, EntryLimit, Format, InvalidLocation, InvalidTotp (+10 more)

### Community 54 - "test-portable-recovery.ps1"
Cohesion: 0.13
Nodes (17): clearForm(), formDestination, formStatus, host, hostStatus, inspect, openWindow, origin (+9 more)

### Community 55 - "tauri/build-windows.ps1"
Cohesion: 0.12
Nodes (17): Microsoft.IdentityModel.Protocols@8.19.2, System.IdentityModel.Tokens.Jwt@8.19.2, Microsoft.IdentityModel.Protocols, System.IdentityModel.Tokens.Jwt, contentHash, dependencies, resolved, type (+9 more)

### Community 57 - "test-add-login-dialog.ps1"
Cohesion: 0.15
Nodes (6): Key, Safety, create(), create(), read(), remove()

### Community 59 - "test-portable-recovery.ps1"
Cohesion: 0.17
Nodes (4): FfiConverterBoolean, InternalException, UniffiHandleMap, UniffiNullRustCallStatusErrorHandler

### Community 60 - "tauri/build-windows.ps1"
Cohesion: 0.23
Nodes (3): deadline_rejects_reads_and_writes_without_waiting_for_peer(), DeadlineSocket, Revocable<T>

### Community 61 - "test-api.ps1"
Cohesion: 0.23
Nodes (6): collectAndFill(), sameTarget(), fillLogin(), inspectLogin(), result(), target

### Community 62 - "test-api.ps1"
Cohesion: 0.14
Nodes (5): IDLE_TIMEOUT, read_totp_qr(), SecretOutput, TotpOutput, qr_native_reader_returns_hidden_input_without_mutating_the_vault()

### Community 63 - "prepare-host.ps1"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 64 - "test-api.ps1"
Cohesion: 0.19
Nodes (3): FfiConverterString, UniffiCleanAction, uniffiRustCall()

### Community 66 - "eyrax-desktop-session"
Cohesion: 0.29
Nodes (11): cancellation_prevents_any_request(), cancels_a_stalled_response_body(), disconnected_client(), downloads_fixed_channel_then_verifies_signed_bytes_over_https(), rejects_announced_and_streaming_oversize_and_compression(), rejects_invalid_access_before_network(), rejects_redirect_without_contacting_the_location(), rejects_tampered_artifact_after_download_and_foreign_url_before_download() (+3 more)

### Community 68 - "build.rs"
Cohesion: 0.34
Nodes (8): capture(), checkedResult(), httpsOrigin(), inspectDocument(), revalidate(), identifier(), openReviewWindow(), sourceWindow()

### Community 69 - "desktop-test.ps1"
Cohesion: 0.14
Nodes (14): Microsoft.Extensions.DependencyInjection, Microsoft.Extensions.Logging.Abstractions, Microsoft.Extensions.DependencyInjection@10.0.11, Microsoft.Extensions.Logging.Abstractions@10.0.11, contentHash, dependencies, resolved, type (+6 more)

### Community 70 - "desktop/build-windows.ps1"
Cohesion: 0.14
Nodes (14): Microsoft.IdentityModel.Protocols.OpenIdConnect@8.19.2, Microsoft.IdentityModel.Protocols.OpenIdConnect, contentHash, dependencies, requested, resolved, type, Microsoft.AspNetCore.Authentication.JwtBearer (+6 more)

### Community 71 - "prepare-host.ps1"
Cohesion: 0.23
Nodes (5): MasterPhraseError, masterPhraseError(), TOO_LONG, TOO_SHORT, MasterPhraseTest

### Community 72 - "test-api.ps1"
Cohesion: 0.27
Nodes (3): ByValue, FfiConverterByRefBytes, ForeignBytes

### Community 74 - "build.rs"
Cohesion: 0.23
Nodes (4): native_exchange(), decode(), frame(), run()

### Community 75 - "test_prepare_host.ps1"
Cohesion: 0.20
Nodes (10): allowed(), BridgeReply, CancelReply, FetchReply, PendingOwner, main(), origin_is_exact_and_defaults_to_denied(), PendingReply (+2 more)

### Community 76 - "desktop-test.ps1"
Cohesion: 0.21
Nodes (8): connect(), authenticated_metadata_request_reaches_owner_inbox_and_is_cancellable(), diagnostic_worker_replies_without_vault_and_drop_revokes_pairing(), ID, package_is_bounded_versioned_and_extension_specific(), wrong_certificate_or_client_key_cannot_authenticate(), authenticated_request_can_be_reviewed_and_cancelled_by_session_owner(), diagnostic_pairing_needs_owner_confirmation_and_is_revoked_with_vault()

### Community 77 - "desktop/build-windows.ps1"
Cohesion: 0.17
Nodes (12): Microsoft.AspNetCore.TestHost, Microsoft.Extensions.DependencyModel, Microsoft.Extensions.Hosting, Microsoft.AspNetCore.TestHost@10.0.11, Microsoft.Extensions.DependencyModel@10.0.11, Microsoft.Extensions.Hosting@10.0.11, contentHash, dependencies (+4 more)

### Community 78 - "test-add-login-dialog.ps1"
Cohesion: 0.17
Nodes (12): Microsoft.Extensions.Diagnostics.Abstractions, Microsoft.Extensions.Diagnostics.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+4 more)

### Community 79 - "test-packaged-tls.ps1"
Cohesion: 0.18
Nodes (10): dispatch(), BrowserOwnerReview, BrowserPairing, ConflictCopy, PackageCreated, Secret, Totp, Shared (+2 more)

### Community 81 - "Period"
Cohesion: 0.33
Nodes (9): approval_handle_is_fresh_owner_only_and_fetch_revalidates_before_one_use_release(), approved_request_cannot_release_after_cancel_stop_lock_suspend_or_expiry(), context(), enqueue_request(), failed_new_review_clears_old_and_pending_password_proposal_blocks_release(), owner_review_binds_authenticated_ticket_and_consumes_explicit_release(), owner_ticket_review_rejects_revision_expiry_cancellation_and_revocation(), session_releases_once_and_discards_on_rejection_lock_and_suspension() (+1 more)

### Community 82 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.40
Nodes (6): Context, Credential, FormTarget, origin(), Review, Vault

### Community 83 - "mobile.rs"
Cohesion: 0.18
Nodes (10): action, default_popup, default_title, content_security_policy, extension_pages, description, manifest_version, name (+2 more)

### Community 84 - "eyrax-desktop-session"
Cohesion: 0.33
Nodes (3): FfiConverterOptionalTypeMobilePendingProposal, FfiConverterTypeMobilePendingProposal, MobilePendingProposal

### Community 85 - "OperationContext"
Cohesion: 0.33
Nodes (3): FfiConverterSequenceTypeMobileAuditFinding, FfiConverterTypeMobileAuditFinding, MobileAuditFinding

### Community 87 - "build.rs"
Cohesion: 0.25
Nodes (7): Microsoft.AspNetCore.Authentication.JwtBearer (10.0.11), Microsoft.AspNetCore.Mvc.Testing (10.0.11), Microsoft.Bcl.Cryptography (10.0.16), Npgsql (10.0.2), Microsoft.NET.Sdk, Microsoft.NET.Sdk.Web, net10.0

### Community 88 - "bindgen.rs"
Cohesion: 0.46
Nodes (5): FfiConverterTypeMobileError, InvalidPath, MobileException, Operation, Unavailable

### Community 89 - "manage-host.ps1"
Cohesion: 0.43
Nodes (6): context(), different_context_revision_or_reopened_session_rejects_review(), explicit_port_and_ipv6_are_distinct_exact_origins(), releases_only_selected_active_credential_with_explicit_current_approval(), requires_exact_https_origin_and_valid_connection_context(), review_rejects_external_or_invalid_form_target_before_release()

### Community 91 - "test_prepare_host.ps1"
Cohesion: 0.29
Nodes (6): description, identifier, local, permissions, $schema, windows

### Community 97 - "test-portable-recovery.ps1"
Cohesion: 0.40
Nodes (5): DiagnosticRequest, CancelFill, FetchFill, PrepareFill, Status

### Community 98 - "tauri/build-windows.ps1"
Cohesion: 0.40
Nodes (5): Side, Both, Copy, Local, Omit

### Community 101 - "test-api.ps1"
Cohesion: 0.50
Nodes (4): eyrax-desktop-session, eyrax-mobile, eyrax-studio-tauri, eyrax-vault

### Community 102 - "manage-host.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.Json

## Knowledge Gaps
- **161 isolated node(s):** `eyrax-mobile`, `eyrax-studio-tauri`, `eyrax-vault`, `Accessed`, `Audit` (+156 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 839 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **61 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainActivity` connect `Vault` to `envelope.rs`, `Microsoft.Extensions.Logging`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._
- **What connects `eyrax-mobile`, `eyrax-studio-tauri`, `eyrax-vault` to the rest of the system?**
  _161 weakly-connected nodes found - possible missing edges._
- **Should `EyraxWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.06428571428571428 - nodes in this community are weakly interconnected._
- **Why does `Vault` connect `Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11` to `local_vault.rs`, `EyraxWindow.cs`, `eyrax-demo.rs`, `Microsoft.Extensions.Hosting`, `Microsoft.Extensions.DependencyModel`, `Microsoft.Extensions.Primitives`, `System.IdentityModel.Tokens.Jwt`, `Npgsql`, `Eyrax.Sync.csproj`, `manage-host.ps1`, `net10.0`, `Microsoft.Extensions.Logging.Abstractions`?**
  _High betweenness centrality (0.059) - this node is a cross-community bridge._
- **Should `Vault` be split into smaller, more focused modules?**
  _Cohesion score 0.057318894697535476 - nodes in this community are weakly interconnected._
- **Why does `Session` connect `local_vault.rs` to `Error`, `eyrax-demo.rs`, `Microsoft.Extensions.Hosting`, `Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11`, `Microsoft.Extensions.Primitives`, `api/packages.lock.json`, `test-api.ps1`, `dependencies`, `desktop-test.ps1`, `test-api.ps1`?**
  _High betweenness centrality (0.057) - this node is a cross-community bridge._
- **Should `envelope.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05949367088607595 - nodes in this community are weakly interconnected._
## Alcance de esta versión (C10, 2026-12-11)
Mapa v8 del directorio compartido tras la entrega CL03-b/c: 2648 nodos, 5814 aristas y 146 comunidades. Incluye el ajuste de foco Android y las pruebas separadas/sonda. Extracción local AST con GRAPHIFY_BACKEND=none y --code-only; no es auditoría semántica ni acredita pruebas físicas. Solo los archivos seleccionados se publican en Git, no todo archivo local. Guía 0.9.129 y paquete disponible 0.9.108: se conservó el paquete; el extractor SQL no está instalado. La vista HTML puede necesitar vis-network desde unpkg. Los resultados de pruebas y sus límites están en docs/revision-android-CL03c-codex.md.
