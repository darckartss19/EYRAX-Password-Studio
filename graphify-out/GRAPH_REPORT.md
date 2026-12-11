# Graph Report - EYRAX  (2026-12-11)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2596 nodes · 5693 edges · 150 communities (87 shown, 63 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 224 edges (avg confidence: 0.78)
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
- Microsoft.Extensions.Primitives
- Microsoft.IdentityModel.Abstractions
- System.Diagnostics.EventLog
- desktop-test.ps1
- eyrax-vault
- Npgsql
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
- desktop-test.ps1
- generate-bindings.ps1
- desktop/build-windows.ps1
- test-add-login-dialog.ps1
- test-packaged-tls.ps1
- test-portable-recovery.ps1
- tauri/build-windows.ps1
- prepare-host.ps1
- MobileSummary
- manage-host.ps1
- test_manage_host.ps1
- test_prepare_host.ps1
- desktop-test.ps1
- android/build.gradle.kts
- build-native-windows.ps1
- core/build.gradle.kts

## God Nodes (most connected - your core abstractions)
1. `UniffiLib` - 93 edges
2. `Vault` - 91 edges
3. `EyraxWindow` - 80 edges
4. `UniffiRustCallStatus` - 77 edges
5. `Session` - 77 edges
6. `DesktopAction` - 60 edges
7. `Result` - 54 edges
8. `MainActivity` - 53 edges
9. `RustBuffer` - 53 edges
10. `Result` - 53 edges

## Surprising Connections (you probably didn't know these)
- `owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls()` --calls--> `read_frame()`  [INFERRED]
  apps/tauri/src-tauri/src/tests.rs → crates/desktop-session/src/native_messaging.rs
- `owner_browser_approval_ipc_returns_no_secret_and_delivers_once_over_tls()` --calls--> `write_frame()`  [INFERRED]
  apps/tauri/src-tauri/src/tests.rs → crates/desktop-session/src/native_messaging.rs
- `Reply` --references--> `DownloadReport`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/sync.rs
- `Reply` --references--> `Comparison`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/comparison.rs
- `Reply` --references--> `ResolutionReview`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/comparison.rs

## Import Cycles
- 2-file cycle: `apps/tauri/src-tauri/src/signed_updates.rs -> apps/tauri/src-tauri/src/signed_updates/download.rs -> apps/tauri/src-tauri/src/signed_updates.rs`
- 2-file cycle: `crates/desktop-session/src/lib.rs -> crates/desktop-session/src/sync.rs -> crates/desktop-session/src/lib.rs`
- 2-file cycle: `crates/desktop-session/src/comparison.rs -> crates/desktop-session/src/lib.rs -> crates/desktop-session/src/comparison.rs`

## Communities (150 total, 63 thin omitted)

### Community 1 - "Vault"
Cohesion: 0.06
Nodes (8): EncryptedDocuments, MainActivity, OnItemSelectedListener, TextWatcher, Runnable, State, TotpCountdown, TotpCountdownTest

### Community 2 - "envelope.rs"
Cohesion: 0.07
Nodes (10): VaultApplication, Disposable, FfiConverterTypeMobileVault, findLibraryName(), MobileVault, MobileVaultInterface, UniffiCleanAction, uniffiRustCall() (+2 more)

### Community 3 - "lib.rs"
Cohesion: 0.06
Nodes (7): LocalVaultFlowTest, ViewAction, TypeSafeMatcher, ViewAction, ViewAction, ViewAction, NativeVaultTest

### Community 4 - "Error"
Cohesion: 0.05
Nodes (4): ByReference, RustBuffer, UniffiLib, UniffiRustCallStatus

### Community 5 - "local_vault.rs"
Cohesion: 0.07
Nodes (37): SessionError, AlreadyOpen, BrowserPairing, BrowserPairingConfirmation, ConfirmationRequired, ExistingSyncKey, Import, InvalidTotpUri (+29 more)

