# Graph Report - EYRAX  (2026-12-11)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 2643 nodes · 5803 edges · 135 communities (75 shown, 60 thin omitted)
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
- desktop-test.ps1
- eyrax-vault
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
- test_manage_host.ps1
- test_prepare_host.ps1
- desktop-test.ps1
- generate-bindings.ps1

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
- `create_and_reopen()` --references--> `Session`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/lib.rs
- `read_totp_qr()` --references--> `Session`  [EXTRACTED]
  apps/tauri/src-tauri/src/main.rs → crates/desktop-session/src/lib.rs

## Import Cycles
- 2-file cycle: `apps/tauri/src-tauri/src/signed_updates.rs -> apps/tauri/src-tauri/src/signed_updates/download.rs -> apps/tauri/src-tauri/src/signed_updates.rs`
- 2-file cycle: `crates/desktop-session/src/lib.rs -> crates/desktop-session/src/sync.rs -> crates/desktop-session/src/lib.rs`
- 2-file cycle: `crates/desktop-session/src/comparison.rs -> crates/desktop-session/src/lib.rs -> crates/desktop-session/src/comparison.rs`

## Communities (135 total, 60 thin omitted)

### Community 0 - "EyraxWindow"
Cohesion: 0.05
Nodes (10): EncryptedDocuments, MainActivity, OnItemSelectedListener, TextWatcher, Runnable, State, EntryBrowser, TotpCountdown (+2 more)

### Community 2 - "envelope.rs"
Cohesion: 0.04
Nodes (6): ByReference, ByValue, RustBuffer, UniffiLib, UniffiRustCallStatus, UniffiRustFutureContinuationCallback

### Community 3 - "lib.rs"
Cohesion: 0.08
Nodes (7): VaultApplication, FfiConverterTypeMobileVault, MobileVault, MobileVaultInterface, UniffiCleanAction, uniffiRustCall(), uniffiRustCallWithError()

### Community 4 - "Error"
Cohesion: 0.05
Nodes (34): NoHandle, UniffiByValue, UniffiCallbackInterfaceClone, UniffiCallbackInterfaceFree, uniffiEnsureInitialized(), UniffiForeignFutureCompleteF32, UniffiForeignFutureCompleteF64, UniffiForeignFutureCompleteI16 (+26 more)

### Community 5 - "local_vault.rs"
Cohesion: 0.07
Nodes (37): SessionError, AlreadyOpen, BrowserPairing, BrowserPairingConfirmation, ConfirmationRequired, ExistingSyncKey, Import, InvalidTotpUri (+29 more)

### Community 6 - "EyraxWindow.cs"
Cohesion: 0.06
Nodes (42): main(), read_limited(), CHANNEL_URL, cancelable(), client_builder(), DownloadedRelease, GitLabChannel, test_channel() (+34 more)

### Community 7 - "eyrax-demo.rs"
Cohesion: 0.07
Nodes (6): LocalVaultFlowTest, ViewAction, TypeSafeMatcher, ViewAction, ViewAction, ViewAction

### Community 8 - "eyrax-vault"
Cohesion: 0.08
Nodes (21): FfiConverterOptionalTypeMobilePendingProposal, FfiConverterRustBuffer, FfiConverterSequenceString, FfiConverterSequenceTypeMobileAuditFinding, FfiConverterSequenceTypeMobileEntry, FfiConverterSequenceTypeMobileTrashEntry, FfiConverterSequenceULong, FfiConverterTypeMobileAuditFinding (+13 more)

### Community 9 - "eyrax-vault"
Cohesion: 0.08
Nodes (23): connect(), download_message(), download_message_distinguishes_completion_from_pending_revisions(), main(), parse_id(), read_key(), read_line(), run() (+15 more)

### Community 10 - "Error"
Cohesion: 0.06
Nodes (42): MASTER, ORIGINAL, RECOVERY, main(), main(), decode_uri_component(), Export, from_file() (+34 more)

### Community 11 - "Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11"
Cohesion: 0.04
Nodes (55): DesktopAction, AcknowledgePrivacy, Activity, Add, ApplyResolution, ApproveBrowserRequest, Audit, AuditExposure (+47 more)

