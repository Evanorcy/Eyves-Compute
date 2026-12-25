// SPDX-License-Identifier: Apache-2.0
// GENERATED from the upstream AST by /tmp/eyves-impl/tools/gen_cfg_model.py, which is gone (RT-52).
// What replaces its `--check` half is committed: `tools/oracles/cfgschema` compares every field,
// JSON key, `omitempty` flag and `file.go:line` citation in this tree against the pinned upstream
// source, row for row (RT-53), and `tools/oracles/citeaudit` does the range half for every other Go
// citation in the workspace. Do not edit a field, a JSON key or an omitempty flag by hand — the
// corpora are replayed against these declarations, so a change means re-running both halves.
//
// Fixture builders behind crates/eyves-core/tests/cfg_model.csv. The same shapes the Go
// oracle builds in refbackend/internal/config/rustoracle_model_build_*.go, from the same
// baked literals. One table used to emit both halves, which is what made the pair trustworthy; since
// the generator is gone the agreement is proved from the other side instead — the Go oracle's
// answers are replayed against these constructors, and `tools/oracles/cfgschema` checks the
// declarations.

//! `container.rs`'s structs in every shape that needs a named constructor.

use eyves_core::cfg_model::*;

use std::collections::BTreeMap;

/// `Container` as `cfg_model.csv`'s `empty` row describes it (`config.go:154`).
pub fn empty_container() -> Container {
    Container {
        public_ipv4s: Some(Vec::new()),
        ipv6_addresses: Some(Vec::new()),
        vpc_nics: Some(Vec::new()),
        port_mappings: Some(Vec::new()),
        firewall_rules: Some(Vec::new()),
        allowed_image_ids: Some(Vec::new()),
        data_volume_ids: Some(Vec::new()),
        ssh_key_ids: Some(Vec::new()),
        sec_group_ids: Some(Vec::new()),
        tags: Some(BTreeMap::new()),
        ..Default::default()
    }
}