### Community 6 - "EyraxWindow.cs"
Cohesion: 0.09
Nodes (4): Credential, AuditRow, Result, Session

### Community 7 - "eyrax-demo.rs"
Cohesion: 0.06
Nodes (42): MASTER, ORIGINAL, RECOVERY, main(), main(), decode_uri_component(), Export, from_file() (+34 more)

### Community 8 - "eyrax-vault"
Cohesion: 0.05
Nodes (44): create_and_reopen(), dispatch(), IDLE_TIMEOUT, read_totp_qr(), Reply, Accessed, Audit, BackedUp (+36 more)

### Community 9 - "eyrax-vault"
Cohesion: 0.04
Nodes (55): DesktopAction, AcknowledgePrivacy, Activity, Add, ApplyResolution, ApproveBrowserRequest, Audit, AuditExposure (+47 more)

### Community 10 - "Error"
Cohesion: 0.12
Nodes (5): GeneratorPolicy, Proposal, Result, Vault, Vault

### Community 11 - "Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11"
Cohesion: 0.06
Nodes (20): NoHandle, UniffiCallbackInterfaceClone, UniffiCallbackInterfaceFree, uniffiEnsureInitialized(), UniffiForeignFutureCompleteF32, UniffiForeignFutureCompleteF64, UniffiForeignFutureCompleteI16, UniffiForeignFutureCompleteI32 (+12 more)

### Community 12 - "Microsoft.Extensions.Configuration@10.0.11"
Cohesion: 0.08
Nodes (32): Request, BridgeStatus, CancelFill, FetchFill, PrepareFill, Status, DiagnosticRequest, CancelFill (+24 more)

### Community 13 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.11
Nodes (15): DownloadError, Origin, Status, Transport, Vault, failed_later_page_leaves_vault_and_destination_unchanged(), https_retry_and_redirect(), prepared_push_authenticates_snapshot_and_checks_receipt() (+7 more)

### Community 14 - "Microsoft.IdentityModel.Tokens"
Cohesion: 0.07
Nodes (44): Microsoft.Extensions.Configuration.CommandLine, Microsoft.Extensions.Configuration.EnvironmentVariables, Microsoft.Extensions.Configuration.FileExtensions, Microsoft.Extensions.Configuration.Json, Microsoft.Extensions.Configuration.UserSecrets, Microsoft.Extensions.DependencyInjection, Microsoft.Extensions.Diagnostics, Microsoft.Extensions.FileProviders.Abstractions (+36 more)

### Community 15 - "concurrency.test.mjs"
Cohesion: 0.06
Nodes (5): Eyrax.Sync, ApiAssembly, ShareRead, ShareRequest, Push

### Community 16 - "api/packages.lock.json"
Cohesion: 0.05
Nodes (43): net10.0, type, contentHash, resolved, type, contentHash, resolved, type (+35 more)

### Community 17 - "Microsoft.AspNetCore.Authentication.JwtBearer"
Cohesion: 0.11
Nodes (24): authenticated_client(), conflict_copy_requires_a_checkpoint_before_network_or_package_access(), device_access_requires_valid_input_and_explicit_revocation_confirmation(), device_management_uses_tls_and_accepts_only_expected_statuses(), DeviceAccess, DownloadReport, downloads_authenticated_snapshot_over_tls_and_preserves_state_on_error(), ID (+16 more)

### Community 18 - "Microsoft.Extensions.Configuration.Abstractions@10.0.11"
Cohesion: 0.10
Nodes (3): IntegrityCheckingUniffiLib, uniffiCheckApiChecksums(), uniffiCheckContractApiVersion()

### Community 19 - "Microsoft.IdentityModel.Logging"
Cohesion: 0.11
Nodes (32): allowed(), BridgeReply, CancelReply, check_bridge(), exchange(), fetch_response_is_strict_correlated_and_never_reflects_unexpected_fields(), FetchReply, PendingOwner (+24 more)