### Community 12 - "Microsoft.Extensions.Configuration@10.0.11"
Cohesion: 0.11
Nodes (4): Proposal, Result, Vault, Vault

### Community 13 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.04
Nodes (50): Microsoft.Extensions.DependencyInjection.Abstractions, Microsoft.Extensions.Logging, Microsoft.Extensions.Logging.Configuration, Microsoft.Extensions.Options, System.Diagnostics.EventLog, Microsoft.Extensions.DependencyInjection.Abstractions@10.0.11, Microsoft.Extensions.Logging@10.0.11, Microsoft.Extensions.Logging.Configuration@10.0.11 (+42 more)

### Community 14 - "Microsoft.IdentityModel.Tokens"
Cohesion: 0.04
Nodes (47): net10.0, type, contentHash, resolved, type, contentHash, resolved, type (+39 more)

### Community 16 - "api/packages.lock.json"
Cohesion: 0.06
Nodes (5): Eyrax.Sync, ApiAssembly, ShareRead, ShareRequest, Push

### Community 17 - "Microsoft.AspNetCore.Authentication.JwtBearer"
Cohesion: 0.11
Nodes (35): allowed(), BridgeReply, CancelReply, check_bridge(), exchange(), fetch_response_is_strict_correlated_and_never_reflects_unexpected_fields(), FetchReply, PendingOwner (+27 more)

### Community 18 - "Microsoft.Extensions.Configuration.Abstractions@10.0.11"
Cohesion: 0.10
Nodes (3): IntegrityCheckingUniffiLib, uniffiCheckApiChecksums(), uniffiCheckContractApiVersion()

### Community 19 - "Microsoft.IdentityModel.Logging"
Cohesion: 0.09
Nodes (25): ApiOperation, ApiPage, ApiPush, DownloadedOperation, generate_key(), MAX_ENCODED_ENVELOPE, MAX_REVISION, NONCE_SIZE (+17 more)

### Community 20 - "net10.0"
Cohesion: 0.10
Nodes (17): random(), Item, AuditFinding, Entry, flags_short_and_duplicate_passwords_without_modifying_vault(), GeneratorPolicy, LegacyPayload, MAX_ENTRIES (+9 more)

### Community 21 - "Microsoft.AspNetCore.Mvc.Testing"
Cohesion: 0.06
Nodes (34): dependencies, Microsoft.IdentityModel.Abstractions@8.19.2, net10.0, Microsoft.IdentityModel.Abstractions, contentHash, requested, resolved, type (+26 more)

### Community 22 - "Microsoft.IdentityModel.JsonWebTokens"
Cohesion: 0.09
Nodes (16): browser_pairing_requires_local_owner_and_lock_revokes_listener(), comparison_rejects_frontend_paths_and_missing_checkpoint_without_mutation(), conflict_copy_requires_checkpoint_and_rejects_frontend_destination(), device_revocation_requires_confirmation_and_cannot_accept_owner_override(), import_rejects_frontend_paths_and_dirty_session_before_selectors(), ipc_audit_returns_only_findings_and_preserves_revision(), ipc_edits_moves_and_restores_without_exposing_secrets_in_lists(), ipc_expired_session_cannot_be_revealed_and_resumes_only_with_master() (+8 more)

### Community 23 - "Eyrax.Sync.csproj"
Cohesion: 0.07
Nodes (33): Microsoft.Extensions.Configuration, Microsoft.Extensions.Configuration.Abstractions, Microsoft.Extensions.Configuration.Binder, Microsoft.Extensions.Options.ConfigurationExtensions, Microsoft.Extensions.Configuration@10.0.11, Microsoft.Extensions.Configuration.Abstractions@10.0.11, Microsoft.Extensions.Configuration.Binder@10.0.11, Microsoft.Extensions.Options.ConfigurationExtensions@10.0.11 (+25 more)