/// `Container` as `cfg_model.csv`'s `full` row describes it (`config.go:154`).
pub fn full_container() -> Container {
    Container {
        id: 7,
        uuid: "uuid\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        node_local_id: 11,
        virtualization: "virtualization\x7f\x01<>&\"\\\té\n".to_string(),
        lxc_name: "lxc_name\x7f\x01<>&\"\\\té\n".to_string(),
        kvm_name: "kvm_name\x7f\x01<>&\"\\\té\n".to_string(),
        disk_image: "disk_image\x7f\x01<>&\"\\\té\n".to_string(),
        storage_pool_id: "storage_pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        storage_path: "storage_path\x7f\x01<>&\"\\\té\n".to_string(),
        mac_address: "mac_address\x7f\x01<>&\"\\\té\n".to_string(),
        template: "template\x7f\x01<>&\"\\\té\n".to_string(),
        vcpu: -1.25,
        cpu_percent: 21,
        ram_mb: -16,
        disk_gb: 1.5,
        data_disk_gb: -1.25,
        data_disk_mount_path: "data_disk_mount_path\x7f\x01<>&\"\\\té\n".to_string(),
        network_bw_mbps: -20,
        network_down_mbps: 27,
        network_up_mbps: 28,
        monthly_traffic_gb: 29,
        traffic_mode: "traffic_mode\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_in_gb: 31,
        traffic_out_gb: 32,
        traffic_used_rx: 33,
        traffic_used_tx: -28,
        traffic_reset_date: "traffic_reset_date\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_bill_type: "traffic_bill_type\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_cycle_start: "traffic_cycle_start\x7f\x01<>&\"\\\té\n".to_string(),
        io_speed_mbps: -32,
        io_read_mbps: 39,
        io_write_mbps: 40,
        disk_options: super::container::full_disk_options(),
        data_disk_options: super::container::full_disk_options(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        suspended: true,
        suspended_at: "suspended_at\x7f\x01<>&\"\\\té\n".to_string(),
        suspended_reason: "suspended_reason\x7f\x01<>&\"\\\té\n".to_string(),
        restore_on_host_boot: true,
        auto_start: false,
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_mode: "lan_ipv4_mode\x7f\x01<>&\"\\\té\n".to_string(),
        lan_interface: "lan_interface\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_address: "lan_ipv4_address\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_prefix_len: 53,
        lan_ipv4_gateway: "lan_ipv4_gateway\x7f\x01<>&\"\\\té\n".to_string(),
        public_ipv4s: Some(vec![super::container::full_public_i_pv4_assignment(), super::container::full_public_i_pv4_assignment(), super::container::full_public_i_pv4_assignment()]),
        ipv6: "ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_prefix_len: 57,
        ipv6_interface: "ipv6_interface\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_addresses: Some(vec![super::container::full_i_pv6_assignment(), super::container::full_i_pv6_assignment(), super::container::full_i_pv6_assignment()]),
        vpc_id: "vpc_id\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_ipv4: "vpc_ipv4\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_ipv6: "vpc_ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_mac: "vpc_mac\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_nics: Some(vec![super::container::full_container_vpcnic(), super::container::full_container_vpcnic(), super::container::full_container_vpcnic()]),
        vnc_port: 65,
        vnc_password: "vnc_password\x7f\x01<>&\"\\\té\n".to_string(),
        ssh_port: 67,
        ssh_password: "ssh_password\x7f\x01<>&\"\\\té\n".to_string(),
        ssh_host_key: "ssh_host_key\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_boot_order: "hvm_boot_order\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_nic_driver: "hvm_nic_driver\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_vnc_keymap: "hvm_vnc_keymap\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_acceleration: "hvm_acceleration\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_enable_tuntap: true,
        hvm_enable_ppp: false,
        port_mappings: Some(vec![super::container::full_port_mapping(), super::container::full_port_mapping(), super::container::full_port_mapping()]),
        port_mapping_limit: 77,
        firewall_enabled: false,
        firewall_default_action: "firewall_default_action\x7f\x01<>&\"\\\té\n".to_string(),
        firewall_rules: Some(vec![super::container::full_firewall_rule(), super::container::full_firewall_rule(), super::container::full_firewall_rule()]),
        allowed_image_ids: Some(vec!["allowed_image_ids\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids2\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        image_limit_configured: true,
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_limit: 84,
        backup_limit: 85,
        cpu_policy_id: "cpu_policy_id\x7f\x01<>&\"\\\té\n".to_string(),
        bandwidth_policy_id: "bandwidth_policy_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        expires_at: "expires_at\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_enabled: false,
        snapshot_schedule_interval_hours: 91,
        snapshot_schedule_time: "snapshot_schedule_time\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_last_run: "snapshot_schedule_last_run\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_next_run: "snapshot_schedule_next_run\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_created_by: "snapshot_schedule_created_by\x7f\x01<>&\"\\\té\n".to_string(),
        policy_blocked: false,
        policy_blocked_reason: "policy_blocked_reason\x7f\x01<>&\"\\\té\n".to_string(),
        policy_blocked_at: "policy_blocked_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_sub_user_id: "owner_sub_user_id\x7f\x01<>&\"\\\té\n".to_string(),
        owner_username: "owner_username\x7f\x01<>&\"\\\té\n".to_string(),
        recycled_at: "recycled_at\x7f\x01<>&\"\\\té\n".to_string(),
        recycle_claim: "recycle_claim\x7f\x01<>&\"\\\té\n".to_string(),
        cloud_init_user_data: "cloud_init_user_data\x7f\x01<>&\"\\\té\n".to_string(),
        rescue_enabled: true,
        rescue_iso_id: "rescue_iso_id\x7f\x01<>&\"\\\té\n".to_string(),
        rescue_iso_path: "rescue_iso_path\x7f\x01<>&\"\\\té\n".to_string(),
        optional_iso_id: "optional_iso_id\x7f\x01<>&\"\\\té\n".to_string(),
        optional_iso_path: "optional_iso_path\x7f\x01<>&\"\\\té\n".to_string(),
        remark: "remark\x7f\x01<>&\"\\\té\n".to_string(),
        locked: true,
        root_volume_id: "root_volume_id\x7f\x01<>&\"\\\té\n".to_string(),
        data_volume_ids: Some(vec!["data_volume_ids\x7f\x01<>&\"\\\té\n".to_string(), "data_volume_ids2\x7f\x01<>&\"\\\té\n".to_string(), "data_volume_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        ssh_key_ids: Some(vec!["ssh_key_ids\x7f\x01<>&\"\\\té\n".to_string(), "ssh_key_ids2\x7f\x01<>&\"\\\té\n".to_string(), "ssh_key_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        sec_group_ids: Some(vec!["sec_group_ids\x7f\x01<>&\"\\\té\n".to_string(), "sec_group_ids2\x7f\x01<>&\"\\\té\n".to_string(), "sec_group_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        tags: Some(BTreeMap::from([("a".to_string(), "tags\x7f\x01<>&\"\\\té\n".to_string()), ("Z".to_string(), "tags\x7f\x01<>&\"\\\té\n".to_string()), ("<b>".to_string(), "tags\x7f\x01<>&\"\\\té\n".to_string())])),
        ddns_enabled: true,
        ddns_record: "ddns_record\x7f\x01<>&\"\\\té\n".to_string(),
        access_code: "access_code\x7f\x01<>&\"\\\té\n".to_string(),
        access_code_password: "access_code_password\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Container` as `cfg_model.csv`'s `omit` row describes it (`config.go:154`).
pub fn omit_container() -> Container {
    Container {
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        node_local_id: 11,
        virtualization: "virtualization\x7f\x01<>&\"\\\té\n".to_string(),
        lxc_name: "lxc_name\x7f\x01<>&\"\\\té\n".to_string(),
        kvm_name: "kvm_name\x7f\x01<>&\"\\\té\n".to_string(),
        disk_image: "disk_image\x7f\x01<>&\"\\\té\n".to_string(),
        storage_pool_id: "storage_pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        storage_path: "storage_path\x7f\x01<>&\"\\\té\n".to_string(),
        mac_address: "mac_address\x7f\x01<>&\"\\\té\n".to_string(),
        cpu_percent: 21,
        data_disk_gb: -1.25,
        data_disk_mount_path: "data_disk_mount_path\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_bill_type: "traffic_bill_type\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_cycle_start: "traffic_cycle_start\x7f\x01<>&\"\\\té\n".to_string(),
        disk_options: super::container::full_disk_options(),
        data_disk_options: super::container::full_disk_options(),
        suspended: true,
        suspended_at: "suspended_at\x7f\x01<>&\"\\\té\n".to_string(),
        suspended_reason: "suspended_reason\x7f\x01<>&\"\\\té\n".to_string(),
        restore_on_host_boot: true,
        auto_start: false,
        lan_ipv4_mode: "lan_ipv4_mode\x7f\x01<>&\"\\\té\n".to_string(),
        lan_interface: "lan_interface\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_address: "lan_ipv4_address\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_prefix_len: 53,
        lan_ipv4_gateway: "lan_ipv4_gateway\x7f\x01<>&\"\\\té\n".to_string(),
        public_ipv4s: Some(vec![super::container::full_public_i_pv4_assignment(), super::container::full_public_i_pv4_assignment(), super::container::full_public_i_pv4_assignment()]),
        ipv6_addresses: Some(vec![super::container::full_i_pv6_assignment(), super::container::full_i_pv6_assignment(), super::container::full_i_pv6_assignment()]),
        vpc_id: "vpc_id\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_ipv4: "vpc_ipv4\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_ipv6: "vpc_ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_mac: "vpc_mac\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_nics: Some(vec![super::container::full_container_vpcnic(), super::container::full_container_vpcnic(), super::container::full_container_vpcnic()]),
        vnc_password: "vnc_password\x7f\x01<>&\"\\\té\n".to_string(),
        ssh_host_key: "ssh_host_key\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_boot_order: "hvm_boot_order\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_nic_driver: "hvm_nic_driver\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_vnc_keymap: "hvm_vnc_keymap\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_acceleration: "hvm_acceleration\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_enable_tuntap: true,
        hvm_enable_ppp: false,
        allowed_image_ids: Some(vec!["allowed_image_ids\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids2\x7f\x01<>&\"\\\té\n".to_string(), "allowed_image_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        image_limit_configured: true,
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        cpu_policy_id: "cpu_policy_id\x7f\x01<>&\"\\\té\n".to_string(),
        bandwidth_policy_id: "bandwidth_policy_id\x7f\x01<>&\"\\\té\n".to_string(),
        policy_blocked_reason: "policy_blocked_reason\x7f\x01<>&\"\\\té\n".to_string(),
        policy_blocked_at: "policy_blocked_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_sub_user_id: "owner_sub_user_id\x7f\x01<>&\"\\\té\n".to_string(),
        owner_username: "owner_username\x7f\x01<>&\"\\\té\n".to_string(),
        recycled_at: "recycled_at\x7f\x01<>&\"\\\té\n".to_string(),
        recycle_claim: "recycle_claim\x7f\x01<>&\"\\\té\n".to_string(),
        cloud_init_user_data: "cloud_init_user_data\x7f\x01<>&\"\\\té\n".to_string(),
        rescue_enabled: true,
        rescue_iso_id: "rescue_iso_id\x7f\x01<>&\"\\\té\n".to_string(),
        rescue_iso_path: "rescue_iso_path\x7f\x01<>&\"\\\té\n".to_string(),
        optional_iso_id: "optional_iso_id\x7f\x01<>&\"\\\té\n".to_string(),
        optional_iso_path: "optional_iso_path\x7f\x01<>&\"\\\té\n".to_string(),
        remark: "remark\x7f\x01<>&\"\\\té\n".to_string(),
        locked: true,
        root_volume_id: "root_volume_id\x7f\x01<>&\"\\\té\n".to_string(),
        data_volume_ids: Some(vec!["data_volume_ids\x7f\x01<>&\"\\\té\n".to_string(), "data_volume_ids2\x7f\x01<>&\"\\\té\n".to_string(), "data_volume_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        ssh_key_ids: Some(vec!["ssh_key_ids\x7f\x01<>&\"\\\té\n".to_string(), "ssh_key_ids2\x7f\x01<>&\"\\\té\n".to_string(), "ssh_key_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        sec_group_ids: Some(vec!["sec_group_ids\x7f\x01<>&\"\\\té\n".to_string(), "sec_group_ids2\x7f\x01<>&\"\\\té\n".to_string(), "sec_group_ids3\x7f\x01<>&\"\\\té\n".to_string()]),
        tags: Some(BTreeMap::from([("a".to_string(), "tags\x7f\x01<>&\"\\\té\n".to_string()), ("Z".to_string(), "tags\x7f\x01<>&\"\\\té\n".to_string()), ("<b>".to_string(), "tags\x7f\x01<>&\"\\\té\n".to_string())])),
        ddns_enabled: true,
        ddns_record: "ddns_record\x7f\x01<>&\"\\\té\n".to_string(),
        access_code: "access_code\x7f\x01<>&\"\\\té\n".to_string(),
        access_code_password: "access_code_password\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `Container` as `cfg_model.csv`'s `lit` row describes it (`config.go:154`).
pub fn lit_container() -> Container {
    Container {
        id: 7,
        uuid: "uuid\x7f\x01<>&\"\\\té\n".to_string(),
        name: "name\x7f\x01<>&\"\\\té\n".to_string(),
        node_id: "node_id\x7f\x01<>&\"\\\té\n".to_string(),
        node_local_id: 11,
        virtualization: "virtualization\x7f\x01<>&\"\\\té\n".to_string(),
        lxc_name: "lxc_name\x7f\x01<>&\"\\\té\n".to_string(),
        kvm_name: "kvm_name\x7f\x01<>&\"\\\té\n".to_string(),
        disk_image: "disk_image\x7f\x01<>&\"\\\té\n".to_string(),
        storage_pool_id: "storage_pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        storage_path: "storage_path\x7f\x01<>&\"\\\té\n".to_string(),
        mac_address: "mac_address\x7f\x01<>&\"\\\té\n".to_string(),
        template: "template\x7f\x01<>&\"\\\té\n".to_string(),
        vcpu: -1.25,
        cpu_percent: 21,
        ram_mb: -16,
        disk_gb: 1.5,
        data_disk_gb: -1.25,
        data_disk_mount_path: "data_disk_mount_path\x7f\x01<>&\"\\\té\n".to_string(),
        network_bw_mbps: -20,
        network_down_mbps: 27,
        network_up_mbps: 28,
        monthly_traffic_gb: 29,
        traffic_mode: "traffic_mode\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_in_gb: 31,
        traffic_out_gb: 32,
        traffic_used_rx: 33,
        traffic_used_tx: -28,
        traffic_reset_date: "traffic_reset_date\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_bill_type: "traffic_bill_type\x7f\x01<>&\"\\\té\n".to_string(),
        traffic_cycle_start: "traffic_cycle_start\x7f\x01<>&\"\\\té\n".to_string(),
        io_speed_mbps: -32,
        io_read_mbps: 39,
        io_write_mbps: 40,
        disk_options: super::container::lit_disk_options(),
        data_disk_options: super::container::lit_disk_options(),
        status: "status\x7f\x01<>&\"\\\té\n".to_string(),
        suspended: true,
        suspended_at: "suspended_at\x7f\x01<>&\"\\\té\n".to_string(),
        suspended_reason: "suspended_reason\x7f\x01<>&\"\\\té\n".to_string(),
        restore_on_host_boot: true,
        auto_start: false,
        ip: "ip\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_mode: "lan_ipv4_mode\x7f\x01<>&\"\\\té\n".to_string(),
        lan_interface: "lan_interface\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_address: "lan_ipv4_address\x7f\x01<>&\"\\\té\n".to_string(),
        lan_ipv4_prefix_len: 53,
        lan_ipv4_gateway: "lan_ipv4_gateway\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6: "ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6_prefix_len: 57,
        ipv6_interface: "ipv6_interface\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_id: "vpc_id\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_ipv4: "vpc_ipv4\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_ipv6: "vpc_ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        vpc_mac: "vpc_mac\x7f\x01<>&\"\\\té\n".to_string(),
        vnc_port: 65,
        vnc_password: "vnc_password\x7f\x01<>&\"\\\té\n".to_string(),
        ssh_port: 67,
        ssh_password: "ssh_password\x7f\x01<>&\"\\\té\n".to_string(),
        ssh_host_key: "ssh_host_key\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_boot_order: "hvm_boot_order\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_nic_driver: "hvm_nic_driver\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_vnc_keymap: "hvm_vnc_keymap\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_acceleration: "hvm_acceleration\x7f\x01<>&\"\\\té\n".to_string(),
        hvm_enable_tuntap: true,
        hvm_enable_ppp: false,
        port_mapping_limit: 77,
        firewall_enabled: false,
        firewall_default_action: "firewall_default_action\x7f\x01<>&\"\\\té\n".to_string(),
        image_limit_configured: true,
        tenant: "tenant\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_limit: 84,
        backup_limit: 85,
        cpu_policy_id: "cpu_policy_id\x7f\x01<>&\"\\\té\n".to_string(),
        bandwidth_policy_id: "bandwidth_policy_id\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        expires_at: "expires_at\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_enabled: false,
        snapshot_schedule_interval_hours: 91,
        snapshot_schedule_time: "snapshot_schedule_time\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_last_run: "snapshot_schedule_last_run\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_next_run: "snapshot_schedule_next_run\x7f\x01<>&\"\\\té\n".to_string(),
        snapshot_schedule_created_by: "snapshot_schedule_created_by\x7f\x01<>&\"\\\té\n".to_string(),
        policy_blocked: false,
        policy_blocked_reason: "policy_blocked_reason\x7f\x01<>&\"\\\té\n".to_string(),
        policy_blocked_at: "policy_blocked_at\x7f\x01<>&\"\\\té\n".to_string(),
        owner_sub_user_id: "owner_sub_user_id\x7f\x01<>&\"\\\té\n".to_string(),
        owner_username: "owner_username\x7f\x01<>&\"\\\té\n".to_string(),
        recycled_at: "recycled_at\x7f\x01<>&\"\\\té\n".to_string(),
        recycle_claim: "recycle_claim\x7f\x01<>&\"\\\té\n".to_string(),
        cloud_init_user_data: "cloud_init_user_data\x7f\x01<>&\"\\\té\n".to_string(),
        rescue_enabled: true,
        rescue_iso_id: "rescue_iso_id\x7f\x01<>&\"\\\té\n".to_string(),
        rescue_iso_path: "rescue_iso_path\x7f\x01<>&\"\\\té\n".to_string(),
        optional_iso_id: "optional_iso_id\x7f\x01<>&\"\\\té\n".to_string(),
        optional_iso_path: "optional_iso_path\x7f\x01<>&\"\\\té\n".to_string(),
        remark: "remark\x7f\x01<>&\"\\\té\n".to_string(),
        locked: true,
        root_volume_id: "root_volume_id\x7f\x01<>&\"\\\té\n".to_string(),
        ddns_enabled: true,
        ddns_record: "ddns_record\x7f\x01<>&\"\\\té\n".to_string(),
        access_code: "access_code\x7f\x01<>&\"\\\té\n".to_string(),
        access_code_password: "access_code_password\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PortMapping` as `cfg_model.csv`'s `empty` row describes it (`config.go:30`).
pub fn empty_port_mapping() -> PortMapping {
    PortMapping::default()
}

/// `PortMapping` as `cfg_model.csv`'s `full` row describes it (`config.go:30`).
pub fn full_port_mapping() -> PortMapping {
    PortMapping {
        container_port: 7,
        host_port: 8,
        host_ip: "host_ip\x7f\x01<>&\"\\\té\n".to_string(),
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PortMapping` as `cfg_model.csv`'s `omit` row describes it (`config.go:30`).
pub fn omit_port_mapping() -> PortMapping {
    PortMapping {
        host_ip: "host_ip\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PortMapping` as `cfg_model.csv`'s `lit` row describes it (`config.go:30`).
pub fn lit_port_mapping() -> PortMapping {
    PortMapping {
        container_port: 7,
        host_port: 8,
        host_ip: "host_ip\x7f\x01<>&\"\\\té\n".to_string(),
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `FirewallRule` as `cfg_model.csv`'s `empty` row describes it (`config.go:38`).
pub fn empty_firewall_rule() -> FirewallRule {
    FirewallRule::default()
}

/// `FirewallRule` as `cfg_model.csv`'s `full` row describes it (`config.go:38`).
pub fn full_firewall_rule() -> FirewallRule {
    FirewallRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        network: "network\x7f\x01<>&\"\\\té\n".to_string(),
        direction: "direction\x7f\x01<>&\"\\\té\n".to_string(),
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        port: "port\x7f\x01<>&\"\\\té\n".to_string(),
        source_ip: "source_ip\x7f\x01<>&\"\\\té\n".to_string(),
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: false,
        ..Default::default()
    }
}

/// `FirewallRule` as `cfg_model.csv`'s `omit` row describes it (`config.go:38`).
pub fn omit_firewall_rule() -> FirewallRule {
    FirewallRule {
        network: "network\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `FirewallRule` as `cfg_model.csv`'s `lit` row describes it (`config.go:38`).
pub fn lit_firewall_rule() -> FirewallRule {
    FirewallRule {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        network: "network\x7f\x01<>&\"\\\té\n".to_string(),
        direction: "direction\x7f\x01<>&\"\\\té\n".to_string(),
        protocol: "protocol\x7f\x01<>&\"\\\té\n".to_string(),
        port: "port\x7f\x01<>&\"\\\té\n".to_string(),
        source_ip: "source_ip\x7f\x01<>&\"\\\té\n".to_string(),
        action: "action\x7f\x01<>&\"\\\té\n".to_string(),
        description: "description\x7f\x01<>&\"\\\té\n".to_string(),
        enabled: false,
        ..Default::default()
    }
}

/// `PublicIPv4Assignment` as `cfg_model.csv`'s `empty` row describes it (`config.go:50`).
pub fn empty_public_i_pv4_assignment() -> PublicIPv4Assignment {
    PublicIPv4Assignment::default()
}

/// `PublicIPv4Assignment` as `cfg_model.csv`'s `full` row describes it (`config.go:50`).
pub fn full_public_i_pv4_assignment() -> PublicIPv4Assignment {
    PublicIPv4Assignment {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 9,
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        rdns: "rdns\x7f\x01<>&\"\\\té\n".to_string(),
        locked: false,
        group: "group\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PublicIPv4Assignment` as `cfg_model.csv`'s `omit` row describes it (`config.go:50`).
pub fn omit_public_i_pv4_assignment() -> PublicIPv4Assignment {
    PublicIPv4Assignment {
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 9,
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        rdns: "rdns\x7f\x01<>&\"\\\té\n".to_string(),
        locked: false,
        group: "group\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PublicIPv4Assignment` as `cfg_model.csv`'s `lit` row describes it (`config.go:50`).
pub fn lit_public_i_pv4_assignment() -> PublicIPv4Assignment {
    PublicIPv4Assignment {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 9,
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        rdns: "rdns\x7f\x01<>&\"\\\té\n".to_string(),
        locked: false,
        group: "group\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPv6Assignment` as `cfg_model.csv`'s `empty` row describes it (`config.go:68`).
pub fn empty_i_pv6_assignment() -> IPv6Assignment {
    IPv6Assignment::default()
}

/// `IPv6Assignment` as `cfg_model.csv`'s `full` row describes it (`config.go:68`).
pub fn full_i_pv6_assignment() -> IPv6Assignment {
    IPv6Assignment {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 8,
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        rdns: "rdns\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPv6Assignment` as `cfg_model.csv`'s `omit` row describes it (`config.go:68`).
pub fn omit_i_pv6_assignment() -> IPv6Assignment {
    IPv6Assignment {
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        rdns: "rdns\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `IPv6Assignment` as `cfg_model.csv`'s `lit` row describes it (`config.go:68`).
pub fn lit_i_pv6_assignment() -> IPv6Assignment {
    IPv6Assignment {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 8,
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        rdns: "rdns\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PublicIPv6Prefix` as `cfg_model.csv`'s `empty` row describes it (`config.go:76`).
pub fn empty_public_i_pv6_prefix() -> PublicIPv6Prefix {
    PublicIPv6Prefix::default()
}

/// `PublicIPv6Prefix` as `cfg_model.csv`'s `full` row describes it (`config.go:76`).
pub fn full_public_i_pv6_prefix() -> PublicIPv6Prefix {
    PublicIPv6Prefix {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 9,
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PublicIPv6Prefix` as `cfg_model.csv`'s `omit` row describes it (`config.go:76`).
pub fn omit_public_i_pv6_prefix() -> PublicIPv6Prefix {
    PublicIPv6Prefix {
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `PublicIPv6Prefix` as `cfg_model.csv`'s `lit` row describes it (`config.go:76`).
pub fn lit_public_i_pv6_prefix() -> PublicIPv6Prefix {
    PublicIPv6Prefix {
        address: "address\x7f\x01<>&\"\\\té\n".to_string(),
        prefix: "prefix\x7f\x01<>&\"\\\té\n".to_string(),
        prefix_len: 9,
        interface: "interface\x7f\x01<>&\"\\\té\n".to_string(),
        gateway: "gateway\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `DiskOptions` as `cfg_model.csv`'s `empty` row describes it (`config.go:139`).
pub fn empty_disk_options() -> DiskOptions {
    DiskOptions::default()
}

/// `DiskOptions` as `cfg_model.csv`'s `full` row describes it (`config.go:139`).
pub fn full_disk_options() -> DiskOptions {
    DiskOptions {
        bus: "bus\x7f\x01<>&\"\\\té\n".to_string(),
        cache: "cache\x7f\x01<>&\"\\\té\n".to_string(),
        io: "io\x7f\x01<>&\"\\\té\n".to_string(),
        read_mbps: -4,
        write_mbps: 11,
        read_iops: 12,
        write_iops: 13,
        read_burst_mbps: -8,
        write_burst_mbps: 15,
        read_burst_iops: 16,
        write_burst_iops: 17,
        ..Default::default()
    }
}

/// `DiskOptions` as `cfg_model.csv`'s `omit` row describes it (`config.go:139`).
pub fn omit_disk_options() -> DiskOptions {
    DiskOptions {
        bus: "bus\x7f\x01<>&\"\\\té\n".to_string(),
        cache: "cache\x7f\x01<>&\"\\\té\n".to_string(),
        io: "io\x7f\x01<>&\"\\\té\n".to_string(),
        read_mbps: -4,
        write_mbps: 11,
        read_iops: 12,
        write_iops: 13,
        read_burst_mbps: -8,
        write_burst_mbps: 15,
        read_burst_iops: 16,
        write_burst_iops: 17,
        ..Default::default()
    }
}

/// `DiskOptions` as `cfg_model.csv`'s `lit` row describes it (`config.go:139`).
pub fn lit_disk_options() -> DiskOptions {
    DiskOptions {
        bus: "bus\x7f\x01<>&\"\\\té\n".to_string(),
        cache: "cache\x7f\x01<>&\"\\\té\n".to_string(),
        io: "io\x7f\x01<>&\"\\\té\n".to_string(),
        read_mbps: -4,
        write_mbps: 11,
        read_iops: 12,
        write_iops: 13,
        read_burst_mbps: -8,
        write_burst_mbps: 15,
        read_burst_iops: 16,
        write_burst_iops: 17,
        ..Default::default()
    }
}

/// `Snapshot` as `cfg_model.csv`'s `empty` row describes it (`config.go:1631`).
pub fn empty_snapshot() -> Snapshot {
    Snapshot {
        block_volumes: Some(Vec::new()),
        ..Default::default()
    }
}

/// `Snapshot` as `cfg_model.csv`'s `full` row describes it (`config.go:1631`).
pub fn full_snapshot() -> Snapshot {
    Snapshot {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 8,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        lxc_name: "lxc_name\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        scheduled: true,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: 15,
        block_volumes: Some(vec![super::container::full_snapshot_volume_ref(), super::container::full_snapshot_volume_ref(), super::container::full_snapshot_volume_ref()]),
        ..Default::default()
    }
}

/// `Snapshot` as `cfg_model.csv`'s `omit` row describes it (`config.go:1631`).
pub fn omit_snapshot() -> Snapshot {
    Snapshot {
        block_volumes: Some(vec![super::container::full_snapshot_volume_ref(), super::container::full_snapshot_volume_ref(), super::container::full_snapshot_volume_ref()]),
        ..Default::default()
    }
}

/// `Snapshot` as `cfg_model.csv`'s `lit` row describes it (`config.go:1631`).
pub fn lit_snapshot() -> Snapshot {
    Snapshot {
        id: "id\x7f\x01<>&\"\\\té\n".to_string(),
        container_id: 8,
        container_name: "container_name\x7f\x01<>&\"\\\té\n".to_string(),
        lxc_name: "lxc_name\x7f\x01<>&\"\\\té\n".to_string(),
        created_at: "created_at\x7f\x01<>&\"\\\té\n".to_string(),
        created_by: "created_by\x7f\x01<>&\"\\\té\n".to_string(),
        scheduled: true,
        path: "path\x7f\x01<>&\"\\\té\n".to_string(),
        size_bytes: 15,
        ..Default::default()
    }
}

/// `SnapshotVolumeRef` as `cfg_model.csv`'s `empty` row describes it (`config.go:1650`).
pub fn empty_snapshot_volume_ref() -> SnapshotVolumeRef {
    SnapshotVolumeRef::default()
}

/// `SnapshotVolumeRef` as `cfg_model.csv`'s `full` row describes it (`config.go:1650`).
pub fn full_snapshot_volume_ref() -> SnapshotVolumeRef {
    SnapshotVolumeRef {
        pool_id: "pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        volume_id: "volume_id\x7f\x01<>&\"\\\té\n".to_string(),
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        snap_name: "snap_name\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SnapshotVolumeRef` as `cfg_model.csv`'s `omit` row describes it (`config.go:1650`).
pub fn omit_snapshot_volume_ref() -> SnapshotVolumeRef {
    SnapshotVolumeRef {
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        snap_name: "snap_name\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `SnapshotVolumeRef` as `cfg_model.csv`'s `lit` row describes it (`config.go:1650`).
pub fn lit_snapshot_volume_ref() -> SnapshotVolumeRef {
    SnapshotVolumeRef {
        pool_id: "pool_id\x7f\x01<>&\"\\\té\n".to_string(),
        volume_id: "volume_id\x7f\x01<>&\"\\\té\n".to_string(),
        backend: "backend\x7f\x01<>&\"\\\té\n".to_string(),
        role: "role\x7f\x01<>&\"\\\té\n".to_string(),
        snap_name: "snap_name\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ContainerVPCNIC` as `cfg_model.csv`'s `empty` row describes it (`vpc.go:632`).
pub fn empty_container_vpcnic() -> ContainerVPCNIC {
    ContainerVPCNIC::default()
}

/// `ContainerVPCNIC` as `cfg_model.csv`'s `full` row describes it (`vpc.go:632`).
pub fn full_container_vpcnic() -> ContainerVPCNIC {
    ContainerVPCNIC {
        vpc_id: "vpc_id\x7f\x01<>&\"\\\té\n".to_string(),
        ipv4: "ipv4\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6: "ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        mac: "mac\x7f\x01<>&\"\\\té\n".to_string(),
        slot: 11,
        ..Default::default()
    }
}

/// `ContainerVPCNIC` as `cfg_model.csv`'s `omit` row describes it (`vpc.go:632`).
pub fn omit_container_vpcnic() -> ContainerVPCNIC {
    ContainerVPCNIC {
        ipv6: "ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        ..Default::default()
    }
}

/// `ContainerVPCNIC` as `cfg_model.csv`'s `lit` row describes it (`vpc.go:632`).
pub fn lit_container_vpcnic() -> ContainerVPCNIC {
    ContainerVPCNIC {
        vpc_id: "vpc_id\x7f\x01<>&\"\\\té\n".to_string(),
        ipv4: "ipv4\x7f\x01<>&\"\\\té\n".to_string(),
        ipv6: "ipv6\x7f\x01<>&\"\\\té\n".to_string(),
        mac: "mac\x7f\x01<>&\"\\\té\n".to_string(),
        slot: 11,
        ..Default::default()
    }
}
