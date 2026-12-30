// Warren on an iPhone and an iPad: a screen, fingers, a keyboard, photos, notifications. Everything seen in it is painted by the engine.
import AVFoundation
import UIKit
import UserNotifications

@main final class App: UIResponder, UIApplicationDelegate {
  func application(_ a: UIApplication, didFinishLaunchingWithOptions o: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
    // films are silent, and nobody's music stops for them
    try? AVAudioSession.sharedInstance().setCategory(.ambient); UNUserNotificationCenter.current().delegate = Bell.one; return true
  }
  func application(_ a: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken t: Data) { Bell.one.named(t.map { String(format: "%02x", $0) }.joined()) }
  func application(_ a: UIApplication, didFailToRegisterForRemoteNotificationsWithError e: Error) { NSLog("warren: no name for notifications (%@)", e.localizedDescription) }
}

final class Window: UIResponder, UIWindowSceneDelegate {
  var window: UIWindow?
  private let room = Room()
  func scene(_ s: UIScene, willConnectTo i: UISceneSession, options o: UIScene.ConnectionOptions) {
    guard let s = s as? UIWindowScene else { return }
    let w = UIWindow(windowScene: s); w.backgroundColor = UIColor(named: "Paper"); w.rootViewController = room; window = w; w.makeKeyAndVisible(); Bell.one.room = room
    // opened by a link, or by a notification
    if let u = o.urlContexts.first?.url ?? o.userActivities.first?.webpageURL { room.go(u) } else if let n = o.notificationResponse { Bell.one.pressed(n) }
  }
  func scene(_ s: UIScene, openURLContexts u: Set<UIOpenURLContext>) { if let u = u.first?.url { room.go(u) } }
  func scene(_ s: UIScene, continue a: NSUserActivity) { if let u = a.webpageURL { room.go(u) } }
  func sceneDidBecomeActive(_ s: UIScene) { room.front(true); Bell.one.look() }
  func sceneWillResignActive(_ s: UIScene) { room.front(false) }
  func sceneWillEnterForeground(_ s: UIScene) { room.wake() }
  func sceneDidEnterBackground(_ s: UIScene) { room.rest() }
}
