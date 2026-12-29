//! Cinder: volumes, snapshots, backups.

use super::*;

/// Where a volume is attached (server and device), names resolved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VolumeAttachment {
    pub server_id: String,
    pub server_name: Option<String>,
    pub device: Option<String>,
}

/// A row of the Volumes list (Cinder v3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Volume {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub size_gb: i64,
    pub status: String,
    pub volume_type: Option<String>,
    pub attachments: Vec<VolumeAttachment>,
    pub availability_zone: Option<String>,
    pub bootable: bool,
    pub encrypted: bool,
    /// The image metadata has `os_secure_boot=required`: Nova boots it with Secure Boot.
    #[serde(default)]
    pub secure_boot: bool,
    /// Secure Boot also needs `hw_machine_type=q35` set: the disk is x86_64 (or doesn't say)
    /// and its machine type isn't a q35 one already.
    #[serde(default)]
    pub needs_q35: bool,
    /// Cinder volume metadata.
    #[serde(default)]
    pub metadata: Vec<(String, String)>,
    /// The offer to another project while the volume is `awaiting-transfer`: the transfer's ID
    /// and name (the ID again when unnamed). `None` otherwise, or when transfers can't be listed.
    #[serde(default)]
    pub transfer: Option<Ref>,
}

impl Volume {
    /// Offered to another project and not accepted yet.
    pub fn awaiting_transfer(&self) -> bool {
        self.status.eq_ignore_ascii_case("awaiting-transfer")
    }
}

/// A row of the Volume Snapshots list (Cinder v3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub size_gb: i64,
    pub status: String,
    pub volume_id: String,
    pub volume_name: Option<String>,
    pub created: String,
    /// Cinder snapshot metadata.
    #[serde(default)]
    pub metadata: Vec<(String, String)>,
}

/// A row of Volumes › Backups (Cinder).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackupRow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub size_gb: i64,
    /// The volume it was taken of; the name falls back to the ID (deleted or unlisted).
    pub volume: Ref,
    /// `true` for an incremental backup (`is_incremental`).
    pub incremental: bool,
    /// Swift container holding the data (`None` with other backends).
    pub container: Option<String>,
    /// Source snapshot, when the backup was made from one.
    pub snapshot_id: Option<String>,
    pub availability_zone: Option<String>,
    /// Why the backup failed (`fail_reason`), if it did.
    pub fail_reason: Option<String>,
    pub created: String,
}
