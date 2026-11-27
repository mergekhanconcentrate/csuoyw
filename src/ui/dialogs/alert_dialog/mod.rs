// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Alert creation dialog.
//!
//! Modal dialog for creating price, indicator, and volume alerts.

mod actions;
mod config;
mod dialog;
mod preset;

pub use actions::AlertDialogAction;
pub use config::AlertDialogConfig;
pub use dialog::AlertDialog;
pub(crate) use dialog::rule_form;