### Community 24 - "dependencies"
Cohesion: 0.09
Nodes (32): Microsoft.Extensions.Configuration.CommandLine, Microsoft.Extensions.Configuration.EnvironmentVariables, Microsoft.Extensions.Configuration.FileExtensions, Microsoft.Extensions.Configuration.Json, Microsoft.Extensions.Configuration.UserSecrets, Microsoft.Extensions.Diagnostics, Microsoft.Extensions.FileProviders.Abstractions, Microsoft.Extensions.FileProviders.Physical (+24 more)

### Community 25 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.10
Nodes (8): DeliveryDispatcher, DiagnosticBridge, dispatcher_can_drop_its_bridge_on_worker_without_joining_itself(), invalid(), LocalServer, Package, serve_browser_request(), valid_id()

### Community 26 - "net10.0"
Cohesion: 0.08
Nodes (12): MASTER, NEW_MASTER, RECOVERY, history_is_bounded_and_a_retired_entry_cannot_be_selected(), invalid_history_and_replacements_cannot_mutate_or_replace_a_pending_proposal(), replacement_and_history_are_proposals_until_confirmed_and_survive_recovery(), setup(), invalid_totp_and_pending_changes_never_mutate_the_vault_or_expose_a_seed() (+4 more)

### Community 27 - "dependencies"
Cohesion: 0.07
Nodes (31): Microsoft.IdentityModel.JsonWebTokens@8.19.2, Microsoft.IdentityModel.Tokens@8.19.2, Microsoft.IdentityModel.JsonWebTokens, Microsoft.IdentityModel.Tokens, contentHash, dependencies, resolved, type (+23 more)

### Community 28 - "Npgsql"
Cohesion: 0.07
Nodes (27): Reply, Accessed, Audit, BackedUp, BrowserApproved, BrowserRequest, BrowserRequestCancelled, Cancelled (+19 more)

### Community 30 - "Microsoft.Extensions.Logging.Abstractions"
Cohesion: 0.14
Nodes (19): audit(), call(), clearBrowserOwnerReview(), clearBrowserRequest(), clearSecret(), clearTotpCode(), comparisonSide(), fetchTotp() (+11 more)

### Community 31 - "Npgsql"
Cohesion: 0.10
Nodes (7): FfiConverterBoolean, FfiConverterByteArray, InternalException, uniffiCheckCallStatus(), UniffiHandleMap, UniffiNullRustCallStatusErrorHandler, UniffiRustCallStatusErrorHandler

### Community 32 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.12
Nodes (3): ID, package_is_bounded_versioned_and_extension_specific(), Fragmented

### Community 33 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.14
Nodes (19): checkpoint(), compare_vaults(), compares_both_branches_trash_and_secrets_without_exposing_or_applying_them(), Comparison, ComparisonRow, ComparisonSide, MASTER, metadata() (+11 more)

### Community 34 - "Microsoft.Extensions.Configuration.FileExtensions"
Cohesion: 0.16
Nodes (16): authenticated_client(), conflict_copy_requires_a_checkpoint_before_network_or_package_access(), device_access_requires_valid_input_and_explicit_revocation_confirmation(), device_management_uses_tls_and_accepts_only_expected_statuses(), DeviceAccess, ID, parse_id(), rejects_invalid_sync_access_and_preserves_dirty_or_locked_session() (+8 more)

### Community 35 - "Microsoft.Extensions.Configuration.Json"
Cohesion: 0.09
Nodes (14): assert, fs, path, scope, { test }, vm, assert, block (+6 more)

### Community 36 - "Microsoft.Extensions.Configuration.UserSecrets"
Cohesion: 0.13
Nodes (16): write_new_file(), Pending, authenticated_envelope(), open(), PURPOSE, read(), selected_credential_is_isolated_from_the_vault(), SharedEntry (+8 more)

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
Cohesion: 0.15
Nodes (16): DiagnosticRequest, CancelFill, FetchFill, PrepareFill, Status, Inbox, OwnerReview, PageContext (+8 more)

### Community 41 - "Microsoft.Extensions.Logging.Configuration"
Cohesion: 0.13
Nodes (10): Cleanable, create(), Disposable, findLibraryName(), JavaLangRefCleanable, JavaLangRefCleaner, UniffiCleaner, UniffiJnaCleanable (+2 more)

