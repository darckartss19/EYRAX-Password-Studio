# Graph Report - EYRAX  (2026-12-13)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2677 nodes · 5891 edges · 137 communities (79 shown, 58 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 232 edges (avg confidence: 0.78)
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
- build.rs
- desktop-test.ps1
- desktop/build-windows.ps1
- prepare-host.ps1
- test-api.ps1
- eyrax-desktop-session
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
- generate-bindings.ps1
- desktop/build-windows.ps1
- test-add-login-dialog.ps1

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
- `write_verified_file()` --calls--> `verify()`  [INFERRED]
  crates/vault/src/lib.rs → apps/tauri/src-tauri/src/signed_updates/tests.rs
- `owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls()` --calls--> `read_frame()`  [INFERRED]
  apps/tauri/src-tauri/src/tests.rs → crates/desktop-session/src/native_messaging.rs
- `owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls()` --calls--> `write_frame()`  [INFERRED]
  apps/tauri/src-tauri/src/tests.rs → crates/desktop-session/src/native_messaging.rs
- `Reply` --references--> `Comparison`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/comparison.rs
- `Reply` --references--> `ResolutionReview`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/comparison.rs

## Import Cycles
- 2-file cycle: `apps/tauri/src-tauri/src/signed_updates.rs -> apps/tauri/src-tauri/src/signed_updates/download.rs -> apps/tauri/src-tauri/src/signed_updates.rs`
- 2-file cycle: `crates/desktop-session/src/lib.rs -> crates/desktop-session/src/sync.rs -> crates/desktop-session/src/lib.rs`
- 2-file cycle: `crates/desktop-session/src/comparison.rs -> crates/desktop-session/src/lib.rs -> crates/desktop-session/src/comparison.rs`

## Communities (137 total, 58 thin omitted)

### Community 1 - "Vault"
Cohesion: 0.07
Nodes (6): EncryptedDocuments, MainActivity, Runnable, State, TotpCountdown, TotpCountdownTest

### Community 2 - "envelope.rs"
Cohesion: 0.06
Nodes (8): LocalVaultFlowTest, ViewAction, TypeSafeMatcher, ViewAction, ViewAction, ViewAction, OnItemSelectedListener, TextWatcher

### Community 3 - "lib.rs"
Cohesion: 0.07
Nodes (37): SessionError, AlreadyOpen, BrowserPairing, BrowserPairingConfirmation, ConfirmationRequired, ExistingSyncKey, Import, InvalidTotpUri (+29 more)

### Community 4 - "Error"
Cohesion: 0.06
Nodes (32): NoHandle, UniffiByValue, UniffiCallbackInterfaceClone, UniffiCallbackInterfaceFree, uniffiEnsureInitialized(), UniffiForeignFutureCompleteF32, UniffiForeignFutureCompleteF64, UniffiForeignFutureCompleteI16 (+24 more)

### Community 5 - "local_vault.rs"
Cohesion: 0.06
Nodes (42): main(), read_limited(), CHANNEL_URL, cancelable(), client_builder(), DownloadedRelease, GitLabChannel, test_channel() (+34 more)

### Community 6 - "EyraxWindow.cs"
Cohesion: 0.09
Nodes (4): Credential, AuditRow, Result, Session

### Community 7 - "eyrax-demo.rs"
Cohesion: 0.08
Nodes (6): FfiConverterTypeMobileVault, MobileVault, UniffiRustCallStatusErrorHandler, uniffiRustCallWithError(), uniffiTraitInterfaceCall(), uniffiTraitInterfaceCallWithError()

### Community 8 - "eyrax-vault"
Cohesion: 0.06
Nodes (42): MASTER, ORIGINAL, RECOVERY, main(), main(), decode_uri_component(), Export, from_file() (+34 more)

### Community 9 - "eyrax-vault"
Cohesion: 0.04
Nodes (55): DesktopAction, AcknowledgePrivacy, Activity, Add, ApplyResolution, ApproveBrowserRequest, Audit, AuditExposure (+47 more)

### Community 10 - "Error"
Cohesion: 0.11
Nodes (6): Item, AuditFinding, flags_short_and_duplicate_passwords_without_modifying_vault(), oversized_password_change_preserves_revision_password_and_history(), Result, Vault

