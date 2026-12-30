// A song somebody pressed, or a clip whose sound they turned on: only then does the app make itself heard, over the silent switch and instead of whatever else was playing,
// as music apps do; and when it ends the other music may come back. The playing itself is shell/Song.swift. A song belongs to the page
// it is on, so it stops when nobody sees the page, and the lock screen has no buttons for it.
import AVFoundation
import AVKit
import UIKit

@MainActor final class Sound {
  private weak var song: Song?, reel: Reel?
  private var on = false, over: Timer?, calling = false, showing = false
  init() {
    let n = NotificationCenter.default, s = AVAudioSession.sharedInstance()
    // a call, or another app that plays something. It is not taken up again by itself: you may be somewhere else by then
    n.addObserver(forName: AVAudioSession.interruptionNotification, object: s, queue: .main) { [weak self] i in let what = i.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt; MainActor.assumeIsolated { if what == AVAudioSession.InterruptionType.began.rawValue { self?.stop() } } }
    // headphones pulled out: never on through the loudspeaker
    n.addObserver(forName: AVAudioSession.routeChangeNotification, object: s, queue: .main) { [weak self] i in let why = i.userInfo?[AVAudioSessionRouteChangeReasonKey] as? UInt; MainActor.assumeIsolated { if why == AVAudioSession.RouteChangeReason.oldDeviceUnavailable.rawValue { self?.stop() } } }
    n.addObserver(forName: AVAudioSession.mediaServicesWereResetNotification, object: s, queue: .main) { [weak self] _ in MainActor.assumeIsolated { self?.stop() } }
  }
  func watch(_ s: Song) { song = s; s.changed = { [weak self] on in on ? self?.begin() : self?.end() } }
  func watch(_ r: Reel) { reel = r; r.changed = { [weak self] on in on ? self?.begin() : self?.end() } }
  /// You are in a call, or not any more. The page itself opens the microphone and the loudspeaker (shell/Live.swift); here the app says that it is one that talks and listens, so that it goes on when the screen is locked, over a headset if there is one.
  func call(_ now: Bool) {
    calling = now; let s = AVAudioSession.sharedInstance(); over?.invalidate(); over = nil; on = false
    if now { try? s.setCategory(.playAndRecord, mode: .videoChat, options: [.mixWithOthers, .allowBluetoothHFP, .allowBluetoothA2DP, .defaultToSpeaker]); try? s.setActive(true) } else { over = Timer.scheduledTimer(withTimeInterval: 1.2, repeats: false) { [weak self] _ in MainActor.assumeIsolated { guard let self, !self.calling, !self.on else { return }; try? s.setActive(false, options: .notifyOthersOnDeactivation); try? s.setCategory(.ambient) } } }
    if !now, showing { begin() }
  }
  /// Something is on that people watch or listen to together, or not any more.
  func show(_ now: Bool) { showing = now; now ? begin() : end() }
  /// The system's own list of where sound can come out, and be heard: the loudspeaker, the ear piece, what is in one's ears. Its button is never seen; the engine paints one of its own.
  func route(in v: UIView) {
    let p = AVRoutePickerView(frame: .zero); p.isHidden = true; p.prioritizesVideoDevices = false; v.addSubview(p); (p.subviews.first { $0 is UIButton } as? UIButton)?.sendActions(for: .touchUpInside)
    Task { try? await Task.sleep(for: .seconds(2)); p.removeFromSuperview() }
  }
  func stop() { song?.stop(); reel?.hush() }
  private func begin() { guard !calling else { return }; over?.invalidate(); over = nil; guard !on else { return }; on = true; let s = AVAudioSession.sharedInstance(); try? s.setCategory(.playback, mode: .default); try? s.setActive(true) }
  /// A moment later: it goes out softly, and the next one may begin at once.
  private func end() {
    over?.invalidate(); over = Timer.scheduledTimer(withTimeInterval: 0.6, repeats: false) { [weak self] _ in MainActor.assumeIsolated { guard let self, self.on, !self.calling, !self.showing, self.song?.on != true, self.reel?.loud != true else { return }; self.on = false; let s = AVAudioSession.sharedInstance(); try? s.setActive(false, options: .notifyOthersOnDeactivation); try? s.setCategory(.ambient) } }
  }
}