### Community 42 - "Microsoft.Extensions.Logging.Console"
Cohesion: 0.22
Nodes (5): InvalidInventory, main(), prepare(), version_valid(), InventoryTests

### Community 43 - "Microsoft.Extensions.Logging"
Cohesion: 0.14
Nodes (13): AuditRow, BrowserRequestReview, EntrySummary, ProtectedSession, Summary, TrashSummary, advanced_copy(), archived_password_choice_does_not_require_claiming_it_is_current_at_site() (+5 more)

### Community 44 - "Microsoft.Extensions.Logging.EventLog"
Cohesion: 0.22
Nodes (8): main(), wait_for_owner(), main(), managed_registration(), read_registration(), require_absent(), temporary_registration(), validate_host()

### Community 45 - "Microsoft.Extensions.Options.ConfigurationExtensions"
Cohesion: 0.10
Nodes (21): Microsoft.AspNetCore.Authentication.JwtBearer, Npgsql, Microsoft.Bcl.Cryptography@10.0.2, Microsoft.IdentityModel.Logging@8.19.2, Microsoft.Bcl.Cryptography, Microsoft.IdentityModel.Logging, contentHash, dependencies (+13 more)

### Community 46 - "Microsoft.Extensions.Primitives"
Cohesion: 0.15
Nodes (15): Storage, failed_verification_does_not_publish_snapshot(), write_verified_file(), CIPHERTEXT, CRASH_TEST_MASTER, crash_writer_subprocess(), destination_stays_absent_until_verification_accepts_complete_bytes(), OwnedCrashWriter (+7 more)

### Community 47 - "Microsoft.IdentityModel.Abstractions"
Cohesion: 0.16
Nodes (3): FfiConverter, FfiConverterString, FfiConverterULong

### Community 49 - "desktop-test.ps1"
Cohesion: 0.16
Nodes (11): derive(), Header, HEADER, MAGIC, MAX_FILE, MAX_PLAINTEXT, open(), PAYLOAD_START (+3 more)

### Community 50 - "eyrax-vault"
Cohesion: 0.23
Nodes (11): InvalidQr, read_totp_png(), pixels(), reads_a_real_synthetic_png_and_preserves_source(), reads_rgb_alpha_palette_and_sixteen_bit_pngs(), rejects_animated_png_instead_of_choosing_a_frame(), rejects_arbitrary_codes_invalid_totp_and_blank_images_without_reflecting_content(), rejects_missing_malformed_large_and_truncated_inputs() (+3 more)

### Community 52 - "Microsoft.AspNetCore.TestHost"
Cohesion: 0.11
Nodes (18): Error, Authentication, BrowserAuthorization, Crypto, EntryLimit, Format, InvalidLocation, InvalidTotp (+10 more)

### Community 53 - "Microsoft.Bcl.Cryptography"
Cohesion: 0.13
Nodes (17): clearForm(), formDestination, formStatus, host, hostStatus, inspect, openWindow, origin (+9 more)

### Community 54 - "test-portable-recovery.ps1"
Cohesion: 0.12
Nodes (17): Microsoft.IdentityModel.Protocols@8.19.2, System.IdentityModel.Tokens.Jwt@8.19.2, Microsoft.IdentityModel.Protocols, System.IdentityModel.Tokens.Jwt, contentHash, dependencies, resolved, type (+9 more)

### Community 57 - "test-add-login-dialog.ps1"
Cohesion: 0.15
Nodes (6): Key, Safety, create(), create(), read(), remove()

### Community 59 - "test-portable-recovery.ps1"
Cohesion: 0.23
Nodes (3): deadline_rejects_reads_and_writes_without_waiting_for_peer(), DeadlineSocket, Revocable<T>

### Community 60 - "tauri/build-windows.ps1"
Cohesion: 0.23
Nodes (6): collectAndFill(), sameTarget(), fillLogin(), inspectLogin(), result(), target