### Community 11 - "Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11"
Cohesion: 0.07
Nodes (10): Dialog, CLOSED_BY_PLATFORM, DISMISSED_BEFORE_RECREATE, DISMISSED_ON_DESTROY, DISMISSED_ON_PAUSE, NONE, FocusProbeTest, ActivityLifecycleCallbacks (+2 more)

### Community 12 - "Microsoft.Extensions.Configuration@10.0.11"
Cohesion: 0.04
Nodes (50): Microsoft.Extensions.DependencyInjection.Abstractions, Microsoft.Extensions.Logging, Microsoft.Extensions.Logging.Configuration, Microsoft.Extensions.Options, System.Diagnostics.EventLog, Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11, Microsoft.Extensions.Logging@10.0.11, Microsoft.Extensions.Logging.Configuration@10.0.11 (+42 more)

### Community 13 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.04
Nodes (47): net10.0, type, contentHash, resolved, type, contentHash, resolved, type (+39 more)

### Community 14 - "Microsoft.IdentityModel.Tokens"
Cohesion: 0.08
Nodes (11): deadline_rejects_reads_and_writes_without_waiting_for_peer(), DeadlineSocket, DeliveryDispatcher, DiagnosticBridge, dispatcher_can_drop_its_bridge_on_worker_without_joining_itself(), invalid(), LocalServer, Package (+3 more)

### Community 15 - "concurrency.test.mjs"
Cohesion: 0.06
Nodes (5): Eyrax.Sync, ApiAssembly, ShareRead, ShareRequest, Push

### Community 17 - "Microsoft.AspNetCore.Authentication.JwtBearer"
Cohesion: 0.10
Nodes (3): IntegrityCheckingUniffiLib, uniffiCheckApiChecksums(), uniffiCheckContractApiVersion()

### Community 18 - "Microsoft.Extensions.Configuration.Abstractions@10.0.11"
Cohesion: 0.06
Nodes (35): dispatch(), Reply, Accessed, Audit, BackedUp, BrowserApproved, BrowserOwnerReview, BrowserPairing (+27 more)

### Community 19 - "Microsoft.IdentityModel.Logging"
Cohesion: 0.07
Nodes (33): Error, Authentication, BrowserAuthorization, Crypto, EntryLimit, Format, InvalidLocation, InvalidTotp (+25 more)

### Community 20 - "net10.0"
Cohesion: 0.11
Nodes (12): FfiConverterRustBuffer, FfiConverterSequenceString, FfiConverterSequenceTypeMobileTrashEntry, FfiConverterSequenceULong, FfiConverterTypeMobileSummary, FfiConverterTypeMobileTotpCode, FfiConverterTypeMobileTotpUriReview, FfiConverterTypeMobileTrashEntry (+4 more)

### Community 21 - "Microsoft.AspNetCore.Mvc.Testing"
Cohesion: 0.10
Nodes (25): ApiOperation, ApiPage, ApiPush, DownloadedOperation, generate_key(), MAX_ENCODED_ENVELOPE, MAX_REVISION, NONCE_SIZE (+17 more)

### Community 22 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.14
Nodes (12): native_exchange(), decode(), frame(), run(), main(), wait_for_owner(), main(), managed_registration() (+4 more)

### Community 23 - "Eyrax.Sync.csproj"
Cohesion: 0.12
Nodes (28): allowed(), BridgeReply, CancelReply, check_bridge(), exchange(), fetch_response_is_strict_correlated_and_never_reflects_unexpected_fields(), FetchReply, PendingOwner (+20 more)

### Community 24 - "dependencies"
Cohesion: 0.06
Nodes (34): dependencies, Microsoft.IdentityModel.Abstractions@8.19.2, net10.0, Microsoft.IdentityModel.Abstractions, contentHash, requested, resolved, type (+26 more)

### Community 25 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.08
Nodes (4): ByReference, RustBuffer, UniffiCleanAction, uniffiRustCall()

### Community 26 - "net10.0"
Cohesion: 0.09
Nodes (16): browser_pairing_requires_local_owner_and_lock_revokes_listener(), comparison_rejects_frontend_paths_and_missing_checkpoint_without_mutation(), conflict_copy_requires_checkpoint_and_rejects_frontend_destination(), device_revocation_requires_confirmation_and_cannot_accept_owner_override(), import_rejects_frontend_paths_and_dirty_session_before_selectors(), ipc_audit_returns_only_findings_and_preserves_revision(), ipc_edits_moves_and_restores_without_exposing_secrets_in_lists(), ipc_expired_session_cannot_be_revealed_and_resumes_only_with_master() (+8 more)

