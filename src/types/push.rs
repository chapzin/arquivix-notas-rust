//! Devices and push preferences of a signed-in person.
//!
//! These routes belong to a person's session (the mobile app): called with an
//! API key they answer `403 ERROR_USER_REQUIRED`.

use serde::{Deserialize, Serialize};

/// Platform of a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DevicePlatform {
    /// Android.
    Android,
    /// iOS.
    Ios,
}

/// Body of `devices().register`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterDeviceParams {
    /// The FCM registration token the app got from Firebase. Never shown back.
    pub token: String,
    /// `android` or `ios`.
    pub platform: DevicePlatform,
}

/// A registered device. The token is never returned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// Device id.
    pub id: String,
    /// `android` or `ios`.
    pub platform: DevicePlatform,
    /// First registration (RFC 3339).
    pub created_at: String,
    /// Last time the app registered this token (RFC 3339).
    pub updated_at: String,
}

/// Push notices a person gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushPreferences {
    /// An NFS-e, NF-e or NFC-e was authorized.
    pub invoice_authorized: bool,
    /// An NFS-e, NF-e or NFC-e was rejected.
    pub invoice_rejected: bool,
    /// The customer opened the public link of an NFS-e.
    pub invoice_viewed: bool,
    /// An NFS-e was marked as paid.
    pub invoice_paid: bool,
    /// On the DAS-MEI due day (the 20th or the next business day).
    pub das_mei_reminder: bool,
}

/// Notification preferences of the signed-in person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationPreferences {
    /// Push notices.
    pub push: PushPreferences,
}

/// Push notices to change; the ones left as `None` stay as they are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushPreferencesUpdate {
    /// An NFS-e, NF-e or NFC-e was authorized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_authorized: Option<bool>,
    /// An NFS-e, NF-e or NFC-e was rejected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_rejected: Option<bool>,
    /// The customer opened the public link of an NFS-e.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_viewed: Option<bool>,
    /// An NFS-e was marked as paid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice_paid: Option<bool>,
    /// The DAS-MEI due day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub das_mei_reminder: Option<bool>,
}

/// Body of `notification_preferences().update`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateNotificationPreferencesParams {
    /// Push notices to change.
    pub push: PushPreferencesUpdate,
}