### Community 20 - "net10.0"
Cohesion: 0.09
Nodes (16): Item, AuditFinding, Entry, failed_verification_does_not_publish_snapshot(), flags_short_and_duplicate_passwords_without_modifying_vault(), LegacyPayload, MAX_ENTRIES, oversized_password_change_preserves_revision_password_and_history() (+8 more)

### Community 21 - "Microsoft.AspNetCore.Mvc.Testing"
Cohesion: 0.10
Nodes (25): ApiOperation, ApiPage, ApiPush, DownloadedOperation, generate_key(), MAX_ENCODED_ENVELOPE, MAX_REVISION, NONCE_SIZE (+17 more)

### Community 22 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.06
Nodes (34): dependencies, Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, net10.0, Microsoft.IdentityModel.JsonWebTokens, Microsoft.IdentityModel.Tokens, contentHash, resolved (+26 more)

### Community 23 - "Eyrax.Sync.csproj"
Cohesion: 0.09
Nodes (16): browser_pairing_requires_local_owner_and_lock_revokes_listener(), comparison_rejects_frontend_paths_and_missing_checkpoint_without_mutation(), conflict_copy_requires_checkpoint_and_rejects_frontend_destination(), device_revocation_requires_confirmation_and_cannot_accept_owner_override(), import_rejects_frontend_paths_and_dirty_session_before_selectors(), ipc_audit_returns_only_findings_and_preserves_revision(), ipc_edits_moves_and_restores_without_exposing_secrets_in_lists(), ipc_expired_session_cannot_be_revealed_and_resumes_only_with_master() (+8 more)

### Community 24 - "dependencies"
Cohesion: 0.07
Nodes (33): Microsoft.Extensions.Configuration, Microsoft.Extensions.Configuration.Abstractions, Microsoft.Extensions.FileProviders.Physical, Microsoft.Extensions.Options.ConfigurationExtensions, Microsoft.Extensions.Configuration@10.0.11, Microsoft.Extensions.Configuration.Abstractions@10.0.11, Microsoft.Extensions.FileProviders.Physical@10.0.11, Microsoft.Extensions.Options.ConfigurationExtensions@10.0.11 (+25 more)

### Community 25 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.08
Nodes (12): MASTER, NEW_MASTER, RECOVERY, history_is_bounded_and_a_retired_entry_cannot_be_selected(), invalid_history_and_replacements_cannot_mutate_or_replace_a_pending_proposal(), replacement_and_history_are_proposals_until_confirmed_and_survive_recovery(), setup(), invalid_totp_and_pending_changes_never_mutate_the_vault_or_expose_a_seed() (+4 more)

### Community 26 - "net10.0"
Cohesion: 0.13
Nodes (20): OwnerReview, checkpoint(), compare_vaults(), compares_both_branches_trash_and_secrets_without_exposing_or_applying_them(), Comparison, ComparisonRow, ComparisonSide, MASTER (+12 more)

### Community 27 - "dependencies"
Cohesion: 0.15
Nodes (14): UniffiByValue, UniffiForeignFutureDroppedCallbackStruct, UniffiForeignFutureResultF32, UniffiForeignFutureResultF64, UniffiForeignFutureResultI16, UniffiForeignFutureResultI32, UniffiForeignFutureResultI64, UniffiForeignFutureResultI8 (+6 more)

### Community 28 - "Npgsql"
Cohesion: 0.11
Nodes (8): DeliveryDispatcher, DiagnosticBridge, dispatcher_can_drop_its_bridge_on_worker_without_joining_itself(), invalid(), LocalServer, Package, serve_browser_request(), valid_id()

### Community 29 - "Microsoft.Extensions.DependencyInjection"
Cohesion: 0.14
Nodes (19): audit(), call(), clearBrowserOwnerReview(), clearBrowserRequest(), clearSecret(), clearTotpCode(), comparisonSide(), fetchTotp() (+11 more)

