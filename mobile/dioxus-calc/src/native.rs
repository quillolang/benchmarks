//! What the phone does for the app, and a web view cannot: a tap felt, a notification at a
//! time, and taking one back. Quillo's iOS shell gives a program these as `quilloNative.haptic`,
//! `.notify` and `.cancel` (quillo: mobile/ios/Quillo/App.swift); here they are written by hand
//! against UIKit and UserNotifications. Off iOS they do nothing, as in a browser there.

/// Whether this is the phone app.
pub const NATIVE: bool = cfg!(target_os = "ios");

#[cfg(not(target_os = "ios"))]
mod imp {
    pub fn init() {}
    pub fn haptic(_kind: &str) {}
    pub async fn notify(_title: &str, _body: &str, _seconds: i64) -> Option<String> {
        None
    }
    pub fn cancel(_ids: Vec<String>) {}
}

#[cfg(target_os = "ios")]
mod imp {
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, NSObject, NSObjectProtocol};
    use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
    use objc2_foundation::{NSArray, NSError, NSString, NSUUID};
    use objc2_ui_kit::{UIImpactFeedbackGenerator, UIImpactFeedbackStyle, UINotificationFeedbackGenerator, UINotificationFeedbackType};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationPresentationOptions, UNNotificationRequest,
        UNNotificationSound, UNTimeIntervalNotificationTrigger, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };
    use std::cell::RefCell;
    use std::ptr::NonNull;
    use std::sync::Mutex;

    define_class!(
        // Notifications show while the app is open too.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "CalcNotices"]
        struct Notices;

        unsafe impl NSObjectProtocol for Notices {}

        unsafe impl UNUserNotificationCenterDelegate for Notices {
            #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
            fn will_present(&self, _center: &UNUserNotificationCenter, _notification: &UNNotification, done: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>) {
                done.call((UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::Sound | UNNotificationPresentationOptions::List,));
            }
        }
    );

    thread_local! {
        // The center holds its delegate weakly: it is kept here for the app's life.
        static KEPT: RefCell<Option<Retained<Notices>>> = const { RefCell::new(None) };
    }

    pub fn init() {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let notices: Retained<Notices> = unsafe { msg_send![Notices::alloc(mtm), init] };
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*notices)));
        KEPT.with(|k| *k.borrow_mut() = Some(notices));
    }

    pub fn haptic(kind: &str) {
        let Some(mtm) = MainThreadMarker::new() else { return };
        match kind {
            "success" | "warning" | "error" => {
                let g = UINotificationFeedbackGenerator::new(mtm);
                g.notificationOccurred(match kind {
                    "success" => UINotificationFeedbackType::Success,
                    "warning" => UINotificationFeedbackType::Warning,
                    _ => UINotificationFeedbackType::Error,
                });
            }
            _ => {
                let style = match kind {
                    "light" => UIImpactFeedbackStyle::Light,
                    "heavy" => UIImpactFeedbackStyle::Heavy,
                    "rigid" => UIImpactFeedbackStyle::Rigid,
                    "soft" => UIImpactFeedbackStyle::Soft,
                    _ => UIImpactFeedbackStyle::Medium,
                };
                let g = UIImpactFeedbackGenerator::initWithStyle(UIImpactFeedbackGenerator::alloc(mtm), style);
                g.impactOccurred();
            }
        }
    }

    /// Asks the phone to notify in `seconds`. Its id, or None when notifications are off for
    /// the app or the phone refused this one.
    pub async fn notify(title: &str, body: &str, seconds: i64) -> Option<String> {
        let (tx, rx) = tokio::sync::oneshot::channel::<bool>();
        let tx = Mutex::new(Some(tx));
        let asked = RcBlock::new(move |ok: Bool, _error: *mut NSError| {
            if let Some(tx) = tx.lock().ok().and_then(|mut t| t.take()) {
                let _ = tx.send(ok.as_bool());
            }
        });
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound | UNAuthorizationOptions::Badge, &asked);
        if !rx.await.unwrap_or(false) {
            return None;
        }
        let id = NSUUID::new().UUIDString();
        let (tx, rx) = tokio::sync::oneshot::channel::<bool>();
        {
            let content = UNMutableNotificationContent::new();
            content.setTitle(&NSString::from_str(title));
            content.setBody(&NSString::from_str(body));
            content.setSound(Some(&UNNotificationSound::defaultSound()));
            let trigger = UNTimeIntervalNotificationTrigger::triggerWithTimeInterval_repeats(seconds.max(1) as f64, false);
            let request = UNNotificationRequest::requestWithIdentifier_content_trigger(&id, &content, Some(&trigger));
            let tx = Mutex::new(Some(tx));
            let added = RcBlock::new(move |error: *mut NSError| {
                if let Some(tx) = tx.lock().ok().and_then(|mut t| t.take()) {
                    let _ = tx.send(error.is_null());
                }
            });
            center.addNotificationRequest_withCompletionHandler(&request, Some(&added));
        }
        if rx.await.unwrap_or(false) { Some(id.to_string()) } else { None }
    }

    /// Takes back notifications that `notify` scheduled and that have not come yet.
    pub fn cancel(ids: Vec<String>) {
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let asked: Vec<String> = ids.into_iter().take(1000).collect();
        let again = center.clone();
        let pending = RcBlock::new(move |requests: NonNull<NSArray<UNNotificationRequest>>| {
            let requests = unsafe { requests.as_ref() };
            let found: Vec<Retained<NSString>> = requests.iter().map(|r| r.identifier()).filter(|i| asked.contains(&i.to_string())).collect();
            again.removePendingNotificationRequestsWithIdentifiers(&NSArray::from_retained_slice(&found));
        });
        center.getPendingNotificationRequestsWithCompletionHandler(&pending);
    }
}

pub use imp::*;
