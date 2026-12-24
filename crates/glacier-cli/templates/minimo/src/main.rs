use glacier_ui::{GlacierDaemon, iced::Result};

fn main() -> Result {
    GlacierDaemon::new()
        .compiled_views(glacier_ui::compiled_views!())
        .run()
}
