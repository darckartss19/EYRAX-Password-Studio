# Graph Report - EYRAX  (2026-12-11)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2588 nodes · 5661 edges · 154 communities (91 shown, 63 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 222 edges (avg confidence: 0.78)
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
- System.Diagnostics.EventLog
- desktop-test.ps1
- eyrax-vault
- Npgsql
- Microsoft.AspNetCore.TestHost
- Microsoft.Bcl.Cryptography
- test-portable-recovery.ps1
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
- test-api.ps1
- manage-host.ps1
- test_manage_host.ps1
- test_prepare_host.ps1
- android/build.gradle.kts
- build-native-windows.ps1
- core/build.gradle.kts
- generate-bindings.ps1
- settings.gradle.kts
- test-core-windows.ps1
- desktop/build-windows.ps1

## God Nodes (most connected - your core abstractions)
1. `UniffiLib` - 93 edges
2. `Vault` - 91 edges
3. `EyraxWindow` - 80 edges
4. `UniffiRustCallStatus` - 77 edges
5. `Session` - 77 edges
6. `DesktopAction` - 60 edges
7. `Result` - 54 edges
8. `RustBuffer` - 53 edges
9. `Result` - 53 edges
10. `MobileVault` - 51 edges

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

## Communities (154 total, 63 thin omitted)

### Community 1 - "Vault"
Cohesion: 0.08
Nodes (5): VaultApplication, FfiConverterTypeMobileVault, MobileVault, MobileVaultInterface, uniffiRustCallWithError()

### Community 2 - "envelope.rs"
Cohesion: 0.06
Nodes (7): LocalVaultFlowTest, ViewAction, TypeSafeMatcher, ViewAction, ViewAction, ViewAction, NativeVaultTest

### Community 3 - "lib.rs"
Cohesion: 0.07
Nodes (37): SessionError, AlreadyOpen, BrowserPairing, BrowserPairingConfirmation, ConfirmationRequired, ExistingSyncKey, Import, InvalidTotpUri (+29 more)

### Community 4 - "Error"
Cohesion: 0.09
Nodes (3): Credential, Result, Session

### Community 5 - "local_vault.rs"
Cohesion: 0.07
Nodes (24): connect(), download_message(), download_message_distinguishes_completion_from_pending_revisions(), main(), parse_id(), read_key(), read_line(), run() (+16 more)

### Community 6 - "EyraxWindow.cs"
Cohesion: 0.04
Nodes (55): DesktopAction, AcknowledgePrivacy, Activity, Add, ApplyResolution, ApproveBrowserRequest, Audit, AuditExposure (+47 more)

### Community 7 - "eyrax-demo.rs"
Cohesion: 0.11
Nodes (4): Proposal, Result, Vault, Vault

### Community 8 - "eyrax-vault"
Cohesion: 0.05
Nodes (22): Disposable, findLibraryName(), NoHandle, UniffiCallbackInterfaceClone, UniffiCallbackInterfaceFree, UniffiForeignFutureCompleteF32, UniffiForeignFutureCompleteF64, UniffiForeignFutureCompleteI16 (+14 more)

### Community 9 - "eyrax-vault"
Cohesion: 0.06
Nodes (3): ByReference, RustBuffer, UniffiRustCallStatus

### Community 10 - "Error"
Cohesion: 0.08
Nodes (11): deadline_rejects_reads_and_writes_without_waiting_for_peer(), DeadlineSocket, DeliveryDispatcher, DiagnosticBridge, dispatcher_can_drop_its_bridge_on_worker_without_joining_itself(), invalid(), LocalServer, Package (+3 more)

### Community 11 - "Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11"
Cohesion: 0.07
Nodes (44): Microsoft.Extensions.Configuration.CommandLine, Microsoft.Extensions.Configuration.EnvironmentVariables, Microsoft.Extensions.Configuration.FileExtensions, Microsoft.Extensions.Configuration.Json, Microsoft.Extensions.Configuration.UserSecrets, Microsoft.Extensions.DependencyInjection, Microsoft.Extensions.Diagnostics, Microsoft.Extensions.FileProviders.Abstractions (+36 more)

### Community 12 - "Microsoft.Extensions.Configuration@10.0.11"
Cohesion: 0.06
Nodes (3): uniffiEnsureInitialized(), UniffiLib, UniffiRustFutureContinuationCallback

### Community 13 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.06
Nodes (5): Eyrax.Sync, ApiAssembly, ShareRead, ShareRequest, Push

