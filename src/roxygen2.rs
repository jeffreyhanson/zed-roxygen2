use zed_extension_api::{self as zed, Result};

struct Roxygen2Extension;

impl zed::Extension for Roxygen2Extension {
    fn new() -> Self {
        Self
    }
}

zed::register_extension!(Roxygen2Extension);
