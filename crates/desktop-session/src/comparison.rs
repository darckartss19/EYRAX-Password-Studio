use crate::{Result, Session, SessionError};
use eyrax_vault::{Entry, Vault};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Serialize)]
pub struct ComparisonSide {
    pub title: String,
    pub username: String,
    pub url: String,
    pub location: [String; 3],
    pub trashed: bool,
}

#[derive(Serialize)]
pub struct ComparisonRow {
    pub id: u64,
    pub local: Option<ComparisonSide>,
    pub copy: Option<ComparisonSide>,
    pub changed: bool,
    pub password_changed: Option<bool>,
}

#[derive(Serialize)]
pub struct Comparison {
    pub local_revision: u64,
    pub copy_revision: u64,
    pub local_remote_revision: u64,
    pub copy_remote_revision: u64,
    pub copy_has_local_changes: bool,
    pub rows: Vec<ComparisonRow>,
}

#[derive(Serialize)]
pub struct ResolutionReview {
    pub id: String,
    pub comparison: Comparison,
}

fn records(vault: &Vault) -> BTreeMap<u64, (bool, &Entry)> {
    vault
        .entries()
        .map(|(id, entry)| (id, (false, entry)))
        .chain(vault.trash().map(|(id, entry)| (id, (true, entry))))
        .collect()
}

fn metadata((trashed, entry): (bool, &Entry)) -> ComparisonSide {
    ComparisonSide {
        title: entry.title.clone(),
        username: entry.username.clone(),
        url: entry.url.clone(),
        location: [
            entry.category.clone(),
            entry.group.clone(),
            entry.subgroup.clone(),
        ],
        trashed,
    }
}

fn compare_vaults(local: &Vault, copy: &Vault) -> Result<Comparison> {
    let checkpoint = local
        .sync_checkpoint()
        .ok_or(SessionError::NoSyncCheckpoint)?;
    let other = copy
        .sync_checkpoint()
        .filter(|other| other.vault_id == checkpoint.vault_id)
        .ok_or(SessionError::SyncConflict)?;
    let left = records(local);
    let right = records(copy);
    let ids: BTreeSet<u64> = left.keys().chain(right.keys()).copied().collect();
    let rows = ids
        .into_iter()
        .map(|id| {
            let a = left.get(&id).copied();
            let b = right.get(&id).copied();
            ComparisonRow {
                id,
                changed: a != b,
                password_changed: a
                    .zip(b)
                    .map(|((_, a), (_, b))| a.password() != b.password()),
                local: a.map(metadata),
                copy: b.map(metadata),
            }
        })
        .collect();
    Ok(Comparison {
        local_revision: local.revision(),
        copy_revision: copy.revision(),
        local_remote_revision: checkpoint.remote_revision,
        copy_remote_revision: other.remote_revision,
        copy_has_local_changes: other.local_revision != copy.revision(),
        rows,
    })
}

impl Session {
    pub fn compare_snapshot(&self, path: &Path, master: &[u8]) -> Result<Comparison> {
        let local = self.vault()?;
        if local.sync_checkpoint().is_none() {
            return Err(SessionError::NoSyncCheckpoint);
        }
        let copy = Vault::open(path, master)?;
        compare_vaults(local, &copy)
    }

    pub fn prepare_resolution(&mut self, path: &Path, master: &[u8]) -> Result<ResolutionReview> {
        self.resolution_plan = None;
        if self.pending.is_some() {
            return Err(SessionError::PendingProposal);
        }
        let local = self.vault()?;
        if local.sync_checkpoint().is_none() {
            return Err(SessionError::NoSyncCheckpoint);
        }
        let copy = Vault::open(path, master)?;
        let comparison = compare_vaults(local, &copy)?;
        let plan = eyrax_vault::resolution::Plan::new(local, copy)?;
        let id = data_encoding::HEXLOWER.encode(&plan.id());
        self.resolution_plan = Some(plan);
        Ok(ResolutionReview { id, comparison })
    }

    fn build_resolution(
        &self,
        id: &str,
        choices: &[crate::Choice],
        confirmed: bool,
    ) -> Result<Vault> {
        if self.pending.is_some() {
            return Err(SessionError::PendingProposal);
        }
        let plan = self
            .resolution_plan
            .as_ref()
            .filter(|plan| data_encoding::HEXLOWER.encode(&plan.id()) == id)
            .ok_or(SessionError::NoResolution)?;
        Ok(plan.build(self.vault()?, choices, confirmed)?)
    }

    pub fn validate_resolution(
        &self,
        id: &str,
        choices: &[crate::Choice],
        confirmed: bool,
    ) -> Result<()> {
        self.build_resolution(id, choices, confirmed)?;
        Ok(())
    }

    pub fn apply_resolution(
        &mut self,
        id: &str,
        choices: &[crate::Choice],
        confirmed: bool,
        backup: &Path,
        destination: &Path,
    ) -> Result<()> {
        let result = self.build_resolution(id, choices, confirmed)?;
        self.vault()?.save_new(backup)?;
        result.save_new(destination)?;
        self.stop_browser_pairing();
        self.vault = Some(result);
        self.pending = None;
        self.dirty = false;
        self.resolution_plan = None;
        Ok(())
    }

