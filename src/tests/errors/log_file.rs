use std::path::PathBuf;

use miette::GraphicalReportHandler;

use crate::{log_file::errors, testing::constants::STR_TEST};

#[test]
fn log_file_rolling() {
    let actual = {
        let error = errors::Rolling {
            path: PathBuf::from(STR_TEST).into_boxed_path(),
            reason: STR_TEST.to_owned(),
        };
        let mut result = String::new();
        let _ignore = GraphicalReportHandler::default()
            .with_show_related_as_nested(true)
            .render_report(&mut result, &error);
        result
    };

    insta::assert_snapshot!(actual);
}
