// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The seed half of crates/eyves-core/tests/cfg_model_read.csv: build `cfg_model.csv`'s
// `network` shape, hand it to `godecode::Decode`, write it back out. The *builders* are in
// `<group>.rs`; what these impls add is only the dispatch, so a seed is the same value the
// Go oracle put in `modelBuild(name, seed)` and not a document decoded by the decoder that
// the corpus is meant to be testing.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

use super::seed::Seed;
use super::network::*;

impl Seed for VPC {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_vpc()),
            "full" => Some(full_vpc()),
            "omit" => Some(omit_vpc()),
            "lit" => Some(lit_vpc()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for VPCHostStatus {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_vpc_host_status()),
            "full" => Some(full_vpc_host_status()),
            "omit" => Some(omit_vpc_host_status()),
            "lit" => Some(lit_vpc_host_status()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for VPCHostOverlay {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_vpc_host_overlay()),
            "full" => Some(full_vpc_host_overlay()),
            "omit" => Some(omit_vpc_host_overlay()),
            "lit" => Some(lit_vpc_host_overlay()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for VPCSubnet {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_vpc_subnet()),
            "full" => Some(full_vpc_subnet()),
            "omit" => Some(omit_vpc_subnet()),
            "lit" => Some(lit_vpc_subnet()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for IPGroup {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ip_group()),
            "full" => Some(full_ip_group()),
            "omit" => Some(omit_ip_group()),
            "lit" => Some(lit_ip_group()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for IPSegment {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ip_segment()),
            "full" => Some(full_ip_segment()),
            "omit" => Some(omit_ip_segment()),
            "lit" => Some(lit_ip_segment()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for IPPoolGroup {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ip_pool_group()),
            "full" => Some(full_ip_pool_group()),
            "omit" => Some(omit_ip_pool_group()),
            "lit" => Some(lit_ip_pool_group()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SSLConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ssl_config()),
            "full" => Some(full_ssl_config()),
            "omit" => Some(omit_ssl_config()),
            "lit" => Some(lit_ssl_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for OVNExternalConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ovn_external_config()),
            "full" => Some(full_ovn_external_config()),
            "omit" => Some(omit_ovn_external_config()),
            "lit" => Some(lit_ovn_external_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for OVNExternalHostSpec {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ovn_external_host_spec()),
            "full" => Some(full_ovn_external_host_spec()),
            "omit" => Some(omit_ovn_external_host_spec()),
            "lit" => Some(lit_ovn_external_host_spec()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for OVNExternalHostRoute {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ovn_external_host_route()),
            "full" => Some(full_ovn_external_host_route()),
            "omit" => Some(omit_ovn_external_host_route()),
            "lit" => Some(lit_ovn_external_host_route()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SecGroup {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_sec_group()),
            "full" => Some(full_sec_group()),
            "omit" => Some(omit_sec_group()),
            "lit" => Some(lit_sec_group()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SecGroupRule {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_sec_group_rule()),
            "full" => Some(full_sec_group_rule()),
            "omit" => Some(omit_sec_group_rule()),
            "lit" => Some(lit_sec_group_rule()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}
