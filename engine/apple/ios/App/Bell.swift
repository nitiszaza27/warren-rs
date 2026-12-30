// Notifications: asked for when somebody presses for them, and a press on one opens what it is about.
import UIKit
import UserNotifications

@MainActor final class Bell: NSObject, UNUserNotificationCenterDelegate {
  static let one = Bell()
  weak var room: Room? { didSet { if let token { room?.device(token) } } }
  private var token: String?
  private let center = UNUserNotificationCenter.current()

  /// Whoever said yes before is asked nothing: Apple only wants the phone's name to be fetched again at every start.
  func start() { look() }
  /// How it stands, told to the engine: it may have been changed in the phone's settings meanwhile.
  func look() {
    center.getNotificationSettings { s in
      let how = s.authorizationStatus; Task { @MainActor in if how == .authorized || how == .provisional { UIApplication.shared.registerForRemoteNotifications() }; self.room?.bell(how == .notDetermined ? 1 : how == .denied ? 3 : 2) }
    }
  }
  /// Somebody pressed for it. Never out of nothing.
  func ask() { Task { @MainActor in _ = try? await center.requestAuthorization(options: [.alert, .sound, .badge]); look() } }
  func named(_ t: String) { token = t; room?.device(t) }
  /// Somebody wrote while the app talks on behind a locked screen.
  func tell(_ who: String, _ text: String, _ path: String?) { let c = UNMutableNotificationContent(); (c.title, c.body, c.sound) = (who, text, .default); if let path { c.userInfo = ["path": path] }; center.add(UNNotificationRequest(identifier: UUID().uuidString, content: c, trigger: nil)) }
  func badge(_ n: Int) { center.setBadgeCount(n) { _ in } }
  func pressed(_ r: UNNotificationResponse) { if let p = r.notification.request.content.userInfo["path"] as? String { room?.go(path: p) } }

  nonisolated func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse) async { await MainActor.run { pressed(r) } }
  /// While the app is open it says so itself.
  nonisolated func userNotificationCenter(_ c: UNUserNotificationCenter, willPresent n: UNNotification) async -> UNNotificationPresentationOptions { [] }
}
