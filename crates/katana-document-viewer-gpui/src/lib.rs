#[cfg(any(feature = "gpui", feature = "worker", test))]
mod protocol;

#[cfg(feature = "gpui")]
mod client;
#[cfg(all(feature = "gpui", feature = "worker"))]
mod direct;
#[cfg(feature = "gpui")]
mod frame;
#[cfg(feature = "gpui")]
mod process;
#[cfg(feature = "gpui")]
mod system;
#[cfg(feature = "gpui")]
mod view;

#[cfg(feature = "gpui")]
pub use client::PreviewWorker;
#[cfg(feature = "gpui")]
pub use view::DocumentPreview;

/// 独立したプレビューアプリ用に、ネイティブのGPUIアプリケーションを生成する。
#[cfg(feature = "standalone")]
pub use gpui_platform::application as standalone_application;

#[cfg(feature = "worker")]
#[doc(hidden)]
pub mod worker;
