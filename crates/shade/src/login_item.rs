//! Whether Shade opens at login.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::NSError;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

pub fn is_enabled(_mtm: MainThreadMarker) -> bool {
    // SAFETY: The main app's service can always be asked for its status.
    unsafe { SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled }
}

pub fn set_enabled(is_enabled: bool, _mtm: MainThreadMarker) -> Result<(), Retained<NSError>> {
    // SAFETY: Registering and unregistering have no requirements; failures are returned.
    unsafe {
        let service = SMAppService::mainAppService();
        if is_enabled { service.registerAndReturnError() } else { service.unregisterAndReturnError() }
    }
}