### Community 30 - "Microsoft.Extensions.Logging.Abstractions"
Cohesion: 0.07
Nodes (27): Microsoft.Extensions.Primitives, Microsoft.Extensions.Primitives@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+19 more)

### Community 31 - "Npgsql"
Cohesion: 0.16
Nodes (8): FfiConverterRustBuffer, FfiConverterSequenceString, FfiConverterSequenceTypeMobileTrashEntry, FfiConverterSequenceULong, FfiConverterTypeMobileTotpCode, FfiConverterTypeMobileTrashEntry, MobileTotpCode, MobileTrashEntry

### Community 32 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.09
Nodes (14): assert, fs, path, scope, { test }, vm, assert, block (+6 more)

### Community 33 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.12
Nodes (3): FfiConverter, FfiConverterBoolean, FfiConverterString

### Community 34 - "Microsoft.Extensions.Configuration.FileExtensions"
Cohesion: 0.17
Nodes (16): main(), read_limited(), builder(), manifest(), metadata_cannot_replace_the_trusted_key(), official_signature_accepts_fixture_and_rejects_modified_bytes(), PUBLIC_KEY, rejects_old_releases_malformed_input_and_empty_payload() (+8 more)

### Community 35 - "Microsoft.Extensions.Configuration.Json"
Cohesion: 0.17
Nodes (19): cancelFillRequest(), checkedPage(), diagnosticStatus(), discardWireCredential(), exactKeys(), fetchFillRequest(), metadataRequest(), pairedDiagnosticStatus() (+11 more)

### Community 36 - "Microsoft.Extensions.Configuration.UserSecrets"
Cohesion: 0.09
Nodes (19): Error, Authentication, BrowserAuthorization, Crypto, EntryLimit, Format, InvalidLocation, InvalidTotp (+11 more)

### Community 37 - "Microsoft.Extensions.DependencyModel"
Cohesion: 0.09
Nodes (22): Microsoft.Extensions.DependencyInjection.Abstractions, Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+14 more)

### Community 38 - "Microsoft.Extensions.FileSystemGlobbing"
Cohesion: 0.16
Nodes (5): EntryBrowser, EntryBrowserTest, FfiConverterSequenceTypeMobileEntry, FfiConverterTypeMobileEntry, MobileEntry

### Community 40 - "Microsoft.Extensions.Hosting"
Cohesion: 0.17
Nodes (6): cancelable(), client_builder(), GitLabChannel, test_channel(), test_client_builder(), Revocable

### Community 41 - "Microsoft.Extensions.Logging.Configuration"
Cohesion: 0.22
Nodes (7): main(), wait_for_owner(), main(), managed_registration(), read_registration(), require_absent(), temporary_registration()

### Community 42 - "Microsoft.Extensions.Logging.Console"
Cohesion: 0.15
Nodes (11): derive(), Header, HEADER, MAGIC, MAX_FILE, MAX_PLAINTEXT, open(), PAYLOAD_START (+3 more)

### Community 44 - "Microsoft.Extensions.Logging.EventLog"
Cohesion: 0.23
Nodes (5): InvalidInventory, main(), prepare(), version_valid(), InventoryTests

### Community 46 - "Microsoft.Extensions.Primitives"
Cohesion: 0.23
Nodes (11): InvalidQr, read_totp_png(), pixels(), reads_a_real_synthetic_png_and_preserves_source(), reads_rgb_alpha_palette_and_sixteen_bit_pngs(), rejects_animated_png_instead_of_choosing_a_frame(), rejects_arbitrary_codes_invalid_totp_and_blank_images_without_reflecting_content(), rejects_missing_malformed_large_and_truncated_inputs() (+3 more)

### Community 47 - "Microsoft.IdentityModel.Abstractions"
Cohesion: 0.13
Nodes (17): clearForm(), formDestination, formStatus, host, hostStatus, inspect, openWindow, origin (+9 more)

