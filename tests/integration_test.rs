// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-app-runtime (AAA pattern).

use sigmaos_app_runtime::{
    AppManifest, Capability, ProcessState, ResourceLimits, RuntimeError, RuntimeManager,
};

fn manifest(id: &str) -> AppManifest {
    AppManifest::new(id, format!("App {id}"), "/usr/bin/app").unwrap()
}

#[test]
fn register_rejects_invalid_resource_limits() {
    // Arrange
    let mut mgr = RuntimeManager::new();
    let mut m = manifest("org.sigma.bad");
    m.limits = ResourceLimits {
        memory_mb: 0,
        ..ResourceLimits::default()
    };

    // Act
    let result = mgr.register(m);

    // Assert
    assert_eq!(
        result.unwrap_err(),
        RuntimeError::InvalidMemoryLimit("must be > 0".into())
    );
    assert!(mgr.state("org.sigma.bad").is_none());
}

#[test]
fn register_rejects_cpu_percent_out_of_range() {
    // Arrange
    let mut mgr = RuntimeManager::new();
    let mut m = manifest("org.sigma.badcpu");
    m.limits.cpu_percent = 401;

    // Act & Assert
    assert!(matches!(
        mgr.register(m),
        Err(RuntimeError::InvalidCpuLimit(_))
    ));
}

#[test]
fn custom_capability_roundtrip_and_display() {
    // Arrange
    let mut m = manifest("org.sigma.custom");

    // Act
    m.grant(Capability::Custom("telemetry".into())).unwrap();

    // Assert
    assert!(m.has_capability(&Capability::Custom("telemetry".into())));
    assert!(!m.has_capability(&Capability::Custom("other".into())));
    assert_eq!(
        Capability::Custom("telemetry".into()).to_string(),
        "custom:telemetry"
    );
}

#[test]
fn environment_variables_are_stored_on_manifest() {
    // Arrange
    let mut m = manifest("org.sigma.env");

    // Act
    m.env.insert("SIGMAOS_THEME".into(), "mocha".into());

    // Assert
    assert_eq!(
        m.env.get("SIGMAOS_THEME").map(String::as_str),
        Some("mocha")
    );
}

#[test]
fn restart_lifecycle_stop_then_start() {
    // Arrange
    let mut mgr = RuntimeManager::new();
    mgr.register(manifest("org.sigma.app")).unwrap();
    mgr.start("org.sigma.app").unwrap();

    // Act
    mgr.stop("org.sigma.app").unwrap();
    mgr.start("org.sigma.app").unwrap();

    // Assert
    assert_eq!(mgr.state("org.sigma.app"), Some(ProcessState::Running));
    assert_eq!(mgr.running_count(), 1);
}

#[test]
fn running_count_tracks_multiple_apps() {
    // Arrange
    let mut mgr = RuntimeManager::new();
    mgr.register(manifest("org.sigma.a")).unwrap();
    mgr.register(manifest("org.sigma.b")).unwrap();
    mgr.register(manifest("org.sigma.c")).unwrap();

    // Act
    mgr.start("org.sigma.a").unwrap();
    mgr.start("org.sigma.b").unwrap();

    // Assert
    assert_eq!(mgr.running_count(), 2);
    assert_eq!(mgr.list_apps().len(), 3);
}

#[test]
fn permission_denied_error_carries_app_and_capability() {
    // Arrange
    let mut mgr = RuntimeManager::new();
    mgr.register(manifest("org.sigma.locked")).unwrap();

    // Act
    let err = mgr
        .check_permission("org.sigma.locked", &Capability::Camera)
        .unwrap_err();

    // Assert
    assert_eq!(
        err,
        RuntimeError::PermissionDenied {
            app: "org.sigma.locked".into(),
            cap: "camera".into(),
        }
    );
}

#[test]
fn dbus_activation_name_is_optional_metadata() {
    // Arrange
    let mut m = manifest("org.sigma.dbus");

    // Act
    m.dbus_name = Some("org.sigma.Service".into());

    // Assert
    assert_eq!(m.dbus_name.as_deref(), Some("org.sigma.Service"));
}
