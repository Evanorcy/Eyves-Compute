// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The seed half of crates/eyves-core/tests/cfg_model_read.csv: build `cfg_model.csv`'s
// `document` shape, hand it to `godecode::Decode`, write it back out. The *builders* are in
// `<group>.rs`; what these impls add is only the dispatch, so a seed is the same value the
// Go oracle put in `modelBuild(name, seed)` and not a document decoded by the decoder that
// the corpus is meant to be testing.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

use super::seed::Seed;
use super::document::*;

impl Seed for EyvescloudConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_eyvescloud_config()),
            "full" => Some(full_eyvescloud_config()),
            "omit" => Some(omit_eyvescloud_config()),
            "lit" => Some(lit_eyvescloud_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for UpdateSource {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_update_source()),
            "full" => Some(full_update_source()),
            "omit" => Some(omit_update_source()),
            "lit" => Some(lit_update_source()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for APIRateLimitConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_api_rate_limit_config()),
            "full" => Some(full_api_rate_limit_config()),
            "omit" => Some(omit_api_rate_limit_config()),
            "lit" => Some(lit_api_rate_limit_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for ScheduledAction {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_scheduled_action()),
            "full" => Some(full_scheduled_action()),
            "omit" => Some(omit_scheduled_action()),
            "lit" => Some(lit_scheduled_action()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for WebhookSubscription {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_webhook_subscription()),
            "full" => Some(full_webhook_subscription()),
            "omit" => Some(omit_webhook_subscription()),
            "lit" => Some(lit_webhook_subscription()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for KSMTuningConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ksm_tuning_config()),
            "full" => Some(full_ksm_tuning_config()),
            "omit" => Some(omit_ksm_tuning_config()),
            "lit" => Some(lit_ksm_tuning_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}