### Community 48 - "System.Diagnostics.EventLog"
Cohesion: 0.12
Nodes (17): Microsoft.Bcl.Cryptography@10.0.2, Microsoft.IdentityModel.Logging@8.19.2, Microsoft.Bcl.Cryptography, Microsoft.IdentityModel.Logging, contentHash, dependencies, resolved, type (+9 more)

### Community 49 - "desktop-test.ps1"
Cohesion: 0.15
Nodes (6): Key, Safety, create(), create(), read(), remove()

### Community 50 - "eyrax-vault"
Cohesion: 0.12
Nodes (17): Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, contentHash, dependencies, resolved, type, contentHash, dependencies (+9 more)

### Community 53 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.23
Nodes (3): deadline_rejects_reads_and_writes_without_waiting_for_peer(), DeadlineSocket, Revocable<T>

### Community 55 - "tauri/build-windows.ps1"
Cohesion: 0.23
Nodes (6): collectAndFill(), sameTarget(), fillLogin(), inspectLogin(), result(), target

### Community 56 - "test-api.ps1"
Cohesion: 0.13
Nodes (16): Microsoft.IdentityModel.Protocols@8.19.2, System.IdentityModel.Tokens.Jwt@8.19.2, Microsoft.IdentityModel.Protocols, System.IdentityModel.Tokens.Jwt, contentHash, dependencies, resolved, type (+8 more)

### Community 57 - "test-add-login-dialog.ps1"
Cohesion: 0.26
Nodes (11): cancellation_prevents_any_request(), cancels_a_stalled_response_body(), disconnected_client(), downloads_fixed_channel_then_verifies_signed_bytes_over_https(), rejects_announced_and_streaming_oversize_and_compression(), rejects_invalid_access_before_network(), rejects_redirect_without_contacting_the_location(), rejects_tampered_artifact_after_download_and_foreign_url_before_download() (+3 more)

### Community 58 - "test-packaged-tls.ps1"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 59 - "test-portable-recovery.ps1"
Cohesion: 0.23
Nodes (12): connect(), package_is_bounded_versioned_and_extension_specific(), approval_handle_is_fresh_owner_only_and_fetch_revalidates_before_one_use_release(), approved_request_cannot_release_after_cancel_stop_lock_suspend_or_expiry(), context(), diagnostic_pairing_needs_owner_confirmation_and_is_revoked_with_vault(), enqueue_request(), failed_new_review_clears_old_and_pending_password_proposal_blocks_release() (+4 more)

### Community 60 - "tauri/build-windows.ps1"
Cohesion: 0.22
Nodes (8): authenticated_envelope(), open(), PURPOSE, read(), selected_credential_is_isolated_from_the_vault(), SharedEntry, sharing_excludes_password_history(), Vault

### Community 61 - "test-api.ps1"
Cohesion: 0.24
Nodes (5): native_exchange(), decode(), frame(), run(), validate_host()

### Community 63 - "prepare-host.ps1"
Cohesion: 0.22
Nodes (9): CHANNEL_URL, DownloadedRelease, MAX_ARTIFACT, MAX_MANIFEST, PACKAGE_ROOT, prepare_release(), release_metadata(), validate_package_url() (+1 more)

### Community 64 - "test-api.ps1"
Cohesion: 0.34
Nodes (8): capture(), checkedResult(), httpsOrigin(), inspectDocument(), revalidate(), identifier(), openReviewWindow(), sourceWindow()

### Community 65 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.14
Nodes (14): Microsoft.IdentityModel.Protocols.OpenIdConnect@8.19.2, Microsoft.IdentityModel.Protocols.OpenIdConnect, contentHash, dependencies, requested, resolved, type, Microsoft.AspNetCore.Authentication.JwtBearer (+6 more)

### Community 66 - "eyrax-desktop-session"
Cohesion: 0.23
Nodes (5): MasterPhraseError, masterPhraseError(), TOO_LONG, TOO_SHORT, MasterPhraseTest