### Community 27 - "dependencies"
Cohesion: 0.07
Nodes (33): Microsoft.Extensions.Configuration, Microsoft.Extensions.Configuration.Abstractions, Microsoft.Extensions.Configuration.Binder, Microsoft.Extensions.Options.ConfigurationExtensions, Microsoft.Extensions.Configuration@10.0.11, Microsoft.Extensions.Configuration.Abstractions@10.0.11, Microsoft.Extensions.Configuration.Binder@10.0.11, Microsoft.Extensions.Options.ConfigurationExtensions@10.0.11 (+25 more)

### Community 28 - "Npgsql"
Cohesion: 0.09
Nodes (32): Microsoft.Extensions.Configuration.CommandLine, Microsoft.Extensions.Configuration.EnvironmentVariables, Microsoft.Extensions.Configuration.FileExtensions, Microsoft.Extensions.Configuration.Json, Microsoft.Extensions.Configuration.UserSecrets, Microsoft.Extensions.Diagnostics, Microsoft.Extensions.FileProviders.Abstractions, Microsoft.Extensions.FileProviders.Physical (+24 more)

### Community 30 - "Microsoft.Extensions.Logging.Abstractions"
Cohesion: 0.08
Nodes (12): MASTER, NEW_MASTER, RECOVERY, history_is_bounded_and_a_retired_entry_cannot_be_selected(), invalid_history_and_replacements_cannot_mutate_or_replace_a_pending_proposal(), replacement_and_history_are_proposals_until_confirmed_and_survive_recovery(), setup(), invalid_totp_and_pending_changes_never_mutate_the_vault_or_expose_a_seed() (+4 more)

### Community 31 - "Npgsql"
Cohesion: 0.11
Nodes (4): FfiConverter, FfiConverterBoolean, FfiConverterString, FfiConverterULong

### Community 32 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.10
Nodes (18): random(), Entry, GeneratorPolicy, LegacyPayload, MAX_ENTRIES, PasswordVersion, Payload, payload_rejects_trash_duplicate_ids_disorder_and_future_ids() (+10 more)

### Community 33 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.07
Nodes (31): Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, Microsoft.IdentityModel.JsonWebTokens, Microsoft.IdentityModel.Tokens, contentHash, dependencies, resolved, type (+23 more)

### Community 34 - "Microsoft.Extensions.Configuration.FileExtensions"
Cohesion: 0.14
Nodes (20): OwnerReview, checkpoint(), compare_vaults(), compares_both_branches_trash_and_secrets_without_exposing_or_applying_them(), Comparison, ComparisonRow, ComparisonSide, MASTER (+12 more)

### Community 35 - "Microsoft.Extensions.Configuration.Json"
Cohesion: 0.14
Nodes (17): authenticated_client(), conflict_copy_requires_a_checkpoint_before_network_or_package_access(), device_access_requires_valid_input_and_explicit_revocation_confirmation(), device_management_uses_tls_and_accepts_only_expected_statuses(), DeviceAccess, DownloadReport, downloads_authenticated_snapshot_over_tls_and_preserves_state_on_error(), ID (+9 more)

### Community 36 - "Microsoft.Extensions.Configuration.UserSecrets"
Cohesion: 0.08
Nodes (9): create_and_reopen(), IDLE_TIMEOUT, read_totp_qr(), SecretOutput, TotpOutput, validate_access_master(), access_validation_matches_existing_utf8_vault_limits(), creation_publishes_and_reopens_a_new_encrypted_file_without_overwriting() (+1 more)

### Community 37 - "Microsoft.Extensions.DependencyModel"
Cohesion: 0.19
Nodes (20): adb(), bounds(), click(), confirmed_review(), enter(), pick(), every_text(), hide_keyboard() (+12 more)

### Community 38 - "Microsoft.Extensions.FileSystemGlobbing"
Cohesion: 0.14
Nodes (19): audit(), call(), clearBrowserOwnerReview(), clearBrowserRequest(), clearSecret(), clearTotpCode(), comparisonSide(), fetchTotp() (+11 more)