### Community 14 - "Microsoft.IdentityModel.Tokens"
Cohesion: 0.05
Nodes (43): net10.0, type, contentHash, resolved, type, contentHash, resolved, type (+35 more)

### Community 15 - "concurrency.test.mjs"
Cohesion: 0.11
Nodes (35): allowed(), BridgeReply, CancelReply, check_bridge(), exchange(), fetch_response_is_strict_correlated_and_never_reflects_unexpected_fields(), FetchReply, PendingOwner (+27 more)

### Community 16 - "api/packages.lock.json"
Cohesion: 0.11
Nodes (24): authenticated_client(), conflict_copy_requires_a_checkpoint_before_network_or_package_access(), device_access_requires_valid_input_and_explicit_revocation_confirmation(), device_management_uses_tls_and_accepts_only_expected_statuses(), DeviceAccess, DownloadReport, downloads_authenticated_snapshot_over_tls_and_preserves_state_on_error(), ID (+16 more)

### Community 17 - "Microsoft.AspNetCore.Authentication.JwtBearer"
Cohesion: 0.09
Nodes (24): MASTER, ORIGINAL, RECOVERY, main(), Algorithm, Sha1, Sha256, Sha512 (+16 more)

### Community 18 - "Microsoft.Extensions.Configuration.Abstractions@10.0.11"
Cohesion: 0.10
Nodes (3): IntegrityCheckingUniffiLib, uniffiCheckApiChecksums(), uniffiCheckContractApiVersion()

### Community 19 - "Microsoft.IdentityModel.Logging"
Cohesion: 0.09
Nodes (25): ApiOperation, ApiPage, ApiPush, DownloadedOperation, generate_key(), MAX_ENCODED_ENVELOPE, MAX_REVISION, NONCE_SIZE (+17 more)

### Community 20 - "net10.0"
Cohesion: 0.06
Nodes (34): dependencies, Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, net10.0, Microsoft.IdentityModel.JsonWebTokens, Microsoft.IdentityModel.Tokens, contentHash, resolved (+26 more)

### Community 21 - "Microsoft.AspNetCore.Mvc.Testing"
Cohesion: 0.09
Nodes (16): browser_pairing_requires_local_owner_and_lock_revokes_listener(), comparison_rejects_frontend_paths_and_missing_checkpoint_without_mutation(), conflict_copy_requires_checkpoint_and_rejects_frontend_destination(), device_revocation_requires_confirmation_and_cannot_accept_owner_override(), import_rejects_frontend_paths_and_dirty_session_before_selectors(), ipc_audit_returns_only_findings_and_preserves_revision(), ipc_edits_moves_and_restores_without_exposing_secrets_in_lists(), ipc_expired_session_cannot_be_revealed_and_resumes_only_with_master() (+8 more)

### Community 22 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.07
Nodes (33): Microsoft.Extensions.Configuration, Microsoft.Extensions.Configuration.Abstractions, Microsoft.Extensions.FileProviders.Physical, Microsoft.Extensions.Options.ConfigurationExtensions, Microsoft.Extensions.Configuration@10.0.11, Microsoft.Extensions.Configuration.Abstractions@10.0.11, Microsoft.Extensions.FileProviders.Physical@10.0.11, Microsoft.Extensions.Options.ConfigurationExtensions@10.0.11 (+25 more)

### Community 23 - "Eyrax.Sync.csproj"
Cohesion: 0.08
Nodes (12): MASTER, NEW_MASTER, RECOVERY, history_is_bounded_and_a_retired_entry_cannot_be_selected(), invalid_history_and_replacements_cannot_mutate_or_replace_a_pending_proposal(), replacement_and_history_are_proposals_until_confirmed_and_survive_recovery(), setup(), invalid_totp_and_pending_changes_never_mutate_the_vault_or_expose_a_seed() (+4 more)

### Community 24 - "dependencies"
Cohesion: 0.11
Nodes (13): failed_verification_does_not_publish_snapshot(), GeneratorPolicy, payload_rejects_trash_duplicate_ids_disorder_and_future_ids(), write_new_file(), write_verified_file(), Pending, authenticated_envelope(), PURPOSE (+5 more)

### Community 25 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.15
Nodes (14): UniffiByValue, UniffiForeignFutureDroppedCallbackStruct, UniffiForeignFutureResultF32, UniffiForeignFutureResultF64, UniffiForeignFutureResultI16, UniffiForeignFutureResultI32, UniffiForeignFutureResultI64, UniffiForeignFutureResultI8 (+6 more)