### Community 61 - "test-api.ps1"
Cohesion: 0.14
Nodes (5): IDLE_TIMEOUT, read_totp_qr(), SecretOutput, TotpOutput, qr_native_reader_returns_hidden_input_without_mutating_the_vault()

### Community 62 - "test-api.ps1"
Cohesion: 0.13
Nodes (14): app, security, windows, withGlobalTauri, build, frontendDist, bundle, active (+6 more)

### Community 63 - "prepare-host.ps1"
Cohesion: 0.23
Nodes (8): DownloadReport, downloads_authenticated_snapshot_over_tls_and_preserves_state_on_error(), PackageAccess, PackageTarget, Session, sync_packages_preserve_state_and_transfer_existing_key_with_fresh_code(), SyncAccess, upload_retries_identical_pending_after_restart_and_local_write_failure()

### Community 65 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.34
Nodes (8): capture(), checkedResult(), httpsOrigin(), inspectDocument(), revalidate(), identifier(), openReviewWindow(), sourceWindow()

### Community 66 - "eyrax-desktop-session"
Cohesion: 0.14
Nodes (14): Microsoft.Extensions.DependencyInjection, Microsoft.Extensions.Logging.Abstractions, Microsoft.Extensions.DependencyInjection@10.0.11, Microsoft.Extensions.Logging.Abstractions@10.0.11, contentHash, dependencies, resolved, type (+6 more)

### Community 67 - "build.rs"
Cohesion: 0.14
Nodes (14): Microsoft.IdentityModel.Protocols.OpenIdConnect@8.19.2, Microsoft.IdentityModel.Protocols.OpenIdConnect, contentHash, dependencies, requested, resolved, type, Microsoft.AspNetCore.Authentication.JwtBearer (+6 more)

### Community 68 - "build.rs"
Cohesion: 0.23
Nodes (5): MasterPhraseError, masterPhraseError(), TOO_LONG, TOO_SHORT, MasterPhraseTest

### Community 69 - "desktop-test.ps1"
Cohesion: 0.17
Nodes (12): create_and_reopen(), dispatch(), BrowserOwnerReview, BrowserPairing, ConflictCopy, PackageCreated, Secret, Totp (+4 more)

### Community 70 - "desktop/build-windows.ps1"
Cohesion: 0.29
Nodes (5): Context, Credential, origin(), Review, Vault

### Community 71 - "prepare-host.ps1"
Cohesion: 0.23
Nodes (4): native_exchange(), decode(), frame(), run()

### Community 73 - "eyrax-desktop-session"
Cohesion: 0.17
Nodes (12): Microsoft.AspNetCore.TestHost, Microsoft.Extensions.DependencyModel, Microsoft.Extensions.Hosting, Microsoft.AspNetCore.TestHost@10.0.11, Microsoft.Extensions.DependencyModel@10.0.11, Microsoft.Extensions.Hosting@10.0.11, contentHash, dependencies (+4 more)

### Community 74 - "build.rs"
Cohesion: 0.17
Nodes (12): Microsoft.Extensions.Diagnostics.Abstractions, Microsoft.Extensions.Diagnostics.Abstractions@10.0.11, contentHash, dependencies, resolved, type, contentHash, dependencies (+4 more)

### Community 77 - "desktop/build-windows.ps1"
Cohesion: 0.31
Nodes (9): approval_handle_is_fresh_owner_only_and_fetch_revalidates_before_one_use_release(), approved_request_cannot_release_after_cancel_stop_lock_suspend_or_expiry(), context(), diagnostic_pairing_needs_owner_confirmation_and_is_revoked_with_vault(), enqueue_request(), failed_new_review_clears_old_and_pending_password_proposal_blocks_release(), owner_review_binds_authenticated_ticket_and_consumes_explicit_release(), owner_ticket_review_rejects_revision_expiry_cancellation_and_revocation() (+1 more)

### Community 78 - "test-add-login-dialog.ps1"
Cohesion: 0.18
Nodes (10): action, default_popup, default_title, content_security_policy, extension_pages, description, manifest_version, name (+2 more)

