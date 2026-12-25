// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The seed half of crates/eyves-core/tests/cfg_model_read.csv: build `cfg_model.csv`'s
// `audit` shape, hand it to `godecode::Decode`, write it back out. The *builders* are in
// `<group>.rs`; what these impls add is only the dispatch, so a seed is the same value the
// Go oracle put in `modelBuild(name, seed)` and not a document decoded by the decoder that
// the corpus is meant to be testing.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

use super::seed::Seed;
use super::audit::*;

impl Seed for AuditLog {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_audit_log()),
            "full" => Some(full_audit_log()),
            "omit" => Some(omit_audit_log()),
            "lit" => Some(lit_audit_log()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SavedTask {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_saved_task()),
            "full" => Some(full_saved_task()),
            "omit" => Some(omit_saved_task()),
            "lit" => Some(lit_saved_task()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SavedLoginLog {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_saved_login_log()),
            "full" => Some(full_saved_login_log()),
            "omit" => Some(omit_saved_login_log()),
            "lit" => Some(lit_saved_login_log()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PolicyCondition {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_policy_condition()),
            "full" => Some(full_policy_condition()),
            "omit" => Some(omit_policy_condition()),
            "lit" => Some(lit_policy_condition()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PolicyRule {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_policy_rule()),
            "full" => Some(full_policy_rule()),
            "omit" => Some(omit_policy_rule()),
            "lit" => Some(lit_policy_rule()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for PolicyTriggerRecord {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_policy_trigger_record()),
            "full" => Some(full_policy_trigger_record()),
            "omit" => Some(omit_policy_trigger_record()),
            "lit" => Some(lit_policy_trigger_record()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for Recipe {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_recipe()),
            "full" => Some(full_recipe()),
            "omit" => Some(omit_recipe()),
            "lit" => Some(lit_recipe()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}