### Community 26 - "net10.0"
Cohesion: 0.14
Nodes (10): FfiConverterRustBuffer, FfiConverterSequenceString, FfiConverterSequenceTypeMobileTrashEntry, FfiConverterSequenceULong, FfiConverterTypeMobileSummary, FfiConverterTypeMobileTotpUriReview, FfiConverterTypeMobileTrashEntry, MobileSummary (+2 more)

### Community 27 - "dependencies"
Cohesion: 0.07
Nodes (27): Reply, Accessed, Audit, BackedUp, BrowserApproved, BrowserRequest, BrowserRequestCancelled, Cancelled (+19 more)

### Community 28 - "Npgsql"
Cohesion: 0.14
Nodes (19): audit(), call(), clearBrowserOwnerReview(), clearBrowserRequest(), clearSecret(), clearTotpCode(), comparisonSide(), fetchTotp() (+11 more)

### Community 29 - "Microsoft.Extensions.DependencyInjection"
Cohesion: 0.07
Nodes (27): Microsoft.Extensions.Primitives, Microsoft.Extensions.Primitives@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+19 more)

### Community 31 - "Npgsql"
Cohesion: 0.09
Nodes (14): assert, fs, path, scope, { test }, vm, assert, block (+6 more)

### Community 32 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.17
Nodes (16): main(), read_limited(), builder(), manifest(), metadata_cannot_replace_the_trusted_key(), official_signature_accepts_fixture_and_rejects_modified_bytes(), PUBLIC_KEY, rejects_old_releases_malformed_input_and_empty_payload() (+8 more)

### Community 33 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.08
Nodes (3): MASTER, REFERENCES, MASTER

### Community 34 - "Microsoft.Extensions.Configuration.FileExtensions"
Cohesion: 0.17
Nodes (19): cancelFillRequest(), checkedPage(), diagnosticStatus(), discardWireCredential(), exactKeys(), fetchFillRequest(), metadataRequest(), pairedDiagnosticStatus() (+11 more)

### Community 35 - "Microsoft.Extensions.Configuration.Json"
Cohesion: 0.13
Nodes (5): FfiConverter, FfiConverterBoolean, FfiConverterString, FfiConverterTypeMobileTotpCode, MobileTotpCode

### Community 36 - "Microsoft.Extensions.Configuration.UserSecrets"
Cohesion: 0.22
Nodes (8): main(), wait_for_owner(), main(), managed_registration(), read_registration(), require_absent(), temporary_registration(), validate_host()

### Community 37 - "Microsoft.Extensions.DependencyModel"
Cohesion: 0.13
Nodes (5): PUBLIC_TEST_MASTER, DEMO_MASTER, DEMO_MASTER, main(), read_phrase()

### Community 38 - "Microsoft.Extensions.FileSystemGlobbing"
Cohesion: 0.16
Nodes (15): DiagnosticRequest, CancelFill, FetchFill, PrepareFill, Status, Inbox, OwnerReview, PageContext (+7 more)

### Community 39 - "Microsoft.Extensions.Hosting.Abstractions"
Cohesion: 0.09
Nodes (22): Microsoft.Extensions.DependencyInjection.Abstractions, Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+14 more)

### Community 40 - "Microsoft.Extensions.Hosting"
Cohesion: 0.16
Nodes (5): EntryBrowser, EntryBrowserTest, FfiConverterSequenceTypeMobileEntry, FfiConverterTypeMobileEntry, MobileEntry

### Community 41 - "Microsoft.Extensions.Logging.Configuration"
Cohesion: 0.20
Nodes (14): checkpoint(), compare_vaults(), compares_both_branches_trash_and_secrets_without_exposing_or_applying_them(), Comparison, ComparisonRow, ComparisonSide, MASTER, metadata() (+6 more)

### Community 42 - "Microsoft.Extensions.Logging.Console"
Cohesion: 0.17
Nodes (6): cancelable(), client_builder(), GitLabChannel, test_channel(), test_client_builder(), Revocable

### Community 45 - "Microsoft.Extensions.Options.ConfigurationExtensions"
Cohesion: 0.23
Nodes (5): InvalidInventory, main(), prepare(), version_valid(), InventoryTests

### Community 46 - "Microsoft.Extensions.Primitives"
Cohesion: 0.13
Nodes (6): Key, Safety, create(), create(), read(), remove()

### Community 48 - "System.Diagnostics.EventLog"
Cohesion: 0.13
Nodes (13): random(), MAX_ENTRIES, Payload, Record, SyncCheckpoint, checkpoint(), Plan, records() (+5 more)