### Community 39 - "Microsoft.Extensions.Hosting.Abstractions"
Cohesion: 0.14
Nodes (13): Context, Credential, FormTarget, origin(), Review, Vault, StoredRequest, context() (+5 more)

### Community 40 - "Microsoft.Extensions.Hosting"
Cohesion: 0.13
Nodes (6): PUBLIC_TEST_MASTER, DEMO_MASTER, DEMO_MASTER, DEMO_MASTER, main(), read_phrase()

### Community 41 - "Microsoft.Extensions.Logging.Configuration"
Cohesion: 0.09
Nodes (14): assert, fs, path, scope, { test }, vm, assert, block (+6 more)

### Community 42 - "Microsoft.Extensions.Logging.Console"
Cohesion: 0.13
Nodes (14): write_new_file(), Pending, authenticated_envelope(), PURPOSE, read(), selected_credential_is_isolated_from_the_vault(), sharing_excludes_password_history(), Vault (+6 more)

### Community 43 - "Microsoft.Extensions.Logging"
Cohesion: 0.08
Nodes (3): MASTER, REFERENCES, MASTER

### Community 44 - "Microsoft.Extensions.Logging.EventLog"
Cohesion: 0.17
Nodes (19): cancelFillRequest(), checkedPage(), diagnosticStatus(), discardWireCredential(), exactKeys(), fetchFillRequest(), metadataRequest(), pairedDiagnosticStatus() (+11 more)

### Community 45 - "Microsoft.Extensions.Options.ConfigurationExtensions"
Cohesion: 0.08
Nodes (24): Microsoft.Extensions.FileSystemGlobbing, Microsoft.Extensions.Primitives, Microsoft.Extensions.FileSystemGlobbing@10.0.11, Microsoft.Extensions.Primitives@10.0.11, contentHash, dependencies, resolved, type (+16 more)

### Community 46 - "Microsoft.Extensions.Primitives"
Cohesion: 0.19
Nodes (8): open(), SharedEntry, DownloadError, Origin, Status, Transport, Vault, SyncClient

### Community 47 - "Microsoft.IdentityModel.Abstractions"
Cohesion: 0.14
Nodes (15): Request, BridgeStatus, CancelFill, FetchFill, PrepareFill, Status, Inbox, PageContext (+7 more)

### Community 48 - "System.Diagnostics.EventLog"
Cohesion: 0.16
Nodes (5): EntryBrowser, EntryBrowserTest, FfiConverterSequenceTypeMobileEntry, FfiConverterTypeMobileEntry, MobileEntry

### Community 49 - "desktop-test.ps1"
Cohesion: 0.13
Nodes (10): Cleanable, create(), Disposable, findLibraryName(), JavaLangRefCleanable, JavaLangRefCleaner, UniffiCleaner, UniffiJnaCleanable (+2 more)

### Community 51 - "Npgsql"
Cohesion: 0.10
Nodes (21): Microsoft.AspNetCore.Authentication.JwtBearer, Npgsql, Microsoft.Bcl.Cryptography@10.0.2, Microsoft.IdentityModel.Logging@8.19.2, Microsoft.Bcl.Cryptography, Microsoft.IdentityModel.Logging, contentHash, dependencies (+13 more)

### Community 53 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.23
Nodes (5): InvalidInventory, main(), prepare(), version_valid(), InventoryTests

### Community 54 - "test-portable-recovery.ps1"
Cohesion: 0.15
Nodes (11): derive(), Header, HEADER, MAGIC, MAX_FILE, MAX_PLAINTEXT, open(), PAYLOAD_START (+3 more)

### Community 56 - "test-api.ps1"
Cohesion: 0.23
Nodes (11): InvalidQr, read_totp_png(), pixels(), reads_a_real_synthetic_png_and_preserves_source(), reads_rgb_alpha_palette_and_sixteen_bit_pngs(), rejects_animated_png_instead_of_choosing_a_frame(), rejects_arbitrary_codes_invalid_totp_and_blank_images_without_reflecting_content(), rejects_missing_malformed_large_and_truncated_inputs() (+3 more)

### Community 57 - "test-add-login-dialog.ps1"
Cohesion: 0.13
Nodes (17): clearForm(), formDestination, formStatus, host, hostStatus, inspect, openWindow, origin (+9 more)

