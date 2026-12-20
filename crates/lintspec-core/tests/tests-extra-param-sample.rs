#![cfg(feature = "solar")]
use lintspec_core::lint::ValidationOptions;
use miette::GraphicalTheme;

mod common;
use common::*;

#[test]
fn test_extra_param() {
    let _ = miette::set_hook(Box::new(|_| {
        Box::new(
            miette::MietteHandlerOpts::new()
                .graphical_theme(GraphicalTheme::none())
                .build(),
        )
    }));
    insta::assert_snapshot!(snapshot_content(
        "./test-data/ExtraParamSample.sol",
        &ValidationOptions::builder().inheritdoc(false).build(),
        true,
        false
    ));
}