### Community 49 - "desktop-test.ps1"
Cohesion: 0.19
Nodes (17): main(), decode_uri_component(), from_file(), import_bytes(), import_preserves_logins_but_reports_ambiguous_totp_as_skipped(), ImportReport, imports_totp_and_reports_unsupported_profile(), Login (+9 more)

### Community 50 - "eyrax-vault"
Cohesion: 0.11
Nodes (19): Error, Authentication, BrowserAuthorization, Crypto, EntryLimit, Format, InvalidLocation, InvalidTotp (+11 more)

### Community 52 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.23
Nodes (11): InvalidQr, read_totp_png(), pixels(), reads_a_real_synthetic_png_and_preserves_source(), reads_rgb_alpha_palette_and_sixteen_bit_pngs(), rejects_animated_png_instead_of_choosing_a_frame(), rejects_arbitrary_codes_invalid_totp_and_blank_images_without_reflecting_content(), rejects_missing_malformed_large_and_truncated_inputs() (+3 more)

### Community 53 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.13
Nodes (17): clearForm(), formDestination, formStatus, host, hostStatus, inspect, openWindow, origin (+9 more)

### Community 54 - "test-portable-recovery.ps1"
Cohesion: 0.12
Nodes (17): Microsoft.Bcl.Cryptography@10.0.2, Microsoft.IdentityModel.Logging@8.19.2, Microsoft.Bcl.Cryptography, Microsoft.IdentityModel.Logging, contentHash, dependencies, resolved, type (+9 more)

### Community 56 - "test-api.ps1"
Cohesion: 0.17
Nodes (11): derive(), Header, HEADER, MAGIC, MAX_FILE, MAX_PLAINTEXT, open(), PAYLOAD_START (+3 more)

### Community 58 - "test-packaged-tls.ps1"
Cohesion: 0.21
Nodes (12): Context, Credential, FormTarget, origin(), Review, Vault, context(), different_context_revision_or_reopened_session_rejects_review() (+4 more)

### Community 59 - "test-portable-recovery.ps1"
Cohesion: 0.12
Nodes (17): Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, contentHash, dependencies, resolved, type, contentHash, dependencies (+9 more)

### Community 61 - "test-api.ps1"
Cohesion: 0.23
Nodes (6): collectAndFill(), sameTarget(), fillLogin(), inspectLogin(), result(), target

### Community 62 - "test-api.ps1"
Cohesion: 0.13
Nodes (16): Microsoft.IdentityModel.Protocols@8.19.2, System.IdentityModel.Tokens.Jwt@8.19.2, Microsoft.IdentityModel.Protocols, System.IdentityModel.Tokens.Jwt, contentHash, dependencies, resolved, type (+8 more)

### Community 63 - "prepare-host.ps1"
Cohesion: 0.19
Nodes (5): MasterPhraseError, masterPhraseError(), TOO_LONG, TOO_SHORT, MasterPhraseTest

### Community 65 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.23
Nodes (7): FfiConverterTypeMobileError, InternalException, InvalidPath, MobileException, Operation, Unavailable, UniffiHandleMap

### Community 66 - "eyrax-desktop-session"
Cohesion: 0.14
Nodes (5): IDLE_TIMEOUT, read_totp_qr(), SecretOutput, TotpOutput, qr_native_reader_returns_hidden_input_without_mutating_the_vault()

### Community 67 - "build.rs"
Cohesion: 0.26
Nodes (11): cancellation_prevents_any_request(), cancels_a_stalled_response_body(), disconnected_client(), downloads_fixed_channel_then_verifies_signed_bytes_over_https(), rejects_announced_and_streaming_oversize_and_compression(), rejects_invalid_access_before_network(), rejects_redirect_without_contacting_the_location(), rejects_tampered_artifact_after_download_and_foreign_url_before_download() (+3 more)

### Community 68 - "build.rs"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 69 - "desktop-test.ps1"
Cohesion: 0.17
Nodes (8): Export, Item, AuditFinding, Entry, flags_short_and_duplicate_passwords_without_modifying_vault(), LegacyPayload, oversized_password_change_preserves_revision_password_and_history(), PasswordVersion

### Community 70 - "desktop/build-windows.ps1"
Cohesion: 0.23
Nodes (7): Cleanable, create(), JavaLangRefCleanable, JavaLangRefCleaner, UniffiCleaner, UniffiJnaCleanable, UniffiJnaCleaner

