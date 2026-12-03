//! Devices and push preferences of a signed-in person. These routes need a
//! person's session: called with an API key they answer `403 ERROR_USER_REQUIRED`.

use crate::error::ArquivixError;
use crate::resources::companies::encode;
use crate::transport::RequestSpec;
use crate::types::common::Deleted;
use crate::types::push::{
    Device, NotificationPreferences, RegisterDeviceParams, UpdateNotificationPreferencesParams,
};

/// [`Arquivix::devices()`](crate::Arquivix::devices).
pub struct Devices<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> Devices<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Register the push token of a phone (`POST /devices`).
    pub async fn register(&self, params: &RegisterDeviceParams) -> Result<Device, ArquivixError> {
        let spec = RequestSpec::post("/devices").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Forget a device (`DELETE /devices/:id`); unknown answers `404 ERROR_DEVICE_NOT_FOUND`.
    pub async fn delete(&self, id: &str) -> Result<Deleted, ArquivixError> {
        let spec = RequestSpec::delete(&format!("/devices/{}", encode(id)));
        self.transport.request_json(&spec).await
    }
}

/// [`Arquivix::notification_preferences()`](crate::Arquivix::notification_preferences).
pub struct NotificationPreferencesResource<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> NotificationPreferencesResource<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Read the push preferences (`GET /notification-preferences`).
    pub async fn get(&self) -> Result<NotificationPreferences, ArquivixError> {
        self.transport
            .request_json(&RequestSpec::get("/notification-preferences"))
            .await
    }

    /// Change some push preferences (`PUT /notification-preferences`).
    pub async fn update(
        &self,
        params: &UpdateNotificationPreferencesParams,
    ) -> Result<NotificationPreferences, ArquivixError> {
        let spec = RequestSpec::put("/notification-preferences").json(params)?;
        self.transport.request_json(&spec).await
    }
}