### Community 58 - "test-packaged-tls.ps1"
Cohesion: 0.12
Nodes (17): Microsoft.IdentityModel.Protocols@8.19.2, System.IdentityModel.Tokens.Jwt@8.19.2, Microsoft.IdentityModel.Protocols, System.IdentityModel.Tokens.Jwt, contentHash, dependencies, resolved, type (+9 more)

### Community 59 - "test-portable-recovery.ps1"
Cohesion: 0.21
Nodes (8): connect(), download_message(), download_message_distinguishes_completion_from_pending_revisions(), main(), parse_id(), read_key(), read_line(), run()

### Community 60 - "tauri/build-windows.ps1"
Cohesion: 0.15
Nodes (6): Key, Safety, create(), create(), read(), remove()

### Community 64 - "test-api.ps1"
Cohesion: 0.23
Nodes (6): collectAndFill(), sameTarget(), fillLogin(), inspectLogin(), result(), target

### Community 65 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 66 - "eyrax-desktop-session"
Cohesion: 0.28
Nodes (6): failed_later_page_leaves_vault_and_destination_unchanged(), prepared_push_authenticates_snapshot_and_checks_receipt(), PreparedPush, retries_identical_accepted_push_after_local_write_failure_and_reopen(), saves_acknowledged_checkpoint_and_rejects_newer_local_edits(), uuid()

### Community 67 - "build.rs"
Cohesion: 0.23
Nodes (4): FfiConverterByteArray, InternalException, UniffiHandleMap, UniffiNullRustCallStatusErrorHandler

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

### Community 73 - "eyrax-desktop-session"
Cohesion: 0.26
Nodes (10): approval_handle_is_fresh_owner_only_and_fetch_revalidates_before_one_use_release(), approved_request_cannot_release_after_cancel_stop_lock_suspend_or_expiry(), context(), diagnostic_pairing_needs_owner_confirmation_and_is_revoked_with_vault(), enqueue_request(), failed_new_review_clears_old_and_pending_password_proposal_blocks_release(), owner_review_binds_authenticated_ticket_and_consumes_explicit_release(), owner_ticket_review_rejects_revision_expiry_cancellation_and_revocation() (+2 more)

### Community 74 - "build.rs"
Cohesion: 0.24
Nodes (8): connect(), authenticated_metadata_request_reaches_owner_inbox_and_is_cancellable(), diagnostic_worker_replies_without_vault_and_drop_revokes_pairing(), ID, mutual_tls_round_trip_uses_only_explicit_pairing_package(), package_is_bounded_versioned_and_extension_specific(), revocation_stops_active_channel_and_discards_buffered_requests(), wrong_certificate_or_client_key_cannot_authenticate()

### Community 75 - "test_prepare_host.ps1"
Cohesion: 0.33
Nodes (7): parse_id(), remote_share_reads_one_entry_over_tls_and_revokes_without_adopting_a_vault(), share_code(), share_publication_requires_confirmation_valid_expiry_and_an_authenticated_copy(), ShareAccess, shares_against_api(), ShareTarget

### Community 76 - "desktop-test.ps1"
Cohesion: 0.17
Nodes (12): Microsoft.AspNetCore.TestHost, Microsoft.Extensions.DependencyModel, Microsoft.Extensions.Hosting, Microsoft.AspNetCore.TestHost@10.0.11, Microsoft.Extensions.DependencyModel@10.0.11, Microsoft.Extensions.Hosting@10.0.11, contentHash, dependencies (+4 more)

### Community 77 - "desktop/build-windows.ps1"
Cohesion: 0.17
Nodes (12): Microsoft.Extensions.Diagnostics.Abstractions, Microsoft.Extensions.Diagnostics.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+4 more)

### Community 79 - "test-packaged-tls.ps1"
Cohesion: 0.31
Nodes (7): advanced_copy(), archived_password_choice_does_not_require_claiming_it_is_current_at_site(), MASTER, resolution_preserves_both_colliding_entries_history_totp_and_remote_base(), resolution_rejects_edited_or_older_copy_and_capacity_overflow(), resolution_requires_complete_confirmed_choices_and_rejects_stale_owner(), synced()

### Community 80 - "dependencies"
Cohesion: 0.18
Nodes (10): action, default_popup, default_title, content_security_policy, extension_pages, description, manifest_version, name (+2 more)