### Community 71 - "prepare-host.ps1"
Cohesion: 0.22
Nodes (9): CHANNEL_URL, DownloadedRelease, MAX_ARTIFACT, MAX_MANIFEST, PACKAGE_ROOT, prepare_release(), release_metadata(), validate_package_url() (+1 more)

### Community 72 - "test-api.ps1"
Cohesion: 0.34
Nodes (8): capture(), checkedResult(), httpsOrigin(), inspectDocument(), revalidate(), identifier(), openReviewWindow(), sourceWindow()

### Community 73 - "eyrax-desktop-session"
Cohesion: 0.14
Nodes (14): Microsoft.IdentityModel.Protocols.OpenIdConnect@8.19.2, Microsoft.IdentityModel.Protocols.OpenIdConnect, contentHash, dependencies, requested, resolved, type, Microsoft.AspNetCore.Authentication.JwtBearer (+6 more)

### Community 74 - "build.rs"
Cohesion: 0.27
Nodes (3): ByValue, FfiConverterByRefBytes, ForeignBytes

### Community 75 - "test_prepare_host.ps1"
Cohesion: 0.17
Nodes (12): create_and_reopen(), dispatch(), BrowserOwnerReview, BrowserPairing, ConflictCopy, PackageCreated, Secret, Totp (+4 more)

### Community 76 - "desktop-test.ps1"
Cohesion: 0.15
Nodes (13): Microsoft.IdentityModel.Abstractions@8.19.2, Microsoft.IdentityModel.Abstractions, contentHash, dependencies, resolved, type, Microsoft.IdentityModel.Logging, Microsoft.IdentityModel.Abstractions@8.19.2 (+5 more)

### Community 78 - "test-add-login-dialog.ps1"
Cohesion: 0.20
Nodes (3): Runnable, TotpCountdown, TotpCountdownTest

### Community 80 - "dependencies"
Cohesion: 0.26
Nodes (4): native_exchange(), decode(), frame(), run()

### Community 81 - "Period"
Cohesion: 0.17
Nodes (12): Microsoft.AspNetCore.TestHost, Microsoft.Extensions.DependencyModel, Microsoft.Extensions.Hosting, Microsoft.AspNetCore.TestHost@10.0.11, Microsoft.Extensions.DependencyModel@10.0.11, Microsoft.Extensions.Hosting@10.0.11, contentHash, dependencies (+4 more)

### Community 82 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.17
Nodes (12): Microsoft.Extensions.Diagnostics.Abstractions, Microsoft.Extensions.Diagnostics.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+4 more)

### Community 83 - "mobile.rs"
Cohesion: 0.31
Nodes (7): advanced_copy(), archived_password_choice_does_not_require_claiming_it_is_current_at_site(), MASTER, resolution_preserves_both_colliding_entries_history_totp_and_remote_base(), resolution_rejects_edited_or_older_copy_and_capacity_overflow(), resolution_requires_complete_confirmed_choices_and_rejects_stale_owner(), synced()

### Community 84 - "eyrax-desktop-session"
Cohesion: 0.31
Nodes (9): approval_handle_is_fresh_owner_only_and_fetch_revalidates_before_one_use_release(), approved_request_cannot_release_after_cancel_stop_lock_suspend_or_expiry(), context(), diagnostic_pairing_needs_owner_confirmation_and_is_revoked_with_vault(), enqueue_request(), failed_new_review_clears_old_and_pending_password_proposal_blocks_release(), owner_review_binds_authenticated_ticket_and_consumes_explicit_release(), owner_ticket_review_rejects_revision_expiry_cancellation_and_revocation() (+1 more)

### Community 85 - "OperationContext"
Cohesion: 0.18
Nodes (10): action, default_popup, default_title, content_security_policy, extension_pages, description, manifest_version, name (+2 more)

### Community 87 - "build.rs"
Cohesion: 0.33
Nodes (3): FfiConverterOptionalTypeMobilePendingProposal, FfiConverterTypeMobilePendingProposal, MobilePendingProposal

### Community 88 - "bindgen.rs"
Cohesion: 0.33
Nodes (3): FfiConverterSequenceTypeMobileAuditFinding, FfiConverterTypeMobileAuditFinding, MobileAuditFinding

### Community 90 - "test_manage_host.ps1"
Cohesion: 0.24
Nodes (6): AuditRow, BrowserRequestReview, EntrySummary, ProtectedSession, Summary, TrashSummary

### Community 92 - "desktop-test.ps1"
Cohesion: 0.25
Nodes (3): uniffiCheckCallStatus(), UniffiNullRustCallStatusErrorHandler, UniffiRustCallStatusErrorHandler

