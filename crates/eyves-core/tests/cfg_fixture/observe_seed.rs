// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// The seed half of crates/eyves-core/tests/cfg_model_read.csv: build `cfg_model.csv`'s
// `observe` shape, hand it to `godecode::Decode`, write it back out. The *builders* are in
// `<group>.rs`; what these impls add is only the dispatch, so a seed is the same value the
// Go oracle put in `modelBuild(name, seed)` and not a document decoded by the decoder that
// the corpus is meant to be testing.

use eyves_core::cfg_model::*;
use eyves_core::gojson;

use super::seed::Seed;
use super::observe::*;

impl Seed for AlertCondition {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_alert_condition()),
            "full" => Some(full_alert_condition()),
            "omit" => Some(omit_alert_condition()),
            "lit" => Some(lit_alert_condition()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for AlertConditionReading {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_alert_condition_reading()),
            "full" => Some(full_alert_condition_reading()),
            "omit" => Some(omit_alert_condition_reading()),
            "lit" => Some(lit_alert_condition_reading()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for AlertRule {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_alert_rule()),
            "full" => Some(full_alert_rule()),
            "omit" => Some(omit_alert_rule()),
            "lit" => Some(lit_alert_rule()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for AlertEvent {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_alert_event()),
            "full" => Some(full_alert_event()),
            "omit" => Some(omit_alert_event()),
            "lit" => Some(lit_alert_event()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for LoadBalancer {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_load_balancer()),
            "full" => Some(full_load_balancer()),
            "omit" => Some(omit_load_balancer()),
            "lit" => Some(lit_load_balancer()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for LBBackend {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_lb_backend()),
            "full" => Some(full_lb_backend()),
            "omit" => Some(omit_lb_backend()),
            "lit" => Some(lit_lb_backend()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for LBHealthCheck {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_lb_health_check()),
            "full" => Some(full_lb_health_check()),
            "omit" => Some(omit_lb_health_check()),
            "lit" => Some(lit_lb_health_check()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for NotificationConfig {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_notification_config()),
            "full" => Some(full_notification_config()),
            "omit" => Some(omit_notification_config()),
            "lit" => Some(lit_notification_config()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for SMTPSettings {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_smtp_settings()),
            "full" => Some(full_smtp_settings()),
            "omit" => Some(omit_smtp_settings()),
            "lit" => Some(lit_smtp_settings()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for DDNSSettings {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_ddns_settings()),
            "full" => Some(full_ddns_settings()),
            "omit" => Some(omit_ddns_settings()),
            "lit" => Some(lit_ddns_settings()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for RDNSSettings {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_rdns_settings()),
            "full" => Some(full_rdns_settings()),
            "omit" => Some(omit_rdns_settings()),
            "lit" => Some(lit_rdns_settings()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for MigrationPolicy {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_migration_policy()),
            "full" => Some(full_migration_policy()),
            "omit" => Some(omit_migration_policy()),
            "lit" => Some(lit_migration_policy()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}


impl Seed for MigrationRecord {
    fn seed(op: &str) -> Option<Self> {
        match op {
            "zero" => Some(Self::default()),
            "empty" => Some(empty_migration_record()),
            "full" => Some(full_migration_record()),
            "omit" => Some(omit_migration_record()),
            "lit" => Some(lit_migration_record()),
            _ => None,
        }
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<(), gojson::Error> {
        self.write_json(out)
    }
}
