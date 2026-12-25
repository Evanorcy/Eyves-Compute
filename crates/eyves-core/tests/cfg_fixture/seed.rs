// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.

// `(struct, seed, doc) -> (document, error)`, the two derived columns of cfg_model_read.csv.
//
// A row is one `json.Unmarshal([]byte(doc), &v)` where `v` started life as cfg_model.csv's
// `<seed>` shape for that struct — the same composite literal `modelBuild(name, seed)` builds
// on the Go side, never a document decoded by the code under test — followed by the struct
// written back out. The document is the whole value, not a diff, because `encoding/json`
// merges into whatever the field already held and `nothing changed` is one of the answers.

use eyves_core::cfg_model::*;
use eyves_core::godecode;
use eyves_core::gojson;


/// One generated struct, both as a corpus seed and as a document. The impls are
/// generated from the same table as the `<op>_<type>()` builders in `<group>.rs`, so a seed
/// here and a seed in `modelBuild` can only disagree if the generator disagrees with itself.
pub trait Seed: godecode::Read {
    /// cfg_model.csv's shape behind cfg_model_read.csv's `seed` column.
    fn seed(op: &str) -> Option<Self>;

    /// `json.Marshal` of the target, which is the same writer cfg_model.csv pins.
    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error>;
}

/// One row: `seed` builds the target, `doc` is decoded into it, the result is written back.
/// `None` means this tree has no such struct or seed — a generator drift, not a divergence.
pub fn read(name: &str, seed: &str, doc: &[u8]) -> Option<(Vec<u8>, Option<String>)> {
    match name {
        "EyvescloudConfig" => one::<EyvescloudConfig>(seed, doc),
        "UpdateSource" => one::<UpdateSource>(seed, doc),
        "APIRateLimitConfig" => one::<APIRateLimitConfig>(seed, doc),
        "ScheduledAction" => one::<ScheduledAction>(seed, doc),
        "WebhookSubscription" => one::<WebhookSubscription>(seed, doc),
        "KSMTuningConfig" => one::<KSMTuningConfig>(seed, doc),
        "Container" => one::<Container>(seed, doc),
        "PortMapping" => one::<PortMapping>(seed, doc),
        "FirewallRule" => one::<FirewallRule>(seed, doc),
        "PublicIPv4Assignment" => one::<PublicIPv4Assignment>(seed, doc),
        "IPv6Assignment" => one::<IPv6Assignment>(seed, doc),
        "PublicIPv6Prefix" => one::<PublicIPv6Prefix>(seed, doc),
        "DiskOptions" => one::<DiskOptions>(seed, doc),
        "Snapshot" => one::<Snapshot>(seed, doc),
        "SnapshotVolumeRef" => one::<SnapshotVolumeRef>(seed, doc),
        "ContainerVPCNIC" => one::<ContainerVPCNIC>(seed, doc),
        "VPC" => one::<VPC>(seed, doc),
        "VPCHostStatus" => one::<VPCHostStatus>(seed, doc),
        "VPCHostOverlay" => one::<VPCHostOverlay>(seed, doc),
        "VPCSubnet" => one::<VPCSubnet>(seed, doc),
        "IPGroup" => one::<IPGroup>(seed, doc),
        "IPSegment" => one::<IPSegment>(seed, doc),
        "IPPoolGroup" => one::<IPPoolGroup>(seed, doc),
        "SSLConfig" => one::<SSLConfig>(seed, doc),
        "OVNExternalConfig" => one::<OVNExternalConfig>(seed, doc),
        "OVNExternalHostSpec" => one::<OVNExternalHostSpec>(seed, doc),
        "OVNExternalHostRoute" => one::<OVNExternalHostRoute>(seed, doc),
        "SecGroup" => one::<SecGroup>(seed, doc),
        "SecGroupRule" => one::<SecGroupRule>(seed, doc),
        "Node" => one::<Node>(seed, doc),
        "NodeGroup" => one::<NodeGroup>(seed, doc),
        "Cluster" => one::<Cluster>(seed, doc),
        "Cell" => one::<Cell>(seed, doc),
        "Region" => one::<Region>(seed, doc),
        "PlacementGroup" => one::<PlacementGroup>(seed, doc),
        "Flavor" => one::<Flavor>(seed, doc),
        "ISOFile" => one::<ISOFile>(seed, doc),
        "CustomKVMImage" => one::<CustomKVMImage>(seed, doc),
        "CustomLXCImage" => one::<CustomLXCImage>(seed, doc),
        "StoragePool" => one::<StoragePool>(seed, doc),
        "BackupSettings" => one::<BackupSettings>(seed, doc),
        "InstanceBackupSettings" => one::<InstanceBackupSettings>(seed, doc),
        "RemoteBackupSettings" => one::<RemoteBackupSettings>(seed, doc),
        "BackupRecord" => one::<BackupRecord>(seed, doc),
        "InstanceBackup" => one::<InstanceBackup>(seed, doc),
        "BackupPlan" => one::<BackupPlan>(seed, doc),
        "BackupPlanRun" => one::<BackupPlanRun>(seed, doc),
        "KMSKey" => one::<KMSKey>(seed, doc),
        "KMSKeyVersion" => one::<KMSKeyVersion>(seed, doc),
        "AdminAccount" => one::<AdminAccount>(seed, doc),
        "SubUser" => one::<SubUser>(seed, doc),
        "ApiKeyConfig" => one::<ApiKeyConfig>(seed, doc),
        "SSHKey" => one::<SSHKey>(seed, doc),
        "PanelAccessPolicy" => one::<PanelAccessPolicy>(seed, doc),
        "Tenant" => one::<Tenant>(seed, doc),
        "ResourcePackage" => one::<ResourcePackage>(seed, doc),
        "AuditLog" => one::<AuditLog>(seed, doc),
        "SavedTask" => one::<SavedTask>(seed, doc),
        "SavedLoginLog" => one::<SavedLoginLog>(seed, doc),
        "PolicyCondition" => one::<PolicyCondition>(seed, doc),
        "PolicyRule" => one::<PolicyRule>(seed, doc),
        "PolicyTriggerRecord" => one::<PolicyTriggerRecord>(seed, doc),
        "Recipe" => one::<Recipe>(seed, doc),
        "AlertCondition" => one::<AlertCondition>(seed, doc),
        "AlertConditionReading" => one::<AlertConditionReading>(seed, doc),
        "AlertRule" => one::<AlertRule>(seed, doc),
        "AlertEvent" => one::<AlertEvent>(seed, doc),
        "LoadBalancer" => one::<LoadBalancer>(seed, doc),
        "LBBackend" => one::<LBBackend>(seed, doc),
        "LBHealthCheck" => one::<LBHealthCheck>(seed, doc),
        "NotificationConfig" => one::<NotificationConfig>(seed, doc),
        "SMTPSettings" => one::<SMTPSettings>(seed, doc),
        "DDNSSettings" => one::<DDNSSettings>(seed, doc),
        "RDNSSettings" => one::<RDNSSettings>(seed, doc),
        "MigrationPolicy" => one::<MigrationPolicy>(seed, doc),
        "MigrationRecord" => one::<MigrationRecord>(seed, doc),
        _ => return None,
    }
}

/// The row, for one type. A syntax error leaves the target alone — Go's `checkValid` runs
/// before a single value is stored — so the document column still holds the *seed*, and the
/// error column holds `*SyntaxError`'s text rather than `*UnmarshalTypeError`'s.
fn one<T: Seed>(seed: &str, doc: &[u8]) -> Option<(Vec<u8>, Option<String>)> {
    let mut v = T::seed(seed)?;
    let mut d = match godecode::Decode::new(doc) {
        Ok(d) => d,
        Err(e) => return Some((encode(&v)?, Some(e.to_string()))),
    };
    d.struct_(&mut v);
    Some((encode(&v)?, d.take_error().map(|e| e.to_string())))
}

fn encode<T: Seed>(v: &T) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    v.encode(&mut out).ok().map(|()| out)
}