    pub fn cancel_resolution(&mut self, id: &str) {
        if self
            .resolution_plan
            .as_ref()
            .is_some_and(|plan| data_encoding::HEXLOWER.encode(&plan.id()) == id)
        {
            self.resolution_plan = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eyrax_vault::sync_envelope::OperationContext;
    const MASTER: &[u8] = b"fictitious-comparison-master";

    #[test]
    fn resolution_saves_recoverable_backup_and_adopts_only_after_output_succeeds() {
        let folder = tempfile::tempdir().unwrap();
        let mut source = Vault::empty(MASTER).unwrap();
        source
            .add_login("Base", "demo", "", "fictitious-original-password")
            .unwrap();
        let mut session = Session::default();
        session
            .create(&folder.path().join("initial.eyrax"), MASTER)
            .unwrap();
        let copy = folder.path().join("copy.eyrax");
        checkpoint(session.vault.as_mut().unwrap(), &source, [1; 16], &copy);
        session.edit(1, ["Local sin guardar", "demo", ""]).unwrap();
        let extra = session
            .add_login("Omitir explícitamente", "", "", "fictitious-only-local")
            .unwrap();
        session.replace(1, "fictitious-pending").unwrap();
        assert!(matches!(
            session.prepare_resolution(&copy, MASTER),
            Err(SessionError::PendingProposal)
        ));
        session.finish(false).unwrap();
        let first = session.prepare_resolution(&copy, MASTER).unwrap();
        let second = session.prepare_resolution(&copy, MASTER).unwrap();
        assert_ne!(first.id, second.id);
        session.cancel_resolution(&first.id);
        let choices = [
            crate::Choice {
                id: 1,
                side: crate::Side::Copy,
                password_confirmed: false,
            },
            crate::Choice {
                id: extra,
                side: crate::Side::Omit,
                password_confirmed: false,
            },
        ];
        let backup = folder.path().join("backup.eyrax");
        let destination = folder.path().join("resolved.eyrax");
        assert!(session
            .apply_resolution(&first.id, &choices, true, &backup, &destination)
            .is_err());
        assert!(!backup.exists());
        assert!(session
            .apply_resolution(&second.id, &choices, false, &backup, &destination)
            .is_err());
        assert!(!backup.exists());
        session.edit(1, ["Cambio posterior", "demo", ""]).unwrap();
        assert!(session
            .apply_resolution(&second.id, &choices, true, &backup, &destination)
            .is_err());
        assert!(!backup.exists());
        let review = session.prepare_resolution(&copy, MASTER).unwrap();
        let before = serde_json::to_value(session.summary().unwrap()).unwrap();
        std::fs::write(&destination, b"preserve").unwrap();
        assert!(session
            .apply_resolution(&review.id, &choices, true, &backup, &destination)
            .is_err());
        assert_eq!(std::fs::read(&destination).unwrap(), b"preserve");
        assert!(backup.exists());
        assert_eq!(
            serde_json::to_value(session.summary().unwrap()).unwrap(),
            before
        );
        let original = Vault::open(&backup, MASTER).unwrap();
        assert_eq!(original.entries().count(), 2);
        assert_eq!(
            original.entries().next().unwrap().1.title,
            "Cambio posterior"
        );
        let next_backup = folder.path().join("backup-2.eyrax");
        let result = folder.path().join("result.eyrax");
        assert!(session
            .apply_resolution(&review.id, &choices, true, &backup, &result)
            .is_err());
        assert!(!result.exists());
        std::fs::write(&copy, b"changed-after-review").unwrap();
        session
            .apply_resolution(&review.id, &choices, true, &next_backup, &result)
            .unwrap();
        assert_eq!(session.summary().unwrap().entries.len(), 1);
        assert_eq!(session.summary().unwrap().entries[0].title, "Base");
        assert!(!session.summary().unwrap().dirty);
        assert_eq!(Vault::open(&result, MASTER).unwrap().entries().count(), 1);
        assert_eq!(
            Vault::open(&next_backup, MASTER).unwrap().entries().count(),
            2
        );
        assert!(session
            .validate_resolution(&review.id, &choices, true)
            .is_err());
        assert!(session.resolution_plan.is_none());
    }

    #[test]
    fn resolution_plan_is_released_on_cancel_lock_and_idle_suspension() {
        let folder = tempfile::tempdir().unwrap();
        let mut source = Vault::empty(MASTER).unwrap();
        source.add_login("Base", "", "", "fictitious-only").unwrap();
        let mut session = Session::default();
        session
            .create(&folder.path().join("initial.eyrax"), MASTER)
            .unwrap();
        let copy = folder.path().join("copy.eyrax");
        checkpoint(session.vault.as_mut().unwrap(), &source, [1; 16], &copy);
        let review = session.prepare_resolution(&copy, MASTER).unwrap();
        session.cancel_resolution(&review.id);
        assert!(session.resolution_plan.is_none());
        session.prepare_resolution(&copy, MASTER).unwrap();
        session.suspend().unwrap();
        assert!(session.resolution_plan.is_none());
        session.resume(MASTER).unwrap();
        session.prepare_resolution(&copy, MASTER).unwrap();
        session.lock(true).unwrap();
        assert!(session.resolution_plan.is_none());
    }

    fn checkpoint(vault: &mut Vault, remote: &Vault, id: [u8; 16], destination: &Path) {
        let context = OperationContext {
            vault_id: id,
            device_id: [2; 16],
            operation_id: [3; 16],
            base_revision: 0,
        };
        let envelope = remote.seal_sync_snapshot(&[7; 32], &context).unwrap();
        let body=serde_json::to_vec(&serde_json::json!({"operations":[{"deviceId":"02020202-0202-0202-0202-020202020202","revision":1,"push":{"operationId":"03030303-0303-0303-0303-030303030303","baseRevision":0,"envelope":data_encoding::BASE64.encode(&envelope)}}],"nextCursor":null})).unwrap();
        vault
            .apply_sync_response(&[7; 32], id, (0, 0), 1, &body, destination)
            .unwrap();
    }

    #[test]
    fn compares_both_branches_trash_and_secrets_without_exposing_or_applying_them() {
        let folder = tempfile::tempdir().unwrap();
        let mut remote = Vault::empty(MASTER).unwrap();
        for index in 1..=4 {
            remote
                .add_login(
                    &format!("Común {index}"),
                    "demo",
                    "https://example.invalid",
                    &format!("fictitious-common-secret-{index}"),
                )
                .unwrap();
        }
        let mut session = Session::default();
        session
            .create(&folder.path().join("initial.eyrax"), MASTER)
            .unwrap();
        let common = folder.path().join("common.eyrax");
        checkpoint(session.vault.as_mut().unwrap(), &remote, [1; 16], &common);
        let unchanged = session.compare_snapshot(&common, MASTER).unwrap();
        assert!(unchanged
            .rows
            .iter()
            .all(|row| !row.changed && row.password_changed == Some(false)));
        let mut other = Vault::open(&common, MASTER).unwrap();
        other
            .confirm(
                other
                    .propose_replacement(
                        1,
                        zeroize::Zeroizing::new("fictitious-remote-new-secret".to_owned()),
                    )
                    .unwrap(),
            )
            .unwrap();
        other
            .edit_login_details(2, ["Título remoto", "demo", "https://example.invalid"])
            .unwrap();
        let remote_only = other
            .add_login("Solo copia", "demo", "", "fictitious-remote-only-secret")
            .unwrap();
        other
            .set_totp(
                3,
                eyrax_vault::totp::Settings::from_base32(
                    "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
                    eyrax_vault::totp::Algorithm::Sha1,
                    eyrax_vault::totp::Digits::Six,
                )
                .unwrap(),
            )
            .unwrap();
        let path = folder.path().join("copy.eyrax");
        other.save_new(&path).unwrap();
        session
            .edit(1, ["Título local", "demo", "https://example.invalid"])
            .unwrap();
        let local_only = session
            .add_login("Solo local", "demo", "", "fictitious-local-only-secret")
            .unwrap();
        session.remove(2).unwrap();
        session.replace(1, "fictitious-pending-secret").unwrap();
        let before = serde_json::to_value(session.summary().unwrap()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let compared = session.compare_snapshot(&path, MASTER).unwrap();
        assert_eq!(compared.rows.len(), 6);
        assert!(compared.copy_has_local_changes);
        let row = |id| compared.rows.iter().find(|row| row.id == id).unwrap();
        assert!(row(1).changed);
        assert_eq!(row(1).password_changed, Some(true));
        assert!(row(2).local.as_ref().unwrap().trashed);
        assert!(!row(2).copy.as_ref().unwrap().trashed);
        assert!(row(3).changed);
        assert_eq!(row(3).password_changed, Some(false));
        assert!(!row(4).changed);
        assert!(row(local_only).copy.is_none());
        assert!(row(remote_only).local.is_none());
        let output = serde_json::to_string(&compared).unwrap();
        for secret in [
            "fictitious-common-secret",
            "fictitious-remote-new-secret",
            "fictitious-local-only-secret",
            "fictitious-remote-only-secret",
            "fictitious-pending-secret",
            "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        ] {
            assert!(!output.contains(secret));
        }
        assert!(session
            .compare_snapshot(&path, b"incorrect-fictitious-master")
            .is_err());
        let mut unrelated = Vault::empty(MASTER).unwrap();
        let unrelated_path = folder.path().join("unrelated.eyrax");
        checkpoint(&mut unrelated, &remote, [9; 16], &unrelated_path);
        assert!(matches!(
            session.compare_snapshot(&unrelated_path, MASTER),
            Err(SessionError::SyncConflict)
        ));
        assert_eq!(
            serde_json::to_value(session.summary().unwrap()).unwrap(),
            before
        );
        assert!(session.pending.is_some());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
}