### Community 81 - "Period"
Cohesion: 0.33
Nodes (3): FfiConverterSequenceTypeMobileAuditFinding, FfiConverterTypeMobileAuditFinding, MobileAuditFinding

### Community 83 - "mobile.rs"
Cohesion: 0.39
Nodes (3): FfiConverterOptionalTypeMobilePendingProposal, FfiConverterTypeMobilePendingProposal, MobilePendingProposal

### Community 84 - "eyrax-desktop-session"
Cohesion: 0.25
Nodes (7): Microsoft.AspNetCore.Authentication.JwtBearer (10.0.11), Microsoft.AspNetCore.Mvc.Testing (10.0.11), Microsoft.Bcl.Cryptography (10.0.16), Npgsql (10.0.2), Microsoft.NET.Sdk, Microsoft.NET.Sdk.Web, net10.0

### Community 85 - "OperationContext"
Cohesion: 0.46
Nodes (5): FfiConverterTypeMobileError, InvalidPath, MobileException, Operation, Unavailable

### Community 88 - "bindgen.rs"
Cohesion: 0.29
Nodes (6): description, identifier, local, permissions, $schema, windows

### Community 91 - "test_prepare_host.ps1"
Cohesion: 0.40
Nodes (5): DiagnosticRequest, CancelFill, FetchFill, PrepareFill, Status

### Community 93 - "generate-bindings.ps1"
Cohesion: 0.50
Nodes (4): eyrax-desktop-session, eyrax-mobile, eyrax-studio-tauri, eyrax-vault

### Community 94 - "desktop/build-windows.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.Json

## Knowledge Gaps
- **161 isolated node(s):** `CLOSED_BY_PLATFORM`, `DISMISSED_BEFORE_RECREATE`, `DISMISSED_ON_DESTROY`, `DISMISSED_ON_PAUSE`, `NONE` (+156 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 844 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **58 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainActivity` connect `Vault` to `envelope.rs`, `Npgsql`?**
  _High betweenness centrality (0.096) - this node is a cross-community bridge._
- **What connects `CLOSED_BY_PLATFORM`, `DISMISSED_BEFORE_RECREATE`, `DISMISSED_ON_DESTROY` to the rest of the system?**
  _161 weakly-connected nodes found - possible missing edges._
- **Should `EyraxWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.06428571428571428 - nodes in this community are weakly interconnected._
- **Why does `Vault` connect `Error` to `Microsoft.AspNetCore.TestHost`, `Microsoft.Extensions.Configuration.FileExtensions`, `eyrax-desktop-session`, `EyraxWindow.cs`, `Microsoft.Extensions.Hosting.Abstractions`, `Microsoft.Extensions.Hosting`, `eyrax-vault`, `Microsoft.Extensions.Logging.Console`, `Microsoft.Extensions.Logging`, `Microsoft.Extensions.Primitives`, `test-packaged-tls.ps1`, `test-portable-recovery.ps1`, `test-portable-recovery.ps1`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Should `Vault` be split into smaller, more focused modules?**
  _Cohesion score 0.06880076445293837 - nodes in this community are weakly interconnected._
- **Why does `Session` connect `EyraxWindow.cs` to `Microsoft.Extensions.Configuration.FileExtensions`, `Microsoft.Extensions.Configuration.Json`, `Microsoft.Extensions.Configuration.UserSecrets`, `lib.rs`, `eyrax-vault`, `Error`, `Microsoft.IdentityModel.Tokens`, `test-packaged-tls.ps1`, `manage-host.ps1`, `prepare-host.ps1`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **Should `envelope.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05949367088607595 - nodes in this community are weakly interconnected._
## Alcance C11 (2026-12-13)
Mapa v9: 2677 nodos, 5891 aristas, 137 comunidades. Prueba nueva de formulario de recuperación; no cambia cifrado ni producto. Extracción AST local --code-only, GRAPHIFY_BACKEND=none; paquete 0.9.108 frente a guía 0.9.129. No se instaló extractor SQL ni se ejecutó proveedor pagado. El HTML puede requerir vis-network desde unpkg. Las pruebas por capas no acreditan el recorrido integrado Tauri. Ver docs/verificacion-formulario-recuperacion-C11.md.
