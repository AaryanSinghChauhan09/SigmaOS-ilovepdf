// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_ilovepdf::ComponentRegistry;

#[test]
fn ilovepdf_registry_registers_and_rejects_empty() {
    // Arrange
    let mut reg = ComponentRegistry::new();

    // Act
    let bad = reg.register("", "bad");
    reg.register("merge-pdf", "Merge PDF").expect("register");

    // Assert
    assert!(bad.is_err());
    assert!(reg.get("merge-pdf").is_some());
}