### Community 80 - "dependencies"
Cohesion: 0.25
Nodes (7): Microsoft.AspNetCore.Authentication.JwtBearer (10.0.11), Microsoft.AspNetCore.Mvc.Testing (10.0.11), Microsoft.Bcl.Cryptography (10.0.16), Npgsql (10.0.2), Microsoft.NET.Sdk, Microsoft.NET.Sdk.Web, net10.0

### Community 82 - "System.IdentityModel.Tokens.Jwt"
Cohesion: 0.46
Nodes (5): FfiConverterTypeMobileError, InvalidPath, MobileException, Operation, Unavailable

### Community 85 - "OperationContext"
Cohesion: 0.29
Nodes (6): description, identifier, local, permissions, $schema, windows

### Community 86 - "forms.mjs"
Cohesion: 0.52
Nodes (6): context(), different_context_revision_or_reopened_session_rejects_review(), explicit_port_and_ipv6_are_distinct_exact_origins(), releases_only_selected_active_credential_with_explicit_current_approval(), requires_exact_https_origin_and_valid_connection_context(), review_rejects_external_or_invalid_form_target_before_release()

### Community 87 - "build.rs"
Cohesion: 0.33
Nodes (6): Request, BridgeStatus, CancelFill, FetchFill, PrepareFill, Status

### Community 88 - "bindgen.rs"
Cohesion: 0.53
Nodes (3): DEMO_MASTER, main(), read_phrase()

### Community 91 - "test_prepare_host.ps1"
Cohesion: 0.50
Nodes (4): eyrax-desktop-session, eyrax-mobile, eyrax-studio-tauri, eyrax-vault

### Community 92 - "desktop-test.ps1"
Cohesion: 0.50
Nodes (4): contentHash, resolved, type, Microsoft.Extensions.Configuration.Json

## Knowledge Gaps
- **156 isolated node(s):** `Sha1`, `Sha256`, `Sha512`, `Eight`, `Six` (+151 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 837 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **60 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainActivity` connect `EyraxWindow` to `Microsoft.IdentityModel.Abstractions`, `eyrax-demo.rs`?**
  _High betweenness centrality (0.094) - this node is a cross-community bridge._
- **What connects `Sha1`, `Sha256`, `Sha512` to the rest of the system?**
  _156 weakly-connected nodes found - possible missing edges._
- **Should `EyraxWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.05041087231352718 - nodes in this community are weakly interconnected._
- **Why does `Vault` connect `Microsoft.Extensions.Configuration@10.0.11` to `Microsoft.Bcl.Cryptography`, `Microsoft.Extensions.Configuration.UserSecrets`, `Microsoft.Extensions.DependencyModel`, `desktop/build-windows.ps1`, `eyrax-vault`, `Error`, `Microsoft.Extensions.Logging`, `concurrency.test.mjs`, `desktop-test.ps1`, `Npgsql`, `net10.0`, `forms.mjs`, `tauri/build-windows.ps1`, `bindgen.rs`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Should `Vault` be split into smaller, more focused modules?**
  _Cohesion score 0.06428571428571428 - nodes in this community are weakly interconnected._
- **Why does `Session` connect `concurrency.test.mjs` to `Microsoft.Bcl.Cryptography`, `Microsoft.Extensions.Configuration.FileExtensions`, `desktop-test.ps1`, `local_vault.rs`, `Error`, `Microsoft.Extensions.Logging`, `Microsoft.Extensions.Configuration@10.0.11`, `Npgsql`, `test-api.ps1`, `System.IdentityModel.Tokens.Jwt`, `test-api.ps1`?**
  _High betweenness centrality (0.071) - this node is a cross-community bridge._
- **Should `envelope.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03772893772893773 - nodes in this community are weakly interconnected._
## Alcance de esta instantánea (C07, 2026-12-11)
El grafo representa la carpeta compartida local, incluidos archivos Android que Claude mantiene en investigación bajo T13.lock. No declara aceptados esos cambios ni garantiza que cada archivo de trabajo esté publicado en Git. C07 añade pruebas del escritor; no modifica el código de producción de C06. Extracción AST local, sin inferencia de pago; SQL y semántica siguen con los límites documentados.
