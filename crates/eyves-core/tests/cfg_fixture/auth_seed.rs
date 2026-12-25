// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The seed half of crates/eyves-core/tests/cfg_model_read.csv: build `cfg_model.csv`'s
// `auth` shape, hand it to `godecode::Decode`, write it back out. The *builders* are in
// `<group>.rs`; what these impls add is only the dispatch, so a seed is the same value the
// Go oracle put in `modelBuild(name, seed)` and not a document decoded by the decoder that
// the corpus is meant to be testing.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

use super::seed::Seed;
use super::auth::*;

impl Seed for AdminAccount {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_admin_account()),
            "full" => Some(full_admin_account()),
            "omit" => Some(omit_admin_account()),
            "lit" => Some(lit_admin_account()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SubUser {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_sub_user()),
            "full" => Some(full_sub_user()),
            "omit" => Some(omit_sub_user()),
            "lit" => Some(lit_sub_user()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for ApiKeyConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_api_key_config()),
            "full" => Some(full_api_key_config()),
            "omit" => Some(omit_api_key_config()),
            "lit" => Some(lit_api_key_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SSHKey {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ssh_key()),
            "full" => Some(full_ssh_key()),
            "omit" => Some(omit_ssh_key()),
            "lit" => Some(lit_ssh_key()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PanelAccessPolicy {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_panel_access_policy()),
            "full" => Some(full_panel_access_policy()),
            "omit" => Some(omit_panel_access_policy()),
            "lit" => Some(lit_panel_access_policy()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for Tenant {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_tenant()),
            "full" => Some(full_tenant()),
            "omit" => Some(omit_tenant()),
            "lit" => Some(lit_tenant()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for ResourcePackage {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_resource_package()),
            "full" => Some(full_resource_package()),
            "omit" => Some(omit_resource_package()),
            "lit" => Some(lit_resource_package()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}