### Community 67 - "build.rs"
Cohesion: 0.27
Nodes (3): ByValue, FfiConverterByRefBytes, ForeignBytes

### Community 68 - "build.rs"
Cohesion: 0.24
Nodes (7): Cleanable, create(), JavaLangRefCleanable, JavaLangRefCleaner, UniffiCleaner, UniffiJnaCleanable, UniffiJnaCleaner

### Community 69 - "desktop-test.ps1"
Cohesion: 0.23
Nodes (3): DEMO_MASTER, main(), read_phrase()

### Community 70 - "desktop/build-windows.ps1"
Cohesion: 0.31
Nodes (8): connect(), download_message(), download_message_distinguishes_completion_from_pending_revisions(), main(), parse_id(), read_key(), read_line(), run()

### Community 71 - "prepare-host.ps1"
Cohesion: 0.15
Nodes (13): Microsoft.IdentityModel.Abstractions@8.19.2, Microsoft.IdentityModel.Abstractions, contentHash, dependencies, resolved, type, Microsoft.IdentityModel.Logging, Microsoft.IdentityModel.Abstractions@8.19.2 (+5 more)

### Community 73 - "eyrax-desktop-session"
Cohesion: 0.17
Nodes (3): PUBLIC_TEST_MASTER, DEMO_MASTER, MASTER

### Community 74 - "build.rs"
Cohesion: 0.23
Nodes (7): Pending, export(), import(), MAX_PACKAGE, PAYLOAD_LEN, PURPOSE, transfer_checks_code_destination_integrity_and_no_overwrite()

### Community 75 - "test_prepare_host.ps1"
Cohesion: 0.17
Nodes (12): Microsoft.AspNetCore.TestHost, Microsoft.Extensions.DependencyModel, Microsoft.Extensions.Hosting, Microsoft.AspNetCore.TestHost@10.0.11, Microsoft.Extensions.DependencyModel@10.0.11, Microsoft.Extensions.Hosting@10.0.11, contentHash, dependencies (+4 more)

### Community 76 - "desktop-test.ps1"
Cohesion: 0.17
Nodes (12): Microsoft.Extensions.Diagnostics.Abstractions, Microsoft.Extensions.Diagnostics.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+4 more)

### Community 78 - "test-add-login-dialog.ps1"
Cohesion: 0.31
Nodes (7): advanced_copy(), archived_password_choice_does_not_require_claiming_it_is_current_at_site(), MASTER, resolution_preserves_both_colliding_entries_history_totp_and_remote_base(), resolution_rejects_edited_or_older_copy_and_capacity_overflow(), resolution_requires_complete_confirmed_choices_and_rejects_stale_owner(), synced()

### Community 79 - "test-packaged-tls.ps1"
Cohesion: 0.18
Nodes (10): action, default_popup, default_title, content_security_policy, extension_pages, description, manifest_version, name (+2 more)

### Community 80 - "dependencies"
Cohesion: 0.33
Nodes (3): FfiConverterOptionalTypeMobilePendingProposal, FfiConverterTypeMobilePendingProposal, MobilePendingProposal

### Community 81 - "Period"
Cohesion: 0.33
Nodes (3): FfiConverterSequenceTypeMobileAuditFinding, FfiConverterTypeMobileAuditFinding, MobileAuditFinding

### Community 83 - "mobile.rs"
Cohesion: 0.36
Nodes (3): InternalException, UniffiHandleMap, UniffiNullRustCallStatusErrorHandler

### Community 84 - "eyrax-desktop-session"
Cohesion: 0.46
Nodes (5): FfiConverterTypeMobileError, InvalidPath, MobileException, Operation, Unavailable

