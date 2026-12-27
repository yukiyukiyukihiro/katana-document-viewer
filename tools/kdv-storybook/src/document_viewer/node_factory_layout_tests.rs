use super::KucNodeFactory;

#[test]
fn width_measurement_failure_is_preserved_for_the_adapter() {
    let factory = KucNodeFactory::new(&[], 100);
    assert!(!factory.measured_advance_fits(Err("font error".into()), 100.0));
    assert_eq!(
        factory.take_measurement_error().as_deref(),
        Some("font error")
    );
    assert_eq!(factory.take_measurement_error(), None);
    assert!(!factory.measured_advance_fits(Ok(f32::NAN), 100.0));
    assert_eq!(
        factory.take_measurement_error().as_deref(),
        Some("KUC body width is not finite")
    );
    assert!(factory.measured_advance_fits(Ok(90.0), 100.0));
    assert!(!factory.measured_advance_fits(Ok(101.0), 100.0));
}