### Community 93 - "generate-bindings.ps1"
Cohesion: 0.39
Nodes (6): export(), import(), MAX_PACKAGE, PAYLOAD_LEN, PURPOSE, transfer_checks_code_destination_integrity_and_no_overwrite()

### Community 94 - "desktop/build-windows.ps1"
Cohesion: 0.29
Nodes (6): Microsoft.AspNetCore.Authentication.JwtBearer (10.0.11), Microsoft.AspNetCore.Mvc.Testing (10.0.11), Npgsql (10.0.2), Microsoft.NET.Sdk, Microsoft.NET.Sdk.Web, net10.0

### Community 97 - "test-portable-recovery.ps1"
Cohesion: 0.29
Nodes (6): description, identifier, local, permissions, $schema, windows

### Community 98 - "tauri/build-windows.ps1"
Cohesion: 0.29
Nodes (7): Microsoft.Extensions.Configuration.Binder, Microsoft.Extensions.Configuration.Binder@10.0.11, contentHash, dependencies, resolved, type, Microsoft.Extensions.Options.ConfigurationExtensions

### Community 99 - "prepare-host.ps1"
Cohesion: 0.29
Nodes (7): Microsoft.Extensions.FileSystemGlobbing, Microsoft.Extensions.FileSystemGlobbing@10.0.11, contentHash, dependencies, resolved, type, Microsoft.Extensions.FileProviders.Physical

### Community 100 - "MobileSummary"
Cohesion: 0.33
Nodes (6): Request, BridgeStatus, CancelFill, FetchFill, PrepareFill, Status

### Community 103 - "test_manage_host.ps1"
Cohesion: 0.40
Nodes (5): Microsoft.AspNetCore.Authentication.JwtBearer, Npgsql, Microsoft.AspNetCore.Authentication.JwtBearer@[10.0.11, ), Npgsql@[10.0.2, ), dependencies

### Community 104 - "test_prepare_host.ps1"
Cohesion: 0.40
Nodes (5): Npgsql, contentHash, dependencies, resolved, type

### Community 107 - "build-native-windows.ps1"
Cohesion: 0.50
Nodes (4): eyrax-desktop-session, eyrax-mobile, eyrax-studio-tauri, eyrax-vault

### Community 108 - "core/build.gradle.kts"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.Json

### Community 109 - "generate-bindings.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.UserSecrets

### Community 110 - "settings.gradle.kts"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Logging.Console

### Community 111 - "test-core-windows.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Logging.EventLog

## Knowledge Gaps
- **156 isolated node(s):** `BridgeStatus`, `CancelFill`, `FetchFill`, `PrepareFill`, `Status` (+151 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 829 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **63 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainActivity` connect `Npgsql` to `envelope.rs`, `test-add-login-dialog.ps1`, `test-packaged-tls.ps1`, `tauri/build-windows.ps1`, `test_prepare_host.ps1`, `Microsoft.Extensions.Logging.Abstractions`, `prepare-host.ps1`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **What connects `BridgeStatus`, `CancelFill`, `FetchFill` to the rest of the system?**
  _156 weakly-connected nodes found - possible missing edges._
- **Should `EyraxWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.06428571428571428 - nodes in this community are weakly interconnected._
- **Why does `Session` connect `Error` to `eyrax-desktop-session`, `lib.rs`, `eyrax-demo.rs`, `Microsoft.Extensions.Logging.Configuration`, `Error`, `test_prepare_host.ps1`, `api/packages.lock.json`, `Microsoft.AspNetCore.Authentication.JwtBearer`, `mobile.rs`, `test-add-login-dialog.ps1`, `test_manage_host.ps1`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Should `Vault` be split into smaller, more focused modules?**
  _Cohesion score 0.08370972598614874 - nodes in this community are weakly interconnected._
- **Why does `Vault` connect `eyrax-demo.rs` to `Microsoft.Bcl.Cryptography`, `test-api.ps1`, `Error`, `local_vault.rs`, `Microsoft.Extensions.DependencyModel`, `desktop-test.ps1`, `test-packaged-tls.ps1`, `Microsoft.Extensions.Logging.Configuration`, `System.Diagnostics.EventLog`, `desktop-test.ps1`, `mobile.rs`, `dependencies`, `test_manage_host.ps1`?**
  _High betweenness centrality (0.069) - this node is a cross-community bridge._
- **Should `envelope.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05582603050957481 - nodes in this community are weakly interconnected._