### Community 85 - "OperationContext"
Cohesion: 0.29
Nodes (6): Microsoft.AspNetCore.Authentication.JwtBearer (10.0.11), Microsoft.AspNetCore.Mvc.Testing (10.0.11), Npgsql (10.0.2), Microsoft.NET.Sdk, Microsoft.NET.Sdk.Web, net10.0

### Community 89 - "manage-host.ps1"
Cohesion: 0.29
Nodes (6): description, identifier, local, permissions, $schema, windows

### Community 90 - "test_manage_host.ps1"
Cohesion: 0.29
Nodes (7): Microsoft.Extensions.Configuration.Binder, Microsoft.Extensions.Configuration.Binder@10.0.11, contentHash, dependencies, resolved, type, Microsoft.Extensions.Options.ConfigurationExtensions

### Community 91 - "test_prepare_host.ps1"
Cohesion: 0.29
Nodes (7): Microsoft.Extensions.FileSystemGlobbing, Microsoft.Extensions.FileSystemGlobbing@10.0.11, contentHash, dependencies, resolved, type, Microsoft.Extensions.FileProviders.Physical

### Community 95 - "test-add-login-dialog.ps1"
Cohesion: 0.47
Nodes (3): random(), checkpoint(), Plan

### Community 98 - "tauri/build-windows.ps1"
Cohesion: 0.40
Nodes (5): Side, Both, Copy, Local, Omit

### Community 99 - "prepare-host.ps1"
Cohesion: 0.40
Nodes (5): Microsoft.AspNetCore.Authentication.JwtBearer, Npgsql, Microsoft.AspNetCore.Authentication.JwtBearer@[10.0.11, ), Npgsql@[10.0.2, ), dependencies

### Community 100 - "MobileSummary"
Cohesion: 0.40
Nodes (5): Npgsql, contentHash, dependencies, resolved, type

### Community 103 - "test_manage_host.ps1"
Cohesion: 0.50
Nodes (4): eyrax-desktop-session, eyrax-mobile, eyrax-studio-tauri, eyrax-vault

### Community 104 - "test_prepare_host.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.Json

### Community 105 - "desktop-test.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.UserSecrets

### Community 106 - "android/build.gradle.kts"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Logging.Console

### Community 107 - "build-native-windows.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Logging.EventLog

## Knowledge Gaps
- **156 isolated node(s):** `eyrax-mobile`, `eyrax-studio-tauri`, `eyrax-vault`, `BridgeStatus`, `CancelFill` (+151 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 830 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **63 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainActivity` connect `Vault` to `bindgen.rs`, `lib.rs`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **What connects `eyrax-mobile`, `eyrax-studio-tauri`, `eyrax-vault` to the rest of the system?**
  _156 weakly-connected nodes found - possible missing edges._
- **Should `EyraxWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.06428571428571428 - nodes in this community are weakly interconnected._
- **Why does `Session` connect `EyraxWindow.cs` to `local_vault.rs`, `eyrax-demo.rs`, `eyrax-vault`, `Error`, `test-add-login-dialog.ps1`, `Microsoft.AspNetCore.Authentication.JwtBearer`, `test-portable-recovery.ps1`, `net10.0`, `Npgsql`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._
- **Should `Vault` be split into smaller, more focused modules?**
  _Cohesion score 0.057871692366266894 - nodes in this community are weakly interconnected._
- **Why does `Vault` connect `Error` to `Microsoft.Extensions.Configuration.UserSecrets`, `desktop-test.ps1`, `desktop/build-windows.ps1`, `EyraxWindow.cs`, `eyrax-demo.rs`, `eyrax-desktop-session`, `Microsoft.Extensions.Logging.Console`, `Microsoft.Extensions.Logging`, `Microsoft.Extensions.Configuration@10.0.11`, `Microsoft.IdentityModel.JsonWebTokens`, `test-add-login-dialog.ps1`, `net10.0`, `net10.0`, `tauri/build-windows.ps1`, `test-add-login-dialog.ps1`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Should `envelope.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06749027682452528 - nodes in this community are weakly interconnected._