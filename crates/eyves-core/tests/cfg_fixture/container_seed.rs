// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The seed half of crates/eyves-core/tests/cfg_model_read.csv: build `cfg_model.csv`'s
// `container` shape, hand it to `godecode::Decode`, write it back out. The *builders* are in
// `<group>.rs`; what these impls add is only the dispatch, so a seed is the same value the
// Go oracle put in `modelBuild(name, seed)` and not a document decoded by the decoder that
// the corpus is meant to be testing.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

use super::seed::Seed;
use super::container::*;

impl Seed for Container {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_container()),
            "full" => Some(full_container()),
            "omit" => Some(omit_container()),
            "lit" => Some(lit_container()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PortMapping {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_port_mapping()),
            "full" => Some(full_port_mapping()),
            "omit" => Some(omit_port_mapping()),
            "lit" => Some(lit_port_mapping()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for FirewallRule {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_firewall_rule()),
            "full" => Some(full_firewall_rule()),
            "omit" => Some(omit_firewall_rule()),
            "lit" => Some(lit_firewall_rule()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PublicIPv4Assignment {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_public_i_pv4_assignment()),
            "full" => Some(full_public_i_pv4_assignment()),
            "omit" => Some(omit_public_i_pv4_assignment()),
            "lit" => Some(lit_public_i_pv4_assignment()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for IPv6Assignment {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_i_pv6_assignment()),
            "full" => Some(full_i_pv6_assignment()),
            "omit" => Some(omit_i_pv6_assignment()),
            "lit" => Some(lit_i_pv6_assignment()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PublicIPv6Prefix {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_public_i_pv6_prefix()),
            "full" => Some(full_public_i_pv6_prefix()),
            "omit" => Some(omit_public_i_pv6_prefix()),
            "lit" => Some(lit_public_i_pv6_prefix()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for DiskOptions {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_disk_options()),
            "full" => Some(full_disk_options()),
            "omit" => Some(omit_disk_options()),
            "lit" => Some(lit_disk_options()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for Snapshot {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_snapshot()),
            "full" => Some(full_snapshot()),
            "omit" => Some(omit_snapshot()),
            "lit" => Some(lit_snapshot()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SnapshotVolumeRef {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_snapshot_volume_ref()),
            "full" => Some(full_snapshot_volume_ref()),
            "omit" => Some(omit_snapshot_volume_ref()),
            "lit" => Some(lit_snapshot_volume_ref()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for ContainerVPCNIC {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_container_vpcnic()),
            "full" => Some(full_container_vpcnic()),
            "omit" => Some(omit_container_vpcnic()),
            "lit" => Some(lit_container_vpcnic()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}